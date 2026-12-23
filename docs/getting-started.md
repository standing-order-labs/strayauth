# Getting started

## See it work

You need [Rust](https://rustup.rs). The right version installs itself from `rust-toolchain.toml`.
A C compiler is needed too: see [Set up](development.md#set-up).

```sh
git clone https://github.com/standing-order-labs/strayauth
cd strayauth
cargo run --example vaults
```

The first build takes a few minutes, because it compiles the Soroban host. The output compares two
vaults that differ by one line:

```text
vault-tied: deposit calls from.require_auth()
call CAAA…ITA4.deposit
  ok       CAAA…D2KM signs CAAA…ITA4.deposit, which is the call itself

vault-loose: deposit does not
call CAAA…ITA4.deposit
  BROKEN   CAAA…D2KM signs CBUS…IUNF.transfer; submitted alone it breaks:
             tokens held equal shares issued
             user tokens: 1000 before, 900 as intended, 900 after the replay
             user shares: 0 before, 100 as intended, 0 after the replay
             never written: CAAA…ITA4 Shares(CAAA…D2KM)
             the call the user signed for no longer works
```

## Add it to your contract

The crate is not on crates.io yet. Use the repository:

```toml
[dev-dependencies]
strayauth = { git = "https://github.com/standing-order-labs/strayauth" }
```

It needs soroban-sdk 30.1.0, the same version your contract has to use.

Write one test for each function that moves something on behalf of a user:

```rust
use soroban_sdk::{testutils::Address as _, token::StellarAssetClient, Address, IntoVal};
use strayauth::{Call, Probe};

#[test]
fn a_deposit_cannot_be_taken_apart() {
    Probe::new(
        // The ledger before the call. Runs again for every replay.
        |env| {
            let user = Address::generate(env);
            let issuer = Address::generate(env);
            let token = env.register_stellar_asset_contract_v2(issuer).address();
            StellarAssetClient::new(env, &token).mint(&user, &1_000);
            let vault = env.register(Vault, (token,));
            (user, vault)
        },
        // The call the user means to make.
        |env, (user, vault)| {
            Call::new(env, vault, "deposit", (user, 100_i128).into_val(env)).unwrap()
        },
    )
    .run()
    .unwrap()
    .assert_no_stray_auth();
}
```

If it fails, the message shows which inner call can be submitted alone and what would be missing
afterwards. [Concepts](concepts.md#repair) explains the repair.

## Next

- [Writing probes](guides/writing-probes.md): invariants, delays, batches.
- [Checking a transaction](guides/checking-transactions.md): the command line, for contracts already
  on a network.
