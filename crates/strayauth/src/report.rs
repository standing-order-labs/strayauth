//! What a probe found.

use crate::{enforce::Unsupported, probe::short, state::Difference, Call, Entry};

/// What happened when one entry was submitted without the call it was signed for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Verdict {
    /// The entry starts at the user's own call. There is nothing smaller to submit.
    Tied,
    /// The entry is stray, but its authorizer submits the transaction, so its signature cannot be
    /// taken out. See [`Probe::submitted_by`](crate::Probe::submitted_by).
    Covered,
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
    /// The inner call used more instructions or memory than a probe allows.
    Exhausted,
}

impl std::fmt::Display for Skip {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Creation => f.write_str("the entry authorizes a contract creation"),
            Self::Authorizer(why) => why.fmt(f),
            Self::Exhausted => f.write_str("the inner call ran out of its budget"),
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
    /// Positions of earlier stray entries that had to be submitted first, such as an approval
    /// before a spend. Empty when the inner call goes through entirely alone.
    pub after: std::vec::Vec<usize>,
    /// Watched numbers. Empty unless the inner call went through.
    pub watched: std::vec::Vec<Watched>,
    /// Ledger entries that end up differently from the whole call. Empty unless the inner call
    /// went through.
    pub differences: std::vec::Vec<Difference>,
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

impl Report {
    /// Fail the test if any part of the call can be submitted alone, harmful or not.
    ///
    /// Also fails when an entry could not be replayed: "not checked" is not "safe".
    #[track_caller]
    pub fn assert_no_stray_auth(&self) {
        let bad = self.detached().count() + self.skipped().count();
        assert!(
            bad == 0,
            "{bad} authorization(s) not shown to be tied to the call\n{self}"
        );
    }

    /// Like [`assert_no_stray_auth`](Self::assert_no_stray_auth), except that entries starting
    /// at one of these functions may be stray. Use it to record a decision, such as a batch whose
    /// parts are meant to work alone. A broken invariant still fails.
    #[track_caller]
    pub fn assert_no_stray_auth_except(&self, functions: &[&str]) {
        let bad = self.unexpected(functions).count() + self.skipped().count();
        assert!(
            bad == 0,
            "{bad} authorization(s) not shown to be tied to the call\n{self}"
        );
    }

    /// Detached findings, leaving out unbroken ones that start at one of these functions.
    pub fn unexpected<'r>(
        &'r self,
        functions: &'r [&'r str],
    ) -> impl Iterator<Item = &'r Finding> + 'r {
        self.detached().filter(move |finding| {
            let named = finding
                .entry
                .root()
                .is_some_and(|root| functions.contains(&root.function().as_str()));
            !named || matches!(finding.verdict, Verdict::Broken(_))
        })
    }

    /// Fail the test if a detached call breaks an invariant. Harmless detached calls pass.
    ///
    /// Also fails when an entry could not be replayed. Without any
    /// [`invariant`](crate::Probe::invariant) this can only fail for that reason.
    #[track_caller]
    pub fn assert_unbroken(&self) {
        let bad = self.broken().count() + self.skipped().count();
        assert!(
            bad == 0,
            "{bad} authorization(s) break an invariant or were not checked\n{self}"
        );
    }
}

impl std::fmt::Display for Report {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let contract = short(&self.call.as_xdr().contract_address);
        writeln!(f, "call {contract}.{}", self.call.function())?;
        if self.findings.is_empty() {
            writeln!(f, "  needs no signed authorization")?;
        }
        for finding in &self.findings {
            write!(f, "{finding}")?;
        }
        Ok(())
    }
}

impl std::fmt::Display for Finding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let who = short(&self.entry.authorizer);
        let root = self.root_label();
        match &self.verdict {
            Verdict::Tied => {
                writeln!(f, "  ok       {who} signs {root}, which is the call itself")?
            }
            Verdict::Covered => writeln!(
                f,
                "  ok       {who} signs {root}, and submits the transaction themselves"
            )?,
            Verdict::Refused(why) => writeln!(
                f,
                "  ok       {who} signs {root}; submitted alone it is refused: {why}"
            )?,
            Verdict::Detached => writeln!(
                f,
                "  DETACHED {who} signs {root}; anyone holding it can submit it alone"
            )?,
            Verdict::Broken(names) => {
                writeln!(
                    f,
                    "  BROKEN   {who} signs {root}; submitted alone it breaks:"
                )?;
                for name in names {
                    writeln!(f, "             {name}")?;
                }
            }
            Verdict::Skipped(why) => writeln!(f, "  SKIPPED  {who} signs {root}: {why}")?,
        }
        if !self.after.is_empty() {
            let count = self.after.len();
            writeln!(
                f,
                "             after {count} earlier stray entr{} went first",
                if count == 1 { "y" } else { "ies" }
            )?;
        }
        for w in &self.watched {
            writeln!(
                f,
                "             {}: {} before, {} as intended, {} after the replay",
                w.name, w.before, w.intended, w.detached
            )?;
        }
        for difference in &self.differences {
            writeln!(f, "             {difference}")?;
        }
        if self.call_still_works == Some(false) {
            writeln!(
                f,
                "             the call the user signed for no longer works"
            )?;
        }
        Ok(())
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
