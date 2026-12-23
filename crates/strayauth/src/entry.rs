//! Authorization entries and how they relate to the call they were made for.

use crate::Call;
use soroban_sdk::xdr::{ScAddress, SorobanAuthorizedFunction, SorobanAuthorizedInvocation};

/// Whether an entry can be used without the call it was signed for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tie {
    /// The entry starts at the call the user made, so it cannot authorize anything less.
    Tied,
    /// The entry starts at some inner call. Anyone holding it can submit that inner call alone.
    Stray,
    /// The entry starts at a contract creation, not at a contract call.
    Creation,
}

/// What one address authorized during a call.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    /// The address whose authorization is needed.
    pub authorizer: ScAddress,
    /// The tree of calls it authorizes.
    pub invocation: SorobanAuthorizedInvocation,
}

impl Entry {
    /// The call this entry starts at, or `None` when it starts at a contract creation.
    pub fn root(&self) -> Option<Call> {
        match &self.invocation.function {
            SorobanAuthorizedFunction::ContractFn(args) => Some(Call::from(args.clone())),
            SorobanAuthorizedFunction::CreateContractHostFn(_)
            | SorobanAuthorizedFunction::CreateContractV2HostFn(_) => None,
        }
    }

    /// Compare the entry with the call the user made.
    ///
    /// Only the contract and function are compared. A contract may authorize different arguments
    /// from the ones it was called with (`require_auth_for_args`), and such an entry still
    /// starts at the user's call.
    pub fn tie(&self, top: &Call) -> Tie {
        match self.root() {
            None => Tie::Creation,
            Some(root) if root.same_function(top) => Tie::Tied,
            Some(_) => Tie::Stray,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::xdr::{
        ContractExecutable, ContractIdPreimage, ContractIdPreimageFromAddress, CreateContractArgs,
        InvokeContractArgs, Uint256, VecM,
    };
    use soroban_sdk::{testutils::Address as _, Address, Env, IntoVal};

    fn entry(call: &Call) -> Entry {
        Entry {
            authorizer: call.as_xdr().contract_address.clone(),
            invocation: SorobanAuthorizedInvocation {
                function: SorobanAuthorizedFunction::ContractFn(call.as_xdr().clone()),
                sub_invocations: VecM::default(),
            },
        }
    }

    #[test]
    fn an_entry_that_starts_at_the_call_is_tied() {
        let env = Env::default();
        let vault = Address::generate(&env);
        let call = Call::new(&env, &vault, "deposit", (5_i128,).into_val(&env)).unwrap();
        assert_eq!(entry(&call).tie(&call), Tie::Tied);
    }

    #[test]
    fn different_authorized_arguments_are_still_tied() {
        let env = Env::default();
        let vault = Address::generate(&env);
        let call = Call::new(&env, &vault, "deposit", (5_i128,).into_val(&env)).unwrap();
        let scoped = Call::new(&env, &vault, "deposit", ().into_val(&env)).unwrap();
        assert_eq!(entry(&scoped).tie(&call), Tie::Tied);
    }

    #[test]
    fn an_entry_that_starts_at_another_contract_is_stray() {
        let env = Env::default();
        let (vault, token) = (Address::generate(&env), Address::generate(&env));
        let call = Call::new(&env, &vault, "deposit", ().into_val(&env)).unwrap();
        let inner = Call::new(&env, &token, "deposit", ().into_val(&env)).unwrap();
        assert_eq!(entry(&inner).tie(&call), Tie::Stray);
    }

    #[test]
    fn an_entry_that_starts_at_another_function_is_stray() {
        let env = Env::default();
        let vault = Address::generate(&env);
        let call = Call::new(&env, &vault, "batch", ().into_val(&env)).unwrap();
        let inner = Call::new(&env, &vault, "claim", ().into_val(&env)).unwrap();
        assert_eq!(entry(&inner).tie(&call), Tie::Stray);
    }

    #[test]
    fn a_contract_creation_is_reported_as_such() {
        let env = Env::default();
        let factory = Address::generate(&env);
        let call = Call::new(&env, &factory, "deploy", ().into_val(&env)).unwrap();
        let InvokeContractArgs {
            contract_address, ..
        } = call.as_xdr().clone();
        let creation = Entry {
            authorizer: contract_address.clone(),
            invocation: SorobanAuthorizedInvocation {
                function: SorobanAuthorizedFunction::CreateContractHostFn(CreateContractArgs {
                    contract_id_preimage: ContractIdPreimage::Address(
                        ContractIdPreimageFromAddress {
                            address: contract_address,
                            salt: Uint256([0; 32]),
                        },
                    ),
                    executable: ContractExecutable::StellarAsset,
                }),
                sub_invocations: VecM::default(),
            },
        };
        assert_eq!(creation.tie(&call), Tie::Creation);
        assert!(creation.root().is_none());
    }
}
