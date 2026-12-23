# Development

## Set up

You need [rustup](https://rustup.rs). It reads `rust-toolchain.toml` and installs Rust 1.95.0 with the
WASM target. Two more tools are needed only for some work:

| Tool | For |
| --- | --- |
| [stellar-cli](https://developers.stellar.org/docs/tools/cli/install-cli) 30.1.0 | building WASM, the testnet demo |
| Node.js 22 | the docs checker, the testnet demo |

**Linux.** Install a C compiler (`build-essential` on Debian and Ubuntu).

**Windows.** Install the Visual Studio C++ build tools. Run the scripts in Git Bash. If rustup picked
the `gnu` toolchain, `rustup set default-host x86_64-pc-windows-msvc` changes that.

## Checks

CI runs these on Linux, and the tests on Windows too. Run them before you open a pull request:

```sh
cargo fmt --all -- --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

When you touched the docs or the scripts:

```sh
node --test "scripts/*.test.mjs"
node scripts/check-docs.mjs
```

When you touched a specimen:

```sh
scripts/build-wasm.sh
```

## Work faster

```sh
cargo test -p strayauth --test replay    # one file
cargo test -p strayauth-cli              # one crate
cargo run --example vaults               # see the printed report
```

## Where things go

- A new kind of scenario: a file in `crates/strayauth/tests`. Shared setup is in
  `crates/strayauth/tests/common/mod.rs`.
- A new specimen: a crate under `contracts/`, its name in `scripts/build-wasm.sh`, and its rows in
  [Specimens](specimens.md).
- A change that someone may ask "why?" about: a [decision record](adr/README.md).
- Any change that users notice: a line in the [changelog](../CHANGELOG.md).

[Architecture](architecture.md) explains the modules.

## Test snapshots

The SDK writes `test_snapshots/` folders when tests run. They are ignored by git. Do not commit them.
