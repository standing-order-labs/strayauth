//! Read the contract call and its authorization entries out of a transaction.

use soroban_sdk::xdr::{
    FeeBumpTransactionInnerTx, HostFunction, Limits, MuxedAccount, Operation, OperationBody,
    ReadXdr, ScAddress, SorobanAuthorizationEntry, TransactionEnvelope,
};
use strayauth::Call;

/// The contract call in a transaction.
#[derive(Debug, PartialEq, Eq)]
pub struct ContractTx {
    /// The account whose signature on the transaction also authorizes the call.
    pub source: ScAddress,
    /// The call itself.
    pub call: Call,
    /// Entries already attached. Empty in a transaction that has not been simulated.
    pub auth: Vec<SorobanAuthorizationEntry>,
}

/// Why a transaction cannot be checked.
#[derive(Debug, PartialEq, Eq)]
pub enum TxError {
    /// The text is not a base64 transaction envelope.
    NotAnEnvelope(String),
    /// The transaction does something other than call one contract function.
    NotAContractCall,
}

impl std::fmt::Display for TxError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NotAnEnvelope(why) => {
                write!(f, "this is not a base64 transaction envelope: {why}")
            }
            Self::NotAContractCall => {
                f.write_str("the transaction does not call a contract function")
            }
        }
    }
}

impl std::error::Error for TxError {}

/// Decode a base64 envelope, signed or not.
pub fn decode(text: &str) -> Result<ContractTx, TxError> {
    // Real envelopes stay far below these limits. They stop hostile input from exhausting memory.
    let limits = Limits {
        depth: 500,
        len: 1_000_000,
    };
    let envelope = TransactionEnvelope::from_xdr_base64(text.trim(), limits)
        .map_err(|error| TxError::NotAnEnvelope(error.to_string()))?;
    let (source, operations) = match &envelope {
        TransactionEnvelope::Tx(v1) => (&v1.tx.source_account, &v1.tx.operations),
        TransactionEnvelope::TxFeeBump(bump) => match &bump.tx.inner_tx {
            FeeBumpTransactionInnerTx::Tx(v1) => (&v1.tx.source_account, &v1.tx.operations),
        },
        TransactionEnvelope::TxV0(_) => return Err(TxError::NotAContractCall),
    };
    let [Operation {
        source_account,
        body: OperationBody::InvokeHostFunction(op),
    }] = operations.as_slice()
    else {
        return Err(TxError::NotAContractCall);
    };
    let HostFunction::InvokeContract(args) = &op.host_function else {
        return Err(TxError::NotAContractCall);
    };
    Ok(ContractTx {
        source: account(source_account.as_ref().unwrap_or(source)),
        call: Call::from(args.clone()),
        auth: op.auth.to_vec(),
    })
}

fn account(muxed: &MuxedAccount) -> ScAddress {
    ScAddress::Account(muxed.clone().account_id())
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;
    use soroban_sdk::xdr::{
        InvokeContractArgs, InvokeHostFunctionOp, Memo, Preconditions, ScSymbol, SequenceNumber,
        Transaction, TransactionExt, TransactionV1Envelope, Uint256, VecM, WriteXdr,
    };

    pub(crate) fn args(contract: u8, function: &str) -> InvokeContractArgs {
        InvokeContractArgs {
            contract_address: ScAddress::Contract(soroban_sdk::xdr::ContractId(
                soroban_sdk::xdr::Hash([contract; 32]),
            )),
            function_name: ScSymbol(function.try_into().unwrap()),
            args: VecM::default(),
        }
    }

    pub(crate) fn envelope(
        source: u8,
        operation_source: Option<u8>,
        body: OperationBody,
    ) -> String {
        let muxed = |byte| MuxedAccount::Ed25519(Uint256([byte; 32]));
        let operation = Operation {
            source_account: operation_source.map(muxed),
            body,
        };
        TransactionEnvelope::Tx(TransactionV1Envelope {
            tx: Transaction {
                source_account: muxed(source),
                fee: 100,
                seq_num: SequenceNumber(1),
                cond: Preconditions::None,
                memo: Memo::None,
                operations: vec![operation].try_into().unwrap(),
                ext: TransactionExt::V0,
            },
            signatures: VecM::default(),
        })
        .to_xdr_base64(Limits::none())
        .unwrap()
    }

    pub(crate) fn invoke(
        args: InvokeContractArgs,
        auth: Vec<SorobanAuthorizationEntry>,
    ) -> OperationBody {
        OperationBody::InvokeHostFunction(InvokeHostFunctionOp {
            host_function: HostFunction::InvokeContract(args),
            auth: auth.try_into().unwrap(),
        })
    }

    fn key_of(address: &ScAddress) -> String {
        address.to_string()
    }

    #[test]
    fn reads_the_call_and_the_source() {
        let text = envelope(1, None, invoke(args(9, "deposit"), vec![]));
        let tx = decode(&text).unwrap();
        assert_eq!(tx.call.function(), "deposit");
        assert!(tx.auth.is_empty());
        assert!(key_of(&tx.source).starts_with('G'));
    }

    #[test]
    fn the_operation_source_wins_over_the_transaction_source() {
        let plain = decode(&envelope(2, None, invoke(args(9, "f"), vec![]))).unwrap();
        let nested = decode(&envelope(1, Some(2), invoke(args(9, "f"), vec![]))).unwrap();
        assert_eq!(plain.source, nested.source);
    }

    #[test]
    fn surrounding_whitespace_is_ignored() {
        let text = envelope(1, None, invoke(args(9, "f"), vec![]));
        assert!(decode(&format!("\n {text}\r\n")).is_ok());
    }

    #[test]
    fn other_operations_are_refused() {
        let text = envelope(1, None, OperationBody::Inflation);
        assert_eq!(decode(&text), Err(TxError::NotAContractCall));
    }

    proptest::proptest! {
        #![proptest_config(proptest::prelude::ProptestConfig {
            failure_persistence: None,
            ..Default::default()
        })]

        /// Input comes from strangers. Whatever they send, the answer is a result, not a crash.
        #[test]
        fn damaged_envelopes_never_panic(
            cut in 0_usize..400,
            position in 0_usize..400,
            letter in "[A-Za-z0-9+/=]",
        ) {
            let mut text = envelope(1, Some(2), invoke(args(9, "deposit"), vec![]));
            if position < text.len() {
                text.replace_range(position..=position, &letter);
            }
            text.truncate(text.len().saturating_sub(cut));
            let _ = decode(&text);
        }

        #[test]
        fn arbitrary_text_never_panics(text in ".{0,200}") {
            let _ = decode(&text);
        }
    }

    #[test]
    fn text_that_is_not_an_envelope_is_refused() {
        for text in ["", "hello", "AAAA"] {
            assert!(
                matches!(decode(text), Err(TxError::NotAnEnvelope(_))),
                "{text:?}"
            );
        }
    }
}
