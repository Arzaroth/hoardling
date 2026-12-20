use crate::{Failure, Snapshot};
use zeroize::Zeroizing;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Question {
    Visible(&'static str),
    Hidden(&'static str),
}

pub type Ask<'a> = dyn FnMut(Question) -> Result<Zeroizing<String>, Failure> + 'a;

#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct Options {
    pub verify_balance: bool,
    pub reuse_session: bool,
}

pub struct Info {
    pub id: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub forget: Option<fn() -> Result<(), Failure>>,
}

pub trait Provider {
    fn info(&self) -> &'static Info;
    fn connect(&mut self, ask: &mut Ask<'_>) -> Result<crate::engine::Connection<'_>, Failure>;
    fn probe(&mut self, options: Options, ask: &mut Ask<'_>) -> Result<usize, Failure>;
}

pub fn compare_reads<Row: Ord>(
    mut read: impl FnMut(Option<&Snapshot<Row>>) -> Result<Snapshot<Row>, Failure>,
    expected: impl FnOnce() -> Result<Option<i64>, Failure>,
) -> Result<usize, Failure> {
    let first = read(None)?;
    if let Some(balance) = expected()?
        && !first.matches_balance(balance)
    {
        return Err("Balance differs from the expected amount. Comparison stopped.");
    }
    let second = read(Some(&first))?;
    first.compare(&second)?;
    Ok(first.count())
}
