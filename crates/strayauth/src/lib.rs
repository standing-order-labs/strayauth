//! Test whether part of a signed Soroban call can be submitted on its own.
//!
//! A Soroban authorization entry names a *root* call. When that root is not the call the user
//! meant to make, whoever holds the signed entry can submit the root alone. This crate finds
//! those entries and replays them.
//!
//! ```
//! use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address, IntoVal};
//! use strayauth::{Call, Probe};
//! use vault_tied::VaultTied;
//!
//! let report = Probe::new(
//!     // The ledger before the call. Runs again for every replay.
//!     |env| {
//!         let user = Address::generate(env);
//!         let issuer = Address::generate(env);
//!         let token = env.register_stellar_asset_contract_v2(issuer).address();
//!         StellarAssetClient::new(env, &token).mint(&user, &1_000);
//!         (user, env.register(VaultTied, (token,)))
//!     },
//!     // The call the user means to make.
//!     |env, (user, vault)| {
//!         Call::new(env, vault, "deposit", (user, 100_i128).into_val(env)).unwrap()
//!     },
//! )
//! .run()?;
//!
//! report.assert_no_stray_auth();
//! # Ok::<(), strayauth::ProbeError>(())
//! ```
//!
//! Start with [`Probe`]. What a clean result does and does not mean is written down in
//! `docs/limitations.md` in the repository.

#![warn(missing_docs)]

mod account;
mod call;
mod enforce;
mod entry;
mod probe;
mod report;
mod state;

pub use call::{Call, CallError};
pub use enforce::Unsupported;
pub use entry::{Entry, Tie};
pub use probe::{Probe, ProbeError};
pub use report::{Finding, Report, Skip, Verdict, Watched};
/// Ledger entries and settings, as written by `stellar snapshot create`.
pub use soroban_ledger_snapshot::LedgerSnapshot;
pub use state::{Difference, Kind};
