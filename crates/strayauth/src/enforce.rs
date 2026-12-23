//! Turn recorded entries into signed ones, so the host checks them as it would on the network.

use crate::Entry;
use soroban_sdk::{
    testutils::{MockAuth, MockAuthInvoke},
    xdr::{
        LedgerEntryData, LedgerKey, ScAddress, ScVal, SorobanAddressCredentials,
        SorobanAuthorizationEntry, SorobanCredentials,
    },
    Address, Env, TryFromVal, Vec,
};

/// Ledgers for which the test signatures stay valid. Replays happen within one ledger.
const VALID_FOR: u32 = 100;

/// Why an address cannot be given a test signature.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unsupported {
    /// The address is a contract the scenario deployed, so replacing its `__check_auth` would
    /// change the scenario.
    DeployedContract,
    /// The address is a classic `G...` account, which needs a real signature.
    ClassicAccount,
}

impl std::fmt::Display for Unsupported {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            Self::DeployedContract => "the authorizer is a contract deployed by the scenario",
            Self::ClassicAccount => "the authorizer is a classic account",
        })
    }
}

/// Check whether this library can sign for `authorizer` in `env`.
pub(crate) fn can_sign(env: &Env, authorizer: &ScAddress) -> Result<(), Unsupported> {
    let ScAddress::Contract(_) = authorizer else {
        return Err(Unsupported::ClassicAccount);
    };
    let deployed = env.to_ledger_snapshot().ledger_entries.iter().any(|(key, (entry, _))| {
        matches!((&**key, &entry.data), (LedgerKey::ContractData(k), LedgerEntryData::ContractData(_))
            if k.contract == *authorizer && k.key == ScVal::LedgerKeyContractInstance)
    });
    if deployed {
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
        accept_any_signature(env, &entry.authorizer);
    }
    let expires = env.ledger().sequence().saturating_add(VALID_FOR);
    let signed: std::vec::Vec<_> = entries
        .iter()
        .map(|(position, entry)| SorobanAuthorizationEntry {
            credentials: SorobanCredentials::Address(SorobanAddressCredentials {
                address: entry.authorizer.clone(),
                nonce: *position as i64 + 1,
                signature_expiration_ledger: expires,
                signature: ScVal::Void,
            }),
            root_invocation: entry.invocation.clone(),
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
