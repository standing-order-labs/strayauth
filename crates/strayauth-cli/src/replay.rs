//! `strayauth replay`: probe a transaction against the state of a live network, locally.

use crate::{
    rpc::{self, Found, RpcError, Transport},
    tx::ContractTx,
};
use soroban_sdk::{
    testutils::{HostError, Ledger as _, SnapshotSource},
    xdr::{LedgerEntry, LedgerKey, ScAddress},
    Address, Bytes, Env,
};
use std::{cell::RefCell, collections::BTreeMap, rc::Rc};
use strayauth::{Probe, ProbeError, Report};

/// The check could not be done.
#[derive(Debug, PartialEq, Eq)]
pub enum ReplayError {
    Rpc(RpcError),
    Probe(ProbeError),
    /// The network runs a newer protocol than the host inside this program.
    Protocol {
        network: u32,
        supported: u32,
    },
}

impl std::fmt::Display for ReplayError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Rpc(error) => error.fmt(f),
            Self::Probe(error) => error.fmt(f),
            Self::Protocol { network, supported } => write!(
                f,
                "the network runs protocol {network}, and this version of strayauth knows the \
                 rules up to protocol {supported}. Update strayauth"
            ),
        }
    }
}

impl std::error::Error for ReplayError {}

/// Fetches entries the first time they are needed and keeps them for later runs.
struct Remote<T> {
    rpc: T,
    cache: RefCell<BTreeMap<LedgerKey, Found>>,
    failure: RefCell<Option<RpcError>>,
}

impl<T: Transport> SnapshotSource for Remote<T> {
    fn get(
        &self,
        key: &Rc<LedgerKey>,
    ) -> Result<Option<(Rc<LedgerEntry>, Option<u32>)>, HostError> {
        let share = |found: &Found| found.clone().map(|(entry, live)| (Rc::new(entry), live));
        if let Some(found) = self.cache.borrow().get(key.as_ref()) {
            return Ok(share(found));
        }
        if self.failure.borrow().is_some() {
            return Ok(None);
        }
        match rpc::ledger_entry(&self.rpc, key) {
            Ok(found) => {
                let shared = share(&found);
                self.cache.borrow_mut().insert((**key).clone(), found);
                Ok(shared)
            }
            Err(error) => {
                // The SDK panics when a source returns an error, so remember it and say
                // "missing". `run` discards every result once a failure is recorded.
                *self.failure.borrow_mut() = Some(error);
                Ok(None)
            }
        }
    }
}

/// Probe the call in `tx` against the network behind `rpc`.
///
/// Detached parts are submitted `later` ledgers after the current one. The contracts in
/// `assume_signed` approve everything.
pub fn run(
    rpc: impl Transport + 'static,
    tx: &ContractTx,
    later: u32,
    assume_signed: &[ScAddress],
) -> Result<Report, ReplayError> {
    let env = Env::default();
    let sha256 = |bytes: &[u8]| {
        env.crypto()
            .sha256(&Bytes::from_slice(&env, bytes))
            .to_array()
    };
    let info = rpc::ledger_info(&rpc, sha256).map_err(ReplayError::Rpc)?;
    let supported = env.ledger().get().protocol_version;
    if info.protocol_version > supported {
        return Err(ReplayError::Protocol {
            network: info.protocol_version,
            supported,
        });
    }
    let remote = Rc::new(Remote {
        rpc,
        cache: RefCell::default(),
        failure: RefCell::default(),
    });
    let call = tx.call.clone();
    let mut probe = Probe::new(Env::clone, move |_, _| call.clone())
        .on_source(remote.clone(), info)
        .later(later);
    for wallet in assume_signed {
        probe = probe.assume_signed_by(move |env| address(env, wallet));
    }
    let outcome = probe.run();
    // A failed lookup looks like missing state to the host. Report it as what it is, so a
    // network problem can never turn into a clean result.
    if let Some(error) = remote.failure.borrow_mut().take() {
        return Err(ReplayError::Rpc(error));
    }
    outcome.map_err(ReplayError::Probe)
}

