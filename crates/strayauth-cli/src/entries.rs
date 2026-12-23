//! `strayauth entries`: classify the entries attached to a transaction, offline.

use crate::tx::ContractTx;
use soroban_sdk::xdr::{ScAddress, SorobanAuthorizationEntry, SorobanCredentials};
use strayauth::{Entry, Tie};

/// One attached entry.
#[derive(Debug, PartialEq, Eq)]
pub struct Attached {
    /// Who authorizes it.
    pub authorizer: ScAddress,
    /// Whether the transaction's own signature carries it. Such an entry cannot be taken out of
    /// the transaction, so it is never stray in practice.
    pub by_source: bool,
    /// How it relates to the call.
    pub tie: Tie,
    /// The function it starts at.
    pub root: String,
}

impl Attached {
    /// Whether someone who sees this entry could submit it without the call.
    pub fn is_exposed(&self) -> bool {
        !self.by_source && self.tie != Tie::Tied
    }
}

/// Classify every entry in the transaction.
pub fn classify(tx: &ContractTx) -> Vec<Attached> {
    tx.auth
        .iter()
        .map(|entry| classify_one(tx, entry))
        .collect()
}

fn classify_one(tx: &ContractTx, attached: &SorobanAuthorizationEntry) -> Attached {
    let (authorizer, by_source) = match &attached.credentials {
        SorobanCredentials::SourceAccount => (tx.source.clone(), true),
        // The newer kinds also sign the authorizer's address, but still not the transaction's
        // call, so they can be lifted out just the same.
        SorobanCredentials::Address(credentials) | SorobanCredentials::AddressV2(credentials) => {
            (credentials.address.clone(), false)
        }
        SorobanCredentials::AddressWithDelegates(credentials) => {
            (credentials.address_credentials.address.clone(), false)
        }
    };
    let entry = Entry {
        authorizer,
        invocation: attached.root_invocation.clone(),
    };
    Attached {
        by_source,
        tie: entry.tie(&tx.call),
        root: entry
            .root()
            .map_or("contract creation".to_string(), |call| call.function()),
        authorizer: entry.authorizer,
    }
}

/// The report `strayauth entries` prints.
pub fn text(tx: &ContractTx, attached: &[Attached]) -> String {
    let mut out = format!("call {}\n", tx.call.function());
    if attached.is_empty() {
        out += "  no authorization entries attached; simulate the transaction first\n";
    }
    for entry in attached {
        let line = match (entry.is_exposed(), entry.by_source, entry.tie) {
            (true, _, Tie::Creation) => "STRAY  starts at a contract creation",
            (true, _, _) => "STRAY  can be submitted without the call",
            (false, true, _) => "ok     covered by the transaction signature",
            (false, false, _) => "ok     starts at the call itself",
        };
        out += &format!("  {line}: {} signs {}\n", entry.authorizer, entry.root);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::tx::{
        decode,
        tests::{args, envelope, invoke},
    };
    use soroban_sdk::xdr::{
        ScVal, SorobanAddressCredentials, SorobanAuthorizedFunction, SorobanAuthorizedInvocation,
        VecM,
    };

    fn attached(function: &str, by_source: bool) -> Vec<Attached> {
        let credentials = if by_source {
            SorobanCredentials::SourceAccount
        } else {
            SorobanCredentials::Address(SorobanAddressCredentials {
                address: args(5, "x").contract_address,
                nonce: 1,
                signature_expiration_ledger: 1,
                signature: ScVal::Void,
            })
        };
        let entry = SorobanAuthorizationEntry {
            credentials,
            root_invocation: SorobanAuthorizedInvocation {
                function: SorobanAuthorizedFunction::ContractFn(args(9, function)),
                sub_invocations: VecM::default(),
            },
        };
        let text = envelope(1, None, invoke(args(9, "deposit"), vec![entry]));
        classify(&decode(&text).unwrap())
    }

    #[test]
    fn an_address_entry_for_another_call_is_exposed() {
        assert!(attached("transfer", false)[0].is_exposed());
    }

    #[test]
    fn an_address_entry_for_the_call_is_not() {
        assert!(!attached("deposit", false)[0].is_exposed());
    }

    #[test]
    fn a_source_account_entry_is_never_exposed() {
        let found = attached("transfer", true);
        assert_eq!(found[0].tie, Tie::Stray);
        assert!(!found[0].is_exposed());
    }
}
