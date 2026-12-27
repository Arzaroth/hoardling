use super::*;
use crate::engine::{
    Account, Reader, Reading, Recipient, ServiceInfo, ServiceQuery, TransferLimit, TransferSource,
};

const INCOMPLETE: ReadError =
    ReadError::Unavailable("Fortuneo returned incomplete transfer information.");
const STALE: ReadError = ReadError::Unavailable("Transfer options changed. Reload the list.");

#[derive(Clone, Hash, PartialEq, Eq)]
struct Product {
    id: String,
    provider: String,
}

struct Pairing {
    source: Product,
    targets: Vec<Product>,
}

pub(super) struct WebReader<'a> {
    session: Session<'a>,
    key: HeaderValue,
    version: u64,
    directory: Vec<Pairing>,
}

impl<'a> WebReader<'a> {
    pub(super) fn new(session: Session<'a>, key: HeaderValue) -> Self {
        Self {
            session,
            key,
            version: 0,
            directory: Vec::new(),
        }
    }

    fn error(&self, error: Failure) -> ReadError {
        match error {
            DENIED | CHALLENGE | SCA | SCA_SMS | REDIRECT => ReadError::SignInRequired,
            crate::DIFFERENT => ReadError::AccountChanged,
            NETWORK | CANCELLED | RATE_LIMIT | UNAVAILABLE => ReadError::Unavailable(error),
            _ if self.session.retain_session => ReadError::Unavailable(error),
            _ => ReadError::Stopped(error),
        }
    }
}

impl Reader for WebReader<'_> {
    fn read(&mut self, previous: Option<&Reading>) -> std::result::Result<Vec<Account>, ReadError> {
        self.session
            .portfolio(&self.key, previous)
            .map_err(|error| self.error(error))
    }

    fn service_info(
        &mut self,
        query: ServiceQuery,
        reading: Option<&Reading>,
    ) -> std::result::Result<ServiceInfo, ReadError> {
        let request = self
            .session
            .client
            .get(format!(
                "{API}/payment-request/v1/payment-requests/products"
            ))
            .header("apikey", &self.key);
        match query {
            ServiceQuery::CardStatus { account } => {
                let current = reading
                    .and_then(|r| r.accounts().nth(account))
                    .filter(|a| a.product == crate::engine::Product::Current)
                    .ok_or(STALE)?;
                let request = self.session.client.post(format!("{API}/account-items-bff/graphql"))
                    .header("apikey",&self.key)
                    .json(&serde_json::json!({
                        "operationName":"hasActiveCard",
                        "variables":{"accountId":current.reference},
                        "query":"query hasActiveCard($accountId: String!) { accountAdditionalInfos(accountId: $accountId) { hasActiveCard } }"
                    }));
                let value = self.session.json(request).map_err(|e| self.error(e))?;
                let active = value["data"]["accountAdditionalInfos"]["hasActiveCard"]
                    .as_bool()
                    .ok_or(ReadError::Unavailable("Card status unavailable."))?;
                Ok(ServiceInfo::ActiveCard(active))
            }
            ServiceQuery::Directory => {
                self.directory.clear();
                self.version += 1;
                let value = self
                    .session
                    .json(request.query(&[("limits", false)]))
                    .map_err(|e| self.error(e))?;
                let (sources, refs) = directory(&value).ok_or(INCOMPLETE)?;
                self.directory = refs;
                Ok(ServiceInfo::Directory {
                    version: self.version,
                    sources,
                })
            }
            ServiceQuery::Limits {
                version,
                source,
                target,
            } => {
                let row = self
                    .directory
                    .get(source)
                    .filter(|_| version == self.version)
                    .ok_or(STALE)?;
                let dest = row.targets.get(target).ok_or(STALE)?;
                let request = request.query(&[
                    ("limits", "true"),
                    ("src-product-id", row.source.id.as_str()),
                    ("tgt-product-id", dest.id.as_str()),
                    ("tgt-provider", dest.provider.as_str()),
                    ("src-provider", row.source.provider.as_str()),
                ]);
                let value = self.session.json(request).map_err(|e| self.error(e))?;
                let [from] = value.as_array().ok_or(INCOMPLETE)?.as_slice() else {
                    return Err(INCOMPLETE);
                };
                let [to] = from["targetProductLimits"]
                    .as_array()
                    .ok_or(INCOMPLETE)?
                    .as_slice()
                else {
                    return Err(INCOMPLETE);
                };
                if product(from).as_ref() != Some(&row.source) || product(to).as_ref() != Some(dest)
                {
                    self.directory.clear();
                    return Err(STALE);
                }
                Ok(ServiceInfo::Limits(limits(to).ok_or(INCOMPLETE)?))
            }
        }
    }
}

fn label(value: &Value) -> Option<String> {
    let text = value.as_str()?.trim();
    if text.is_empty()
        || text.len() > 512
        || text.chars().any(|c| {
            c.is_control() || matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
    {
        return None;
    }
    Some(text.to_owned())
}

fn product(value: &Value) -> Option<Product> {
    Some(Product {
        id: label(&value["id"])?,
        provider: label(&value["provider"])?,
    })
}

fn directory(value: &Value) -> Option<(Vec<TransferSource>, Vec<Pairing>)> {
    let mut sources = Vec::new();
    let mut refs = Vec::new();
    let mut seen_sources = std::collections::HashSet::new();
    for source in value.as_array()? {
        let mut recipients = Vec::new();
        let mut targets = Vec::new();
        let mut seen_targets = std::collections::HashSet::new();
        for target in source["targetProductLimits"].as_array()? {
            let bank = match &target["bankLabel"] {
                Value::Null => None,
                value if value.as_str() == Some("") => None,
                value => Some(label(value)?),
            };
            recipients.push(Recipient {
                label: label(&target["label"])?,
                bank,
            });
            let key = product(target)?;
            if !seen_targets.insert(key.clone()) {
                return None;
            }
            targets.push(key);
        }
        sources.push(TransferSource {
            label: label(&source["label"])?,
            recipients,
        });
        let key = product(source)?;
        if !seen_sources.insert(key.clone()) {
            return None;
        }
        refs.push(Pairing {
            source: key,
            targets,
        });
    }
    Some((sources, refs))
}

fn bound(amount: &Value) -> Option<Option<i64>> {
    if amount.is_null() {
        return Some(None);
    }
    if !amount["currency"].is_null() && amount["currency"] != "EUR" {
        return None;
    }
    let value = match &amount["value"] {
        Value::String(s) => cents(s),
        Value::Number(n) => cents(&n.to_string()),
        _ => return None,
    }
    .ok()?;
    (value >= 0).then_some(Some(value))
}

fn limits(target: &Value) -> Option<Vec<TransferLimit>> {
    let mut result = Vec::new();
    for item in target["limits"].as_array()? {
        let kind = match item["type"].as_str()? {
            "UNITARY" => "standard",
            "SCHEDULED" => "scheduled",
            "FAST_UNITARY" => "instant",
            _ => continue,
        };
        let minimum = bound(&item["minAmount"])?;
        let maximum = bound(&item["maxAmount"])?;
        let inactive = item["maxAmount"]["origin"] == "BENEFICIARY_NOT_ACTIVE";
        if result
            .iter()
            .any(|entry: &TransferLimit| entry.kind == kind)
        {
            return None;
        }
        if inactive || minimum.is_some() || maximum.is_some() {
            result.push(TransferLimit {
                kind,
                minimum,
                maximum,
                inactive,
            });
        }
    }
    Some(result)
}
