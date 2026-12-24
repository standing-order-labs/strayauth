//! Run a call in the Soroban test host and look at what it asks people to sign.

use crate::{
    enforce::{can_sign, enforce},
    report::{Finding, Report, Skip, Verdict, Watched},
    state, Call, Entry, Tie, Unsupported,
};
use soroban_ledger_snapshot::LedgerSnapshot;
use soroban_sdk::{
    testutils::{EnvTestConfig, Ledger as _, LedgerInfo, SnapshotSource, SnapshotSourceInput},
    xdr::{ScAddress, ScVal},
    Address, Env, Error, InvokeError, TryFromVal, Val,
};

/// Roughly how many seconds pass between two ledgers.
const SECONDS_PER_LEDGER: u64 = 5;

/// What one call may use, a little more than the network allows. It is there to stop a contract
/// that never ends, not to judge whether a call fits.
const MAX_INSTRUCTIONS: u64 = 500_000_000;
const MAX_MEMORY: u64 = 200_000_000;

use std::{
    panic::{catch_unwind, AssertUnwindSafe},
    rc::Rc,
};

/// Picks an address out of the scenario.
type Who<'a, S> = Box<dyn Fn(&S) -> Address + 'a>;
type Setup<'a, S> = Box<dyn Fn(&Env) -> S + 'a>;
type MakeCall<'a, S> = Box<dyn Fn(&Env, &S) -> Call + 'a>;
type Number<'a, S> = (String, Box<dyn Fn(&Env, &S) -> i128 + 'a>);
type Rule<'a, S> = (String, Box<dyn Fn(&Env, &S) -> bool + 'a>);

/// Why a probe could not produce a result.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProbeError {
    /// The call failed even with every authorization granted, so there is nothing to test.
    CallFailed(String),
    /// The call passes when every authorization is granted, but not with the signatures it asked
    /// for. On the network it would fail.
    NotEnforceable(String),
    /// This invariant is already false before or after the ordinary call, so it says nothing
    /// about replays.
    InvariantNeverHeld(String),
    /// The closures did not build the same ledger or the same call in every run, so a replay would
    /// be compared with something else. Says what differed.
    NotRepeatable(String),
    /// The call needs a signature this library cannot make.
    Unsupported(ScAddress, Unsupported),
}

impl std::fmt::Display for ProbeError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::CallFailed(why) => write!(f, "the call under test failed: {why}"),
            Self::NotEnforceable(why) => {
                write!(
                    f,
                    "the call passes with mocked authorization but not with signatures: {why}"
                )
            }
            Self::InvariantNeverHeld(name) => {
                write!(f, "invariant `{name}` is false even without a replay")
            }
            Self::NotRepeatable(what) => {
                write!(
                    f,
                    "the scenario is not repeatable, a later run differs in {what}"
                )
            }
            Self::Unsupported(address, why) => {
                write!(f, "cannot sign for {}: {why}", short(address))
            }
        }
    }
}

impl std::error::Error for ProbeError {}

/// A repeatable scenario: how to set up the ledger, and which call the user makes.
///
/// `setup` runs once for every replay, each time in a new environment. It must do the same thing
/// every time. A probe that notices a difference ends in [`ProbeError::NotRepeatable`].
pub struct Probe<'a, S> {
    setup: Setup<'a, S>,
    call: MakeCall<'a, S>,
    invariants: std::vec::Vec<Rule<'a, S>>,
    numbers: std::vec::Vec<Number<'a, S>>,
    delay: u32,
    ledger: Option<Ledger>,
    submitter: Option<Who<'a, S>>,
    assumed: std::vec::Vec<Who<'a, S>>,
}

impl Baseline {
    /// Stray entries recorded before `position`, in the order the call needed them.
    fn strays_before(&self, position: usize) -> std::vec::Vec<(usize, Call)> {
        self.entries[..position]
            .iter()
            .enumerate()
            .filter(|(_, entry)| entry.tie(&self.call) == Tie::Stray)
            .filter(|(_, entry)| self.submitter.as_ref() != Some(&entry.authorizer))
            .filter_map(|(index, entry)| Some((index, entry.root()?)))
            .collect()
    }
}

/// Where a scenario's starting state comes from.
type Ledger = Box<dyn Fn() -> SnapshotSourceInput>;

