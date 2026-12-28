mod codes;
mod name_check;
mod operations;
mod own;
use super::*;
use crate::engine::{
    Account, Reader, Reading, Recipient, ServiceInfo, ServiceQuery, TransferLimit, TransferSource,
};
pub(super) use operations::virtual_details;

const INCOMPLETE: ReadError =
    ReadError::Unavailable("Fortuneo did not return usable limits for this recipient.");
const STALE: ReadError = ReadError::Unavailable("Transfer options changed. Reload the list.");

#[derive(Clone, Hash, PartialEq, Eq)]
struct Product {
    id: String,
    provider: String,
}

struct Pairing {
    source: Option<Product>,
    targets: Vec<Option<Product>>,
    beneficiaries: Vec<Option<name_check::Identity>>,
    internal: Vec<Option<own::Route>>,
}

pub(super) struct WebReader<'a> {
    session: Session<'a>,
    key: HeaderValue,
    version: u64,
    directory: Vec<Pairing>,
    correction: Option<name_check::Correction>,
    review: u64,
    actions: actions::Workspace,
    operations: operations::Operations,
}

impl<'a> WebReader<'a> {
    pub(super) fn new(session: Session<'a>, key: HeaderValue) -> Self {
        Self {
            session,
            key,
            version: 0,
            correction: None,
            review: 0,
            directory: Vec::new(),
            actions: actions::Workspace::default(),
            operations: operations::Operations::default(),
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
    fn session_minutes(&self) -> Option<u16> {
        self.session.session_minutes
    }

    fn read(&mut self, previous: Option<&Reading>) -> std::result::Result<Vec<Account>, ReadError> {
        self.directory.clear();
        self.actions.purchases.clear();
        self.correction = None;
        self.actions.invalidate_document();
        self.operations.discard();
        self.session
            .portfolio(&self.key, previous)
            .map_err(|error| self.error(error))
    }

    fn action(
        &mut self,
        action: crate::engine::Action,
        reading: Option<&Reading>,
    ) -> std::result::Result<Value, ReadError> {
        use crate::engine::Action::*;
        let correction = self.correction.take();
        if !matches!(
            action,
            DocumentCode { .. } | GenerateReceipt { .. } | CheckReceipt { .. }
        ) {
            self.actions.invalidate_document();
        }
        if matches!(
            action,
            Purposes
                | PrepareTransfer { .. }
                | CardSources
                | PrepareCard { .. }
                | Submit { .. }
                | Discard
                | Approval
                | RequestOperationCode { .. }
                | ConfirmOperationCode { .. }
                | WithdrawApproval { .. }
                | OrderStatus
                | Reveal
                | Reconciled
        ) {
            return self.operation(action);
        }
        self.operations.discard();
        if let ReplaceBeneficiaryName { review } = action {
            let change = correction
                .filter(|c| c.valid() && review == self.review)
                .ok_or(STALE)?;
            self.directory.clear();
            return change.apply(self);
        }
        if let Verify {
            version,
            source,
            target,
        } = action
        {
            let row = self
                .directory
                .get(source)
                .filter(|_| version == self.version)
                .ok_or(STALE)?;
            let from = row.source.as_ref().ok_or(STALE)?;
            let to = row
                .targets
                .get(target)
                .and_then(Option::as_ref)
                .ok_or(STALE)?;
            if to.provider == "ACC" {
                return Err(STALE);
            }
            let (mut view, check) = actions::verify(&mut self.session, &self.key, &from.id, &to.id)
                .map_err(|e| self.error(e))?;
            if let Some(identity) = &row.beneficiaries[target]
                && let Some(change) = name_check::Correction::offer(identity, &check)
            {
                self.review += 1;
                view["correction"] = change.summary(self.review);
                self.correction = Some(change);
            }
            return Ok(view);
        }
        self.actions
            .run(&mut self.session, &self.key, action, reading)
            .map_err(|e| self.error(e))
    }

    fn service_info(
        &mut self,
        query: ServiceQuery,
        reading: Option<&Reading>,
    ) -> std::result::Result<ServiceInfo, ReadError> {
        self.actions.purchases.clear();
        self.actions.invalidate_document();
        self.correction = None;
        self.operations.discard();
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
                let (sources, refs, partial) = directory(&value, reading).ok_or(
                    ReadError::Unavailable("Could not read the Fortuneo beneficiary list."),
                )?;
                self.directory = refs;
                Ok(ServiceInfo::Directory {
                    version: self.version,
                    partial,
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
                let source = row.source.as_ref().ok_or(STALE)?;
                let dest = row
                    .targets
                    .get(target)
                    .and_then(Option::as_ref)
                    .ok_or(STALE)?;
                if dest.provider == "ACC" && row.internal[target].is_none() {
                    return Err(STALE);
                }
                let request = request.query(&[
                    ("limits", "true"),
                    ("src-product-id", source.id.as_str()),
                    ("tgt-product-id", dest.id.as_str()),
                    ("tgt-provider", dest.provider.as_str()),
                    ("src-provider", source.provider.as_str()),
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
                if product(from).as_ref() != Some(source) || product(to).as_ref() != Some(dest) {
                    self.directory.clear();
                    return Err(STALE);
                }
                let mut limits = limits(to).ok_or(INCOMPLETE)?;
                if dest.provider == "ACC" {
                    let route = row.internal[target]
                        .as_ref()
                        .filter(|r| r.matches(from, to))
                        .ok_or(STALE)?;
                    limits.retain(|v| route.allows(v.kind));
                }
                Ok(ServiceInfo::Limits(limits))
            }
            query => self
                .session
                .report(query, reading, &self.key, &mut self.actions.purchases)
                .inspect_err(|_| self.actions.purchases.clear())
                .map(ServiceInfo::Report)
                .map_err(|e| self.error(e)),
        }
    }
}

pub(super) fn label(value: &Value) -> Option<String> {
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
    let id = match &value["id"] {
        Value::Number(n) => n.as_u64()?.to_string(),
        id => label(id)?,
    };
    Some(Product {
        id,
        provider: label(&value["provider"])?,
    })
}

fn unique_products(rows: &[Value]) -> impl Iterator<Item = (&Value, Option<Product>)> {
    let mut counts = std::collections::HashMap::new();
    let keys: Vec<_> = rows.iter().map(product).collect();
    for key in keys.iter().flatten() {
        *counts.entry(key.clone()).or_insert(0) += 1;
    }
    rows.iter().zip(
        keys.into_iter()
            .map(move |key| key.filter(|k| counts[k] == 1)),
    )
}

fn directory(
    value: &Value,
    reading: Option<&Reading>,
) -> Option<(Vec<TransferSource>, Vec<Pairing>, bool)> {
    let rows = value.as_array()?;
    let mut sources = Vec::new();
    let mut refs = Vec::new();
    let mut partial = false;
    for (source, key) in unique_products(rows) {
        let Some(name) = label(&source["label"]) else {
            partial = true;
            continue;
        };
        let items = match &source["targetProductLimits"] {
            Value::Null => &[][..],
            Value::Array(items) => items.as_slice(),
            _ => {
                partial = true;
                continue;
            }
        };
        let mut recipients = Vec::new();
        let mut targets = Vec::new();
        let mut beneficiaries = Vec::new();
        let mut internal = Vec::new();
        for (target, dest) in unique_products(items) {
            if target.get("id").is_none()
                && target.get("label").is_none()
                && target["type"].is_string()
                && target["provider"].is_string()
            {
                continue;
            }
            let Some(name) = label(&target["label"]) else {
                partial = true;
                continue;
            };
            let own_account = target["provider"] == "ACC";
            let route = reading
                .filter(|_| own_account)
                .and_then(|r| own::Route::select(source, target, r));
            let can_check_limits =
                key.is_some() && dest.is_some() && (!own_account || route.is_some());
            internal.push(route);
            partial |= !can_check_limits;
            recipients.push(Recipient {
                own_account,
                owner: label(&target["ownerName"]),
                nickname: label(&target["customLabel"]),
                bic: label(&target["bicCode"]).filter(|v| {
                    matches!(v.len(), 8 | 11)
                        && v.bytes()
                            .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
                }),
                activation: label(&target["activationDate"]).filter(|v| {
                    time::OffsetDateTime::parse(v, &time::format_description::well_known::Rfc3339)
                        .is_ok()
                }),
                label: name,
                bank: label(&target["bankLabel"]),
                active: target["active"].as_bool(),
                ending: reports::ending(&target["maskedIban"]),
                can_check_limits,
            });
            beneficiaries.push(name_check::Identity::parse(
                source,
                target,
                key.as_ref(),
                dest.as_ref(),
            ));
            targets.push(dest);
        }
        let balance = &source["balance"];
        sources.push(TransferSource {
            balance: if balance["currency"] == "EUR" {
                let value = &balance["value"];
                cents(value.as_str().unwrap_or(&value.to_string())).ok()
            } else {
                None
            },
            label: name,
            recipients,
        });
        refs.push(Pairing {
            source: key,
            targets,
            beneficiaries,
            internal,
        });
    }
    if sources.is_empty() && !rows.is_empty() {
        return None;
    }
    Some((sources, refs, partial))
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
                message: label(&item["maxAmount"]["message"]),
                kind,
                minimum,
                maximum,
                inactive,
            });
        }
    }
    Some(result)
}