fn address(env: &Env, address: &ScAddress) -> Address {
    Address::from_str(env, &address.to_string())
}

/// The report `strayauth replay` prints.
pub fn text(tx: &ContractTx, report: &Report) -> String {
    let mut out = report.to_string();
    if report
        .detached()
        .any(|finding| finding.entry.authorizer == tx.source)
    {
        out += "note: this authorizer is also the transaction source. While they sign and submit \
                the transaction\n      themselves, nothing can be taken out of it. The finding \
                applies when someone else submits it.\n";
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tx::{
        decode,
        tests::{envelope, invoke},
    };
    use serde_json::{json, Value};
    use soroban_sdk::{
        testutils::Address as _,
        token::StellarAssetClient,
        xdr::{Limits, ReadXdr, WriteXdr},
        IntoVal,
    };
    use std::cell::Cell;
    use strayauth::{Call, Kind, LedgerSnapshot, Verdict};

    const VAULT: &[u8] = include_bytes!("../tests/fixtures/vault_loose.wasm");

    /// Serves a saved ledger the way an RPC server would.
    struct Server {
        ledger: LedgerSnapshot,
        lookups: Rc<Cell<u32>>,
        fail_after: u32,
    }

    impl Transport for Server {
        fn request(&self, method: &str, params: Value) -> Result<Value, RpcError> {
            match method {
                "getLatestLedger" => Ok(json!({
                    "protocolVersion": self.ledger.protocol_version,
                    "sequence": self.ledger.sequence_number,
                    "closeTime": "0"
                })),
                "getNetwork" => Ok(json!({ "passphrase": "a test network" })),
                "getLedgerEntries" => {
                    self.lookups.set(self.lookups.get() + 1);
                    if self.lookups.get() > self.fail_after {
                        return Err(RpcError("server went away".to_string()));
                    }
                    let text = params["keys"][0].as_str().unwrap();
                    let key = LedgerKey::from_xdr_base64(text, Limits::none()).unwrap();
                    let found = self.ledger.ledger_entries.iter().find(|(k, _)| **k == key);
                    Ok(
                        json!({ "entries": found.map(|(_, (entry, live))| vec![json!({
                        "xdr": entry.data.to_xdr_base64(Limits::none()).unwrap(),
                        "lastModifiedLedgerSeq": 1,
                        "liveUntilLedgerSeq": live
                    })]) }),
                    )
                }
                other => panic!("unexpected method {other}"),
            }
        }
    }

    fn server(fail_after: u32) -> (Server, ContractTx) {
        server_for(fail_after, Address::generate)
    }

    fn server_for(fail_after: u32, user: fn(&Env) -> Address) -> (Server, ContractTx) {
        let env = Env::default();
        env.mock_all_auths();
        let user = user(&env);
        let token = env
            .register_stellar_asset_contract_v2(Address::generate(&env))
            .address();
        StellarAssetClient::new(&env, &token).mint(&user, &1_000);
        let vault = env.register(VAULT, (token,));
        let call = Call::new(&env, &vault, "deposit", (&user, 100_i128).into_val(&env)).unwrap();
        let tx = decode(&envelope(1, None, invoke(call.as_xdr().clone(), vec![]))).unwrap();
        let ledger = env.to_ledger_snapshot();
        (
            Server {
                ledger,
                lookups: Rc::default(),
                fail_after,
            },
            tx,
        )
    }

    #[test]
    fn finds_the_stray_transfer_of_a_wasm_vault() {
        let (server, tx) = server(u32::MAX);
        let lookups = server.lookups.clone();
        let report = run(server, &tx, 0, &[]).unwrap();
        assert_eq!(report.findings.len(), 1);
        assert_eq!(report.findings[0].verdict, Verdict::Detached);
        let differences = &report.findings[0].differences;
        assert_eq!(
            differences.len(),
            1,
            "only the shares are missing: {differences:?}"
        );
        assert_eq!(differences[0].kind, Kind::Missing);
        assert!(
            lookups.get() < 20,
            "entries should be cached, got {} lookups",
            lookups.get()
        );
        assert!(!text(&tx, &report).contains("note:"));
        let table = crate::markdown::replay(&tx, &report);
        let row = table.lines().last().unwrap();
        assert!(row.starts_with("| ❌ | C"), "{row}");
        assert!(
            row.ends_with(
                "transfer | goes through, and the whole call no longer works afterwards |"
            ),
            "{row}"
        );
        let json = crate::json::replay(&tx, &report);
        assert_eq!(json["version"], 1);
        assert_eq!(json["findings"][0]["verdict"], "detached");
        assert_eq!(json["findings"][0]["root"]["function"], "transfer");
        assert_eq!(json["findings"][0]["differences"][0]["kind"], "missing");
        assert_eq!(json["findings"][0]["callStillWorks"], false);
    }

    #[test]
    fn a_failing_server_is_never_a_clean_result() {
        let (probe, tx) = server(u32::MAX);
        let lookups = probe.lookups.clone();
        run(probe, &tx, 0, &[]).unwrap();
        for fail_after in 0..lookups.get() {
            let (server, tx) = server(fail_after);
            let error = run(server, &tx, 0, &[]).unwrap_err();
            assert!(
                matches!(error, ReplayError::Rpc(_)),
                "after {fail_after}: {error:?}"
            );
        }
    }

    #[test]
    fn a_delay_does_not_change_the_verdict_when_nothing_expires() {
        let (server, tx) = server(u32::MAX);
        let report = run(server, &tx, 100, &[]).unwrap();
        assert_eq!(report.findings[0].verdict, Verdict::Detached);
    }

    #[test]
    fn a_newer_protocol_is_an_error_that_says_what_to_do() {
        let (mut server, tx) = server(u32::MAX);
        let lookups = server.lookups.clone();
        let supported = server.ledger.protocol_version;
        server.ledger.protocol_version += 1;
        let error = run(server, &tx, 0, &[]).unwrap_err();
        let network = supported + 1;
        assert_eq!(error, ReplayError::Protocol { network, supported });
        assert!(error.to_string().contains("Update strayauth"));
        assert_eq!(lookups.get(), 0, "no ledger entry is needed to know this");
    }

    #[test]
    fn a_smart_wallet_is_an_error_until_its_signature_is_assumed() {
        // Any deployed contract will do: what matters is that something exists at the address.
        let wallet = |env: &Env| env.register(VAULT, (Address::generate(env),));
        let (first, tx) = server_for(u32::MAX, wallet);
        let error = run(first, &tx, 0, &[]).unwrap_err();
        assert!(
            matches!(error, ReplayError::Probe(ProbeError::Unsupported(..))),
            "{error:?}"
        );

        let (second, tx) = server_for(u32::MAX, wallet);
        let soroban_sdk::xdr::ScVal::Address(user) = &tx.call.as_xdr().args[0] else {
            panic!("the first argument is the user")
        };
        let report = run(second, &tx, 0, std::slice::from_ref(user)).unwrap();
        assert_eq!(report.findings[0].verdict, Verdict::Detached);
    }

    #[test]
    fn a_call_that_fails_is_reported_as_such() {
        let (server, mut tx) = server(u32::MAX);
        let mut args = tx.call.as_xdr().clone();
        args.args = vec![].try_into().unwrap();
        tx.call = Call::from(args);
        assert!(matches!(
            run(server, &tx, 0, &[]),
            Err(ReplayError::Probe(ProbeError::CallFailed(_)))
        ));
    }

    #[test]
    fn a_source_that_signs_its_own_transaction_gets_a_note() {
        let (server, mut tx) = server(u32::MAX);
        let report = run(server, &tx, 0, &[]).unwrap();
        tx.source = report.findings[0].entry.authorizer.clone();
        assert!(text(&tx, &report).contains("note:"));
    }
}