/// Everything that is there before the call. Each run has to start from the same.
struct Start {
    call: Call,
    info: LedgerInfo,
    state: state::State,
}

impl Start {
    fn read(env: &Env, call: &Call) -> Self {
        Self {
            call: call.clone(),
            info: env.ledger().get(),
            state: state::read(env),
        }
    }

    /// What is different in `later`, if anything is.
    fn difference(&self, later: &Self) -> Option<String> {
        if let Some(entry) = state::first_difference(&self.state, &later.state) {
            return Some(format!("the ledger entry {entry}"));
        }
        if self.info != later.info {
            return Some("the ledger's number, time or settings".to_string());
        }
        (self.call != later.call).then(|| "the call".to_string())
    }
}

/// What an ordinary, fully signed run of the call looked like.
struct Baseline {
    start: Start,
    call: Call,
    entries: std::vec::Vec<Entry>,
    before: std::vec::Vec<i128>,
    after: std::vec::Vec<i128>,
    writes: state::Writes,
    submitter: Option<ScAddress>,
}

impl<'a, S> Probe<'a, S> {
    /// Describe the scenario. `setup` returns whatever `call` needs, such as addresses.
    ///
    /// Both closures run in every environment, so `call` may also deploy what it needs.
    pub fn new(setup: impl Fn(&Env) -> S + 'a, call: impl Fn(&Env, &S) -> Call + 'a) -> Self {
        Self {
            setup: Box::new(setup),
            call: Box::new(call),
            invariants: std::vec::Vec::new(),
            numbers: std::vec::Vec::new(),
            delay: 0,
            ledger: None,
            submitter: None,
            assumed: std::vec::Vec::new(),
        }
    }

    /// Take it for granted that this deployed contract, such as a smart wallet, signs what the
    /// call asks of it. May be used more than once.
    ///
    /// While signatures are checked, the contract is replaced by one that approves everything and
    /// has no other functions. The probe then answers what the wallet's approval permits. It does
    /// not test the wallet, and a call that uses the wallet's own functions will fail.
    pub fn assume_signed_by(mut self, who: impl Fn(&S) -> Address + 'a) -> Self {
        self.assumed.push(Box::new(who));
        self
    }

    fn assumed(&self, state: &S) -> std::vec::Vec<ScAddress> {
        self.assumed
            .iter()
            .map(|who| ScAddress::from(&who(state)))
            .collect()
    }

    /// Say who submits the transaction. Wallets then rely on the signature of the transaction
    /// itself, which nobody can move elsewhere, so that person's entries are not replayed.
    ///
    /// Use this only if the call can never be made any other way. A relayer or sponsored fees
    /// would bring the problem back, and this probe would no longer notice.
    pub fn submitted_by(mut self, who: impl Fn(&S) -> Address + 'a) -> Self {
        self.submitter = Some(Box::new(who));
        self
    }

    /// Start every run from this ledger state instead of an empty ledger.
    ///
    /// Contracts in the snapshot must be WASM. A contract that a test registered from Rust code
    /// has no WASM, and the host cannot call it after a reload.
    pub fn on_ledger(mut self, snapshot: LedgerSnapshot) -> Self {
        self.ledger = Some(Box::new(move || snapshot.clone().into()));
        self
    }

    /// Start every run from entries that `source` looks up when they are first needed, for
    /// example over RPC. `info` gives the ledger number, time and network.
    ///
    /// `source` is asked again in every run, so it should cache what it finds. The SDK panics
    /// when a source returns an error. To avoid that, record the error, return `Ok(None)`, and
    /// ignore the report afterwards.
    pub fn on_source(mut self, source: Rc<dyn SnapshotSource>, info: LedgerInfo) -> Self {
        self.ledger = Some(Box::new(move || SnapshotSourceInput {
            source: source.clone(),
            ledger_info: Some(info.clone()),
            snapshot: None,
        }));
        self
    }

    /// Submit detached entries this many ledgers after the scenario was set up, not at once.
    ///
    /// Whoever holds an entry chooses when to use it, up to its expiration ledger. Prices,
    /// deadlines and balances may have moved by then. Time advances five seconds a ledger.
    pub fn later(mut self, ledgers: u32) -> Self {
        self.delay = ledgers;
        self
    }

