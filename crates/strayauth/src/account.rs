//! Test signatures for classic `G...` accounts.
//!
//! The host checks these for real: it reads the account's signers from the ledger and verifies an
//! ed25519 signature. Nobody can sign with a stranger's key, so inside the test ledger only, the
//! account's signers are replaced by one key that this file owns.

use ed25519_dalek::{Signer as _, SigningKey};
use soroban_sdk::{
    xdr::{
        AccountId, HashIdPreimage, HashIdPreimageSorobanAuthorization, LedgerEntry,
        LedgerEntryData, LedgerKey, LedgerKeyAccount, Limits, ScBytes, ScMap, ScSymbol, ScVal,
        Signer, SignerKey, SorobanAddressCredentials, SorobanAuthorizedInvocation, Thresholds,
        Uint256, VecM, WriteXdr,
    },
    Bytes, Env,
};
use std::rc::Rc;

/// A fixed, public test key. It has no value on any network.
const TEST_KEY: [u8; 32] = *b"strayauth test key, never funded";

fn key(id: &AccountId) -> Rc<LedgerKey> {
    Rc::new(LedgerKey::Account(LedgerKeyAccount {
        account_id: id.clone(),
    }))
}

fn load(env: &Env, id: &AccountId) -> Option<LedgerEntry> {
    let (entry, _) = env.host().get_ledger_entry(&key(id)).ok()??;
    Some((*entry).clone())
}

pub(crate) fn exists(env: &Env, id: &AccountId) -> bool {
    load(env, id).is_some()
}

/// Make the test key the account's only signer. Does nothing if the account does not exist.
pub(crate) fn use_test_key(env: &Env, id: &AccountId) {
    let Some(mut entry) = load(env, id) else {
        return;
    };
    if let LedgerEntryData::Account(account) = &mut entry.data {
        let public = SigningKey::from_bytes(&TEST_KEY).verifying_key().to_bytes();
        let signer = Signer {
            key: SignerKey::Ed25519(Uint256(public)),
            weight: 255,
        };
        // Master key weight 0, then low, medium and high thresholds of 1.
        account.thresholds = Thresholds([0, 1, 1, 1]);
        account.signers = VecM::try_from(vec![signer]).unwrap_or_default();
    }
    // Failing to write leaves the old signers in place, and the host then refuses the signature.
    let _ = env.host().add_ledger_entry(&key(id), &Rc::new(entry), None);
}

/// Sign an entry the way a wallet does, but with the test key.
pub(crate) fn sign(
    env: &Env,
    credentials: &SorobanAddressCredentials,
    invocation: &SorobanAuthorizedInvocation,
) -> ScVal {
    let preimage = HashIdPreimage::SorobanAuthorization(HashIdPreimageSorobanAuthorization {
        network_id: env.ledger().network_id().to_array().into(),
        nonce: credentials.nonce,
        signature_expiration_ledger: credentials.signature_expiration_ledger,
        invocation: invocation.clone(),
    });
    sign_preimage(env, &preimage)
}

fn sign_preimage(env: &Env, preimage: &HashIdPreimage) -> ScVal {
    let bytes = preimage.to_xdr(Limits::none()).unwrap_or_default();
    let payload = env
        .crypto()
        .sha256(&Bytes::from_slice(env, &bytes))
        .to_array();
    let signing = SigningKey::from_bytes(&TEST_KEY);
    signature_value(
        &signing.verifying_key().to_bytes(),
        &signing.sign(&payload).to_bytes(),
    )
    .unwrap_or(ScVal::Void)
}

