//! Turn recorded entries into signed ones, so the host checks them as it would on the network.

use crate::{account, Entry};
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    xdr::{
        ContractDataDurability, LedgerKey, LedgerKeyContractData, ScAddress, ScVal,
        SorobanAddressCredentials, SorobanAuthorizationEntry, SorobanCredentials,
    },
    Address, Env, TryFromVal, Vec,
};
use std::rc::Rc;

/// Ledgers for which the test signatures stay valid. Replays happen within one ledger.
const VALID_FOR: u32 = 100;

/// Why an address cannot be given a test signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// The address is a contract the scenario deployed, so replacing its `__check_auth` would
    /// change the scenario.
    DeployedContract,
    /// The address is a classic `G...` account that does not exist on the scenario's ledger. The
    /// host reads an account's signers from the ledger, so it cannot accept any signature for it.
    MissingAccount,
    /// The address is not one that can authorize contract calls.
    NotAnAuthorizer,
}

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DeployedContract => "the authorizer is a contract deployed by the scenario",
            Self::MissingAccount => "the authorizer's account does not exist on this ledger",
            Self::NotAnAuthorizer => "this kind of address cannot authorize contract calls",
        })
    }
}

/// Check whether this library can sign for `authorizer` in `env`.
///
/// `assumed` lists deployed contracts whose signature the author told us to take for granted.
pub(crate) fn can_sign(
    env: &Env,
    authorizer: &ScAddress,
    assumed: &[ScAddress],
) -> Result<(), Unsupported> {
    match authorizer {
        ScAddress::Contract(_) if assumed.contains(authorizer) => return Ok(()),
        ScAddress::Contract(_) => {}
        ScAddress::Account(id) if account::exists(env, id) => return Ok(()),
        ScAddress::Account(_) => return Err(Unsupported::MissingAccount),
        _ => return Err(Unsupported::NotAnAuthorizer),
    }
    let instance = Rc::new(LedgerKey::ContractData(LedgerKeyContractData {
        contract: authorizer.clone(),
        key: ScVal::LedgerKeyContractInstance,
        durability: ContractDataDurability::Persistent,
    }));
    // A failed read counts as deployed: better to report "not checked" than to replace a
    // contract that might exist.
    if !matches!(env.host().get_ledger_entry(&instance), Ok(None)) {
        Err(Unsupported::DeployedContract)
    } else {
        Ok(())
    }
}

/// Give `entries` test signatures and make the host enforce them and nothing else.
///
/// `nonces` holds the position of each entry in the recording. Reusing a position reuses the
/// nonce, which is what happens when the same signed entry is submitted twice.
pub(crate) fn enforce(env: &Env, entries: &[(usize, &Entry)]) {
    for (_, entry) in entries {
        match &entry.authorizer {
            ScAddress::Account(id) => account::use_test_key(env, id),
            other => accept_any_signature(env, other),
        }
    }
    let expires = env.ledger().sequence().saturating_add(VALID_FOR);
    let signed: std::vec::Vec<_> = entries
        .iter()
        .map(|(position, entry)| {
            let mut credentials = SorobanAddressCredentials {
                address: entry.authorizer.clone(),
                nonce: *position as i64 + 1,
                signature_expiration_ledger: expires,
                signature: ScVal::Void,
            };
            if let ScAddress::Account(_) = entry.authorizer {
                credentials.signature = account::sign(env, &credentials, &entry.invocation);
            }
            SorobanAuthorizationEntry {
                credentials: SorobanCredentials::Address(credentials),
                root_invocation: entry.invocation.clone(),
            }
        })
        .collect();
    env.set_auths(&signed);
}

/// Register the SDK's accept-everything account at `authorizer`. `mock_auths` is the public way
/// to do that; the entry it also sets is replaced straight away by `enforce`.
fn accept_any_signature(env: &Env, authorizer: &ScAddress) {
    if let Ok(address) = Address::try_from_val(env, &ScVal::Address(authorizer.clone())) {
        let invoke = MockAuthInvoke {
            contract: &address,
            fn_name: "unused",
            args: Vec::new(env),
            sub_invokes: &[],
        };
        env.mock_auths(&[MockAuth {
            address: &address,
            invoke: &invoke,
        }]);
    }
}