    /// Report a number, such as a balance, before the call, after it, and after a replay.
    pub fn watch(mut self, name: impl Into<String>, read: impl Fn(&Env, &S) -> i128 + 'a) -> Self {
        self.numbers.push((name.into(), Box::new(read)));
        self
    }

    /// Add something that must be true before the call, after the call, and after any part of the
    /// call is submitted alone. For a vault: "tokens held equal shares issued".
    pub fn invariant(
        mut self,
        name: impl Into<String>,
        holds: impl Fn(&Env, &S) -> bool + 'a,
    ) -> Self {
        self.invariants.push((name.into(), Box::new(holds)));
        self
    }

    /// Record the call, then submit every stray entry without it and report what happened.
    pub fn run(&self) -> Result<Report, ProbeError> {
        let base = self.baseline()?;
        let findings = (0..base.entries.len())
            .map(|p| self.examine(&base, p))
            .collect::<Result<_, _>>()?;
        Ok(Report {
            call: base.call,
            findings,
        })
    }

    fn examine(&self, base: &Baseline, position: usize) -> Result<Finding, ProbeError> {
        let entry = &base.entries[position];
        let without_replay = |verdict| Finding {
            entry: entry.clone(),
            verdict,
            after: std::vec::Vec::new(),
            watched: std::vec::Vec::new(),
            differences: std::vec::Vec::new(),
            call_still_works: None,
        };
        let submits = base.submitter.as_ref() == Some(&entry.authorizer);
        Ok(match (entry.tie(&base.call), entry.root()) {
            (Tie::Tied, _) => without_replay(Verdict::Tied),
            _ if submits => without_replay(Verdict::Covered),
            (Tie::Stray, Some(root)) => match self.replay(base, position, &root, &[])? {
                Ok(finding) => finding,
                Err(Verdict::Refused(why)) => {
                    // Refused alone, but an earlier stray entry may be what it was waiting for.
                    let earlier = base.strays_before(position);
                    let retry = match earlier.is_empty() {
                        true => Err(Verdict::Refused(why.clone())),
                        false => self.replay(base, position, &root, &earlier)?,
                    };
                    retry.unwrap_or_else(|verdict| match verdict {
                        Verdict::Skipped(_) => without_replay(verdict),
                        _ => without_replay(Verdict::Refused(why)),
                    })
                }
                Err(verdict) => without_replay(verdict),
            },
            (Tie::Creation, _) | (Tie::Stray, None) => {
                without_replay(Verdict::Skipped(Skip::Creation))
            }
        })
    }

    /// Submit `root` alone, holding only the signature on the entry at `position`. The inner error
    /// is the verdict when the replay could not start or was refused.
    ///
    /// The stray calls in `earlier` are submitted first. Those that fail are left out, as anyone
    /// doing this for real would leave them out.
    fn replay(
        &self,
        base: &Baseline,
        position: usize,
        root: &Call,
        earlier: &[(usize, Call)],
    ) -> Result<Result<Finding, Verdict>, ProbeError> {
        let run = self.again(&base.start)?;
        Ok(self.replay_in(run, base, position, root, earlier))
    }

