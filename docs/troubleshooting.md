# Troubleshooting

## In a test

**`the call under test failed`.** The scenario itself does not work, even with every authorization
granted. Check balances, constructor arguments and the order of arguments. The number in
`Error(Contract, #n)` is the contract's own error code.

**`the call passes with mocked authorization but not with signatures`.** The network would refuse this
call. Usually a contract spends its own tokens through another contract and does not call
`authorize_as_current_contract` first.

**`cannot sign for C...: the authorizer is a contract deployed by the scenario`.** A deployed contract
has to approve something as an account would. If it is a wallet, add `assume_signed_by`. If it is a
contract that spends its own tokens, it may need to call `authorize_as_current_contract`.

**`the scenario is not repeatable`.** A probe runs your closures again for every replay, and this time they
built another ledger or another call. The message names the first difference. Look for a counter, a clock, a
random number or a file that is read. Take addresses from `Address::generate`, which gives the same ones in
each new environment.

**`invariant ... is false even without a replay`.** Check it against the state right after `setup`.
An invariant such as "the order is paid" is false before the call. Write "money received means the
order is paid" instead.

**A test fails with `not shown to be tied` and the report says `SKIPPED`.** The entry was not
examined. This is not a finding. It means you have no answer for that entry.

**`mismatched types` between two versions of `soroban_sdk`.** Your contract and strayauth must use the
same version. This release needs 30.1.0.

## On the command line

**`this is not a base64 transaction envelope`.** Pass the whole envelope, not its hash. Use
`--build-only` with `stellar contract invoke`.

**`RPC: getLedgerEntries failed: HTTP status 429`.** The server limits requests, and was still busy
after four attempts. Wait, or use another server.

**`the network runs protocol 31, and this version of strayauth knows the rules up to protocol 30`.** The
network was upgraded, and its rules may have changed. Update strayauth. If there is no newer version,
open an issue.

**`the call under test failed` for a call that works in your app.** The call may depend on the ledger
time or on state that has changed. Build the transaction again.

## Building

**`error calling dlltool` on Windows.** rustup uses the `gnu` toolchain, which needs extra tools. Install
the Visual Studio C++ build tools and run `rustup set default-host x86_64-pc-windows-msvc`.

**`requires stellar-cli v30.0.0+` when building WASM.** Use `scripts/build-wasm.sh` or
`stellar contract build`. Plain `cargo build` for the WASM target does not work with this SDK.

**The first build is slow.** It compiles the Soroban host. Later builds reuse it.
