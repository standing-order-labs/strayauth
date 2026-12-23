//! Test whether part of a signed Soroban call can be submitted on its own.
//!
//! A Soroban authorization entry names a *root* call. When that root is not the call the user
//! meant to make, whoever holds the signed entry can submit the root alone. This crate finds
//! those entries and replays them.

mod account;
pub mod call;
pub mod enforce;
pub mod entry;
pub mod probe;
pub mod report;
pub mod state;

pub use call::Call;
pub use enforce::Unsupported;
pub use entry::{Entry, Tie};
pub use probe::{Probe, ProbeError};
pub use report::{Finding, Report, Skip, Verdict, Watched};
/// Ledger entries and settings, as written by `stellar snapshot create`.
pub use soroban_ledger_snapshot::LedgerSnapshot;
pub use state::{Difference, Kind};