    fn replay_in(
        &self,
        (env, state, call): (Env, S, Call),
        base: &Baseline,
        position: usize,
        root: &Call,
        earlier: &[(usize, Call)],
    ) -> Result<Finding, Verdict> {
        let entry = &base.entries[position];
        let assumed = self.assumed(&state);
        can_sign(&env, &entry.authorizer, &assumed)
            .map_err(|why| Verdict::Skipped(Skip::Authorizer(why)))?;
        env.ledger().with_mut(|ledger| {
            ledger.sequence_number = ledger.sequence_number.saturating_add(self.delay);
            ledger.timestamp = ledger
                .timestamp
                .saturating_add(u64::from(self.delay) * SECONDS_PER_LEDGER);
        });
        let mut held = std::vec::Vec::new();
        for (index, _) in earlier {
            let entry = &base.entries[*index];
            if can_sign(&env, &entry.authorizer, &assumed).is_ok() {
                held.push((*index, entry));
            }
        }
        held.push((position, entry));
        enforce(&env, &held);
        let start = state::read(&env);
        let mut after = std::vec::Vec::new();
        for (index, call) in earlier {
            match invoke(&env, call) {
                Ok(_) => after.push(*index),
                Err(Failure::Refused(_)) => {}
                Err(Failure::Exhausted) => return Err(Verdict::Skipped(Skip::Exhausted)),
            }
            // The host uses up its list of entries with every call, so hand them over again.
            // Nonces that were spent stay spent.
            enforce(&env, &held);
        }
        invoke(&env, root).map_err(|why| match why {
            Failure::Refused(why) => Verdict::Refused(why),
            Failure::Exhausted => Verdict::Skipped(Skip::Exhausted),
        })?;
        let writes = self.writes(&start, &env);
        let broken = self.broken(&env, &state);
        let watched = self
            .read(&env, &state)
            .into_iter()
            .enumerate()
            .map(|(i, detached)| Watched {
                name: self.numbers[i].0.clone(),
                before: base.before[i],
                intended: base.after[i],
                detached,
            })
            .collect();
        // The nonce on this entry is now spent, so the call it was signed for usually fails.
        enforce(
            &env,
            &base
                .entries
                .iter()
                .enumerate()
                .collect::<std::vec::Vec<_>>(),
        );
        let call_still_works = Some(invoke(&env, &call).is_ok());
        Ok(Finding {
            entry: entry.clone(),
            call_still_works,
            after,
            verdict: if broken.is_empty() {
                Verdict::Detached
            } else {
                Verdict::Broken(broken)
            },
            watched,
            differences: state::differences(&base.writes, &writes),
        })
    }

    /// What changed in `env` since `start`.
    fn writes(&self, start: &state::State, env: &Env) -> state::Writes {
        let ledger = self.ledger.as_ref().map(|ledger| ledger().source);
        state::writes(start, &state::read(env), |key| {
            let (entry, _) = ledger.as_ref()?.get(&Rc::new(key.clone())).ok()??;
            Some(entry.data.clone())
        })
    }

    fn read(&self, env: &Env, state: &S) -> std::vec::Vec<i128> {
        self.numbers
            .iter()
            .map(|(_, read)| read(env, state))
            .collect()
    }

    /// Names of the invariants that are false now.
    fn broken(&self, env: &Env, state: &S) -> std::vec::Vec<String> {
        self.invariants
            .iter()
            .filter(|(_, holds)| !holds(env, state))
            .map(|(name, _)| name.clone())
            .collect()
    }

    fn check_invariants(&self, env: &Env, state: &S) -> Result<(), ProbeError> {
        match self.broken(env, state).into_iter().next() {
            Some(name) => Err(ProbeError::InvariantNeverHeld(name)),
            None => Ok(()),
        }
    }

    /// Find the entries the call needs, then confirm the call works when only those are signed.
    pub fn record(&self) -> Result<(Call, std::vec::Vec<Entry>), ProbeError> {
        self.baseline().map(|base| (base.call, base.entries))
    }

    fn baseline(&self) -> Result<Baseline, ProbeError> {
        let (env, _state, call) = self.fresh();
        let start = Start::read(&env, &call);
        env.mock_all_auths_allowing_non_root_auth();
        invoke(&env, &call).map_err(|why| ProbeError::CallFailed(why.to_string()))?;
        let entries = recorded(&env);
        self.confirm(call, entries, start)
    }

    /// Granting everything hides mistakes that the network would refuse, such as a contract that
    /// forgets `authorize_as_current_contract`. Replays on top of such a call would mean nothing.
    ///
    /// Returns what that run looked like.
    fn confirm(
        &self,
        call: Call,
        entries: std::vec::Vec<Entry>,
        first: Start,
    ) -> Result<Baseline, ProbeError> {
        let (env, state, _) = self.again(&first)?;
        self.check_invariants(&env, &state)?;
        let before = self.read(&env, &state);
        let assumed = self.assumed(&state);
        let mut signed = std::vec::Vec::new();
        let mut unsupported = None;
        for (position, entry) in entries.iter().enumerate() {
            match can_sign(&env, &entry.authorizer, &assumed) {
                Ok(()) => signed.push((position, entry)),
                Err(why) => {
                    unsupported.get_or_insert((entry.authorizer.clone(), why));
                }
            }
        }
        enforce(&env, &signed);
        let start = state::read(&env);
        invoke(&env, &call).map_err(|why| match unsupported {
            Some((address, reason)) => ProbeError::Unsupported(address, reason),
            None => ProbeError::NotEnforceable(why.to_string()),
        })?;
        self.check_invariants(&env, &state)?;
        let after = self.read(&env, &state);
        let writes = self.writes(&start, &env);
        let submitter = self
            .submitter
            .as_ref()
            .map(|who| ScAddress::from(&who(&state)));
        Ok(Baseline {
            start: first,
            call,
            entries,
            before,
            after,
            writes,
            submitter,
        })
    }

