//! The call a user means to make.

use soroban_sdk::{
    xdr::{InvokeContractArgs, ScAddress, ScSymbol, ScVal},
    Address, Env, Symbol, TryFromVal, Val, Vec,
};

/// One contract call: the contract, the function and its arguments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Call(InvokeContractArgs);

/// A call could not be described as XDR.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CallError {
    /// The function name is longer than the 32 characters a Soroban symbol allows.
    FunctionName(String),
    /// The argument at this position cannot be stored as an `ScVal`.
    Argument(u32),
    /// There are more arguments than an XDR vector can hold.
    TooManyArguments,
}

impl std::fmt::Display for CallError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::FunctionName(name) => write!(f, "`{name}` is not a valid function name"),
            Self::Argument(index) => write!(f, "argument {index} cannot be converted to XDR"),
            Self::TooManyArguments => write!(f, "too many arguments"),
        }
    }
}

impl std::error::Error for CallError {}

impl Call {
    /// Describe a call. Pass arguments the way `Env::invoke_contract` takes them:
    /// `(&user, 100_i128).into_val(&env)`.
    pub fn new(
        env: &Env,
        contract: &Address,
        function: &str,
        args: Vec<Val>,
    ) -> Result<Self, CallError> {
        let function_name = ScSymbol(
            function
                .try_into()
                .map_err(|_| CallError::FunctionName(function.to_string()))?,
        );
        let mut values = std::vec::Vec::new();
        for (index, value) in args.iter().enumerate() {
            values.push(
                ScVal::try_from_val(env, &value).map_err(|_| CallError::Argument(index as u32))?,
            );
        }
        Ok(Self(InvokeContractArgs {
            contract_address: ScAddress::from(contract),
            function_name,
            args: values.try_into().map_err(|_| CallError::TooManyArguments)?,
        }))
    }

    /// The XDR form of the call.
    pub fn as_xdr(&self) -> &InvokeContractArgs {
        &self.0
    }

    /// The function name.
    pub fn function(&self) -> String {
        self.0.function_name.0.to_utf8_string_lossy()
    }

    /// Whether both calls name the same contract and function, whatever their arguments.
    pub fn same_function(&self, other: &Call) -> bool {
        self.0.contract_address == other.0.contract_address
            && self.0.function_name == other.0.function_name
    }

    /// The parts `Env::invoke_contract` needs, rebuilt inside `env`.
    pub(crate) fn to_host(&self, env: &Env) -> Option<(Address, Symbol, Vec<Val>)> {
        let contract =
            Address::try_from_val(env, &ScVal::Address(self.0.contract_address.clone())).ok()?;
        let mut args = Vec::new(env);
        for value in self.0.args.iter() {
            args.push_back(Val::try_from_val(env, value).ok()?);
        }
        Some((contract, Symbol::new(env, &self.function()), args))
    }
}

impl From<InvokeContractArgs> for Call {
    fn from(args: InvokeContractArgs) -> Self {
        Self(args)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use soroban_sdk::{testutils::Address as _, IntoVal};

    #[test]
    fn keeps_function_and_arguments() {
        let env = Env::default();
        let contract = Address::generate(&env);
        let call = Call::new(
            &env,
            &contract,
            "deposit",
            (&contract, 7_i128).into_val(&env),
        )
        .unwrap();
        assert_eq!(call.function(), "deposit");
        assert_eq!(call.as_xdr().args.len(), 2);
    }

    #[test]
    fn rejects_a_function_name_that_is_too_long() {
        let env = Env::default();
        let contract = Address::generate(&env);
        let name = "a".repeat(33);
        assert_eq!(
            Call::new(&env, &contract, &name, Vec::new(&env)),
            Err(CallError::FunctionName(name))
        );
    }

    #[test]
    fn survives_a_round_trip_through_the_host() {
        let env = Env::default();
        let contract = Address::generate(&env);
        let call = Call::new(&env, &contract, "f", (1_u32, true).into_val(&env)).unwrap();
        let other = Env::default();
        let (address, name, args) = call.to_host(&other).unwrap();
        let rebuilt = Call::new(&other, &address, &call.function(), args).unwrap();
        assert_eq!(rebuilt, call);
        assert_eq!(name, Symbol::new(&other, "f"));
    }
}