/// `[{ public_key, signature }]`, the shape the host expects for classic accounts.
fn signature_value(public: &[u8; 32], signature: &[u8; 64]) -> Option<ScVal> {
    let symbol = |name: &str| Some(ScVal::Symbol(ScSymbol(name.try_into().ok()?)));
    let bytes = |value: &[u8]| Some(ScVal::Bytes(ScBytes(value.to_vec().try_into().ok()?)));
    let map = ScMap::sorted_from([
        (symbol("public_key")?, bytes(public)?),
        (symbol("signature")?, bytes(signature)?),
    ])
    .ok()?;
    Some(ScVal::Vec(Some(
        vec![ScVal::Map(Some(map))].try_into().ok()?,
    )))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{enforce::enforce, probe::invoke, Call, Entry};
    use rewards::Rewards;
    use soroban_sdk::{
        testutils::Address as _,
        xdr::{
            HashIdPreimageSorobanAuthorizationWithAddress, ScAddress, SorobanAuthorizationEntry,
            SorobanAuthorizedFunction, SorobanCredentials,
        },
        Address, IntoVal,
    };

    /// A claim by a classic account, with the entry it needs.
    fn claim(env: &Env) -> (Call, Entry) {
        let who = env
            .register_stellar_asset_contract_v2(Address::generate(env))
            .issuer()
            .address();
        let rewards = env.register(Rewards, ());
        let call = Call::new(env, &rewards, "claim", (&who,).into_val(env)).unwrap();
        let entry = Entry {
            authorizer: ScAddress::from(&who),
            invocation: SorobanAuthorizedInvocation {
                function: SorobanAuthorizedFunction::ContractFn(call.as_xdr().clone()),
                sub_invocations: VecM::default(),
            },
        };
        (call, entry)
    }

    #[test]
    fn the_host_accepts_the_test_signature() {
        let env = Env::default();
        let (call, entry) = claim(&env);
        enforce(&env, &[(0, &entry)]);
        assert!(invoke(&env, &call).is_ok());
    }

    #[test]
    fn the_host_still_checks_what_was_signed() {
        let env = Env::default();
        let (call, mut entry) = claim(&env);
        if let SorobanAuthorizedFunction::ContractFn(args) = &mut entry.invocation.function {
            args.function_name = ScSymbol("other".try_into().unwrap());
        }
        enforce(&env, &[(0, &entry)]);
        assert!(invoke(&env, &call).is_err());
    }

    /// CAP-71 added credentials that also sign the authorizer's address. They still do not sign
    /// the transaction's own call, so an entry for an inner call works alone all the same.
    #[test]
    fn address_bound_credentials_do_not_tie_an_entry_to_the_outer_call() {
        let env = Env::default();
        let (inner_call, entry) = claim(&env);
        let ScAddress::Account(id) = &entry.authorizer else {
            panic!("expected an account")
        };
        use_test_key(&env, id);
        let expires = env.ledger().sequence() + 10;
        let preimage = HashIdPreimage::SorobanAuthorizationWithAddress(
            HashIdPreimageSorobanAuthorizationWithAddress {
                network_id: env.ledger().network_id().to_array().into(),
                address: entry.authorizer.clone(),
                nonce: 1,
                signature_expiration_ledger: expires,
                invocation: entry.invocation.clone(),
            },
        );
        env.set_auths(&[SorobanAuthorizationEntry {
            credentials: SorobanCredentials::AddressV2(SorobanAddressCredentials {
                address: entry.authorizer.clone(),
                nonce: 1,
                signature_expiration_ledger: expires,
                signature: sign_preimage(&env, &preimage),
            }),
            root_invocation: entry.invocation.clone(),
        }]);
        assert_eq!(invoke(&env, &inner_call), Ok(ScVal::Void));
    }

    #[test]
    fn the_accounts_old_signers_no_longer_count() {
        let env = Env::default();
        let (_, entry) = claim(&env);
        let ScAddress::Account(id) = &entry.authorizer else {
            panic!("expected an account")
        };
        use_test_key(&env, id);
        let Some(LedgerEntry {
            data: LedgerEntryData::Account(account),
            ..
        }) = load(&env, id)
        else {
            panic!("the account exists")
        };
        assert_eq!(account.thresholds.0[0], 0, "master key weight");
        assert_eq!(account.signers.len(), 1);
    }
}