    /// A new environment that has to start like the first one.
    fn again(&self, first: &Start) -> Result<(Env, S, Call), ProbeError> {
        let (env, state, call) = self.fresh();
        match first.difference(&Start::read(&env, &call)) {
            Some(what) => Err(ProbeError::NotRepeatable(what)),
            None => Ok((env, state, call)),
        }
    }

    fn fresh(&self) -> (Env, S, Call) {
        let config = EnvTestConfig {
            capture_snapshot_at_drop: false,
        };
        let env = match &self.ledger {
            None => Env::new_with_config(config),
            Some(ledger) => {
                let mut env = Env::from_ledger_snapshot(ledger());
                env.set_config(config);
                env
            }
        };
        // Over the network's limits the SDK panics, which would end the program instead of the
        // probe. `invoke` sets a budget that ends in an ordinary error.
        env.cost_estimate().disable_resource_limits();
        env.mock_all_auths();
        let state = (self.setup)(&env);
        let call = (self.call)(&env, &state);
        env.set_auths(&[]);
        (env, state, call)
    }
}

fn recorded(env: &Env) -> std::vec::Vec<Entry> {
    let last = env.to_snapshot().auth.0.pop().unwrap_or_default();
    last.into_iter()
        .map(|(authorizer, invocation)| Entry {
            authorizer,
            invocation,
        })
        .collect()
}

/// Why a call did not go through.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Failure {
    /// The contract or the host said no.
    Refused(String),
    /// The call ran out of its budget, so nobody knows what it would have done.
    Exhausted,
}

impl std::fmt::Display for Failure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Refused(why) => f.write_str(why),
            Self::Exhausted => f.write_str("the call ran out of its budget"),
        }
    }
}

/// Make `call` within a fixed budget.
pub(crate) fn invoke(env: &Env, call: &Call) -> Result<ScVal, Failure> {
    env.cost_estimate()
        .budget()
        .reset_limits(MAX_INSTRUCTIONS, MAX_MEMORY);
    // The host panics when a call runs out of budget, even through `try_invoke_contract`. Every
    // other failure comes back as an error. After a panic the environment is not used again.
    let outcome = catch_unwind(AssertUnwindSafe(|| attempt(env, call)));
    let outcome = outcome.map_err(|_| Failure::Exhausted)?;
    // Setup, invariants and watched numbers belong to the caller and are not limited.
    env.cost_estimate().budget().reset_unlimited();
    outcome.map_err(Failure::Refused)
}

/// Make `call` and turn any error into a short description.
fn attempt(env: &Env, call: &Call) -> Result<ScVal, String> {
    let (contract, function, args) = call
        .to_host(env)
        .ok_or_else(|| "the call cannot be rebuilt in the host".to_string())?;
    match env.try_invoke_contract::<Val, Error>(&contract, &function, args) {
        Ok(Ok(value)) => Ok(ScVal::try_from_val(env, &value).unwrap_or(ScVal::Void)),
        Ok(Err(_)) => Err("the result could not be read".to_string()),
        Err(Ok(error)) => Err(format!("{error:?}")),
        Err(Err(InvokeError::Contract(code))) => Err(format!("Error(Contract, #{code})")),
        Err(Err(InvokeError::Abort)) => Err("the host aborted the call".to_string()),
    }
}

/// Short form of an address for reports: the first and last four characters.
pub(crate) fn short(address: &ScAddress) -> String {
    let full = address.to_string();
    match (full.get(..4), full.get(full.len().saturating_sub(4)..)) {
        (Some(head), Some(tail)) if full.len() > 8 => format!("{head}…{tail}"),
        _ => full,
    }
}
