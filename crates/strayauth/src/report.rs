//! What a probe found.

use crate::{enforce::Unsupported, probe::short, Call, Entry};

/// What happened when one entry was submitted without the call it was signed for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The entry starts at the user's own call. There is nothing smaller to submit.
    Tied,
    /// The inner call was refused, for the reason given.
    Refused(String),
    /// The inner call went through alone and every invariant still held.
    Detached,
    /// The inner call went through alone and broke the named invariants.
    Broken(std::vec::Vec<String>),
    /// This version cannot replay the entry.
    Skipped(Skip),
}

/// Why an entry was not replayed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Skip {
    /// The entry authorizes a contract creation.
    Creation,
    /// The authorizer cannot be given a test signature.
    Authorizer(Unsupported),
}

impl std::fmt::Display for Skip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Creation => f.write_str("the entry authorizes a contract creation"),
            Self::Authorizer(why) => why.fmt(f),
        }
    }
}

/// One watched number at three moments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Watched {
    /// The name given to [`Probe::watch`](crate::Probe::watch).
    pub name: String,
    /// Before anything happened.
    pub before: i128,
    /// After the call the user meant to make.
    pub intended: i128,
    /// After the inner call was submitted alone.
    pub detached: i128,
}

/// The result for one authorization entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Finding {
    /// The entry that was examined.
    pub entry: Entry,
    /// What happened to it.
    pub verdict: Verdict,
    /// Watched numbers. Empty unless the inner call went through.
    pub watched: std::vec::Vec<Watched>,
    /// Whether the user's own call still worked afterwards, with the same signatures.
    /// `None` when the inner call did not go through.
    pub call_still_works: Option<bool>,
}

/// Everything a probe learned about one call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Report {
    /// The call the user meant to make.
    pub call: Call,
    /// One finding for each authorization entry, in the order the host recorded them.
    pub findings: std::vec::Vec<Finding>,
}

impl Report {
    /// Findings whose entry went through alone, whether or not an invariant broke.
    pub fn detached(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| matches!(f.verdict, Verdict::Detached | Verdict::Broken(_)))
    }

    /// Findings that broke an invariant.
    pub fn broken(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| matches!(f.verdict, Verdict::Broken(_)))
    }

    /// Findings this version could not replay.
    pub fn skipped(&self) -> impl Iterator<Item = &Finding> {
        self.findings
            .iter()
            .filter(|f| matches!(f.verdict, Verdict::Skipped(_)))
    }
}

impl Finding {
    /// The function the entry starts at, with the contract shortened.
    pub fn root_label(&self) -> String {
        match self.entry.root() {
            Some(call) => format!(
                "{}.{}",
                short(&call.as_xdr().contract_address),
                call.function()
            ),
            None => "contract creation".to_string(),
        }
    }
}
