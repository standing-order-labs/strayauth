# strayauth

Test whether part of a signed Soroban call can be submitted on its own. For people who write Stellar
contracts that move something on behalf of a user.

[![CI](https://github.com/standing-order-labs/strayauth/actions/workflows/ci.yml/badge.svg)](https://github.com/standing-order-labs/strayauth/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/standing-order-labs/strayauth)](https://github.com/standing-order-labs/strayauth/releases/latest)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)
[![Status: early, unaudited](https://img.shields.io/badge/status-early%20%C2%B7%20unaudited-orange)](#status)

## The problem

A vault's `deposit` moves a user's tokens and gives them shares. It forgets one line,
`from.require_auth()`. Everything still works, because the token contract checks the user. The tests
pass and the balances are right.

But the user's signature now covers only the transfer, not the deposit. If a relayer or anyone else
sees the signed entry before it is used, they can submit the transfer alone. The vault gets the
tokens, the user gets no shares, and the real deposit fails afterwards because its signature is used
up.

We call such a signature a *stray authorization*. strayauth finds them by doing it: it records what a
call asks people to sign, submits each stray part alone in a local copy of the ledger, and reports
what happened.

## Status

Early. Nobody outside the project has reviewed the code, and we know of no users. Please use the
[latest release](https://github.com/standing-order-labs/strayauth/releases/latest). The library and the command line work and are tested on Linux and Windows. The fault
itself was reproduced on testnet.

How often real contracts have it is not known. In a sample of 230 testnet ledgers on 2026-12-23, 6 of
the 340 calls that carried address-signed entries had a stray one. The
[FAQ](docs/faq.md) has the full numbers and what they do not show. When users always submit their own
transactions, nothing is exposed.

## On testnet

| | |
| --- | --- |
| Vault without the check | [`CCEIEN46…RGUIN`](https://stellar.expert/explorer/testnet/contract/CCEIEN462F3QCUX3WHK2ZANVF5EGPKBGLDWNGATH4PR65QTUKRJRGUIN) |
| A transfer submitted without its deposit | [`4a557cb9…`](https://stellar.expert/explorer/testnet/tx/4a557cb9a86c20119349cd9886a01e500b52fde983077e6da4f71cde2ffcc3cc) |
| Vault with the check, where the same attempt fails | [`CCFEGI4C…6PANK`](https://stellar.expert/explorer/testnet/contract/CCFEGI4C7H74GEEU7I4SV3PHSVJH77JR25N4IPU3SE4W7NJEF7N6PANK) |
| A shop paid without its order being marked paid | [`34f88efd…`](https://stellar.expert/explorer/testnet/tx/34f88efd5352f84388d6dbf33bf36bcd89e7369d4a298ef9e844230b80cf5981) |

For four contracts, strayauth predicted from the unsigned transaction what the network then did.
[The testnet record](docs/deployments/testnet.md) has the versions, hashes and commands.

## Quick start

You need [Rust](https://rustup.rs). No network, keys or WASM build.

```sh
git clone https://github.com/standing-order-labs/strayauth
cd strayauth
cargo run --example vaults
```

The first build compiles the Soroban host and takes a few minutes. Then:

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

In your own contract's tests:

```rust
Probe::new(
    |env| my_setup(env),
    |env, s| Call::new(env, &s.vault, "deposit", (&s.user, 100_i128).into_val(env)).unwrap(),
)
.run()
.unwrap()
.assert_no_stray_auth();
```

[Getting started](docs/getting-started.md) shows a complete test. For a contract that is already on a
network, the `strayauth replay` command does the same for one transaction, without signing or
submitting anything: [Checking a transaction](docs/guides/checking-transactions.md).

## How it works

```mermaid
flowchart LR
    A[Your setup<br/>and call] --> B[Record the entries<br/>people must sign]
    B --> C{Does the entry<br/>start at the call?}
    C -->|yes| D[tied]
    C -->|no: stray| E[Submit the inner call<br/>alone, fresh ledger]
    E -->|refused| F[refused]
    E -->|accepted| G[Compare with the call:<br/>invariants, balances, writes]
    G --> H[detached<br/>or broken]
```

Replays run in the same host code that validators use, with signature checks on.

## Design choices

- **It runs the call instead of reading the code.** A finding is something that happened. The price is
  that each probe covers one call.
- **You say what must stay true.** A batch that comes apart is harmless and a deposit that comes apart
  is not. The host cannot tell them apart, so the contract's author does.
- **Not checked counts as failed.** An entry that could not be replayed fails the assertion.
- **It never asks for a key and cannot submit.** The command line has no code to send a transaction.

The [decision records](docs/adr/README.md) say what was turned down and why.

## Related work

Read from source on 2026-12-23. They solve different problems, and you may want them as well.

| Project | What it does | Compared with strayauth |
| --- | --- | --- |
| [soroban-authscope](https://github.com/mxrtins04/soroban-authscope) | Checks authorization entries against a policy file, offline. | Tells you whether an entry is allowed by your rules. It does not execute anything, and says so. |
| [soroauth-explain](https://github.com/soroauth/soroauth-explain) | Explains in words what an entry permits. | Meant for the person about to sign. It does not execute anything. |
| [sorohunter](https://github.com/Galmanus/sorohunter) | Runs contract WASM against several classes of authorization fault. | The closest. It covers faults that strayauth does not, such as missing checks, `__check_auth` mistakes and too-narrow `require_auth_for_args`. It does not take a recorded entry out of a call and submit it alone. |
| [Breakwater](https://github.com/Belvast-Innovation/Breakwater) | Runs random sequences of calls against invariants that you declare. | Finds faults that need several calls, which strayauth does not look for. It calls your functions as a whole and does not submit part of an authorization alone. Read on 2026-12-24, from its README and its code for authorization. |
| `mock_all_auths` in soroban-sdk | Refuses a call that has a stray entry. | The first line of defence, and free. It says that the call has one, not whether it can be used or what is lost. A test can turn it off with `mock_all_auths_allowing_non_root_auth`. |

If we describe your project wrongly, please open an issue.

## Limitations

A clean result covers one call with one set of arguments. When a smart wallet signs, its approval is
assumed and its own rules are not tested. Functions that check nothing at all are a different fault, which this
tool does not look for. [The full list](docs/limitations.md) is short and worth reading before you
rely on a result.

## Roadmap

Next are real signatures for smart wallets, more orders of submission, and a release on crates.io. See
[the roadmap](docs/ROADMAP.md).

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md). Issues get a first answer within 5 business days.
Report security problems in private, as [SECURITY.md](SECURITY.md) explains.

To ask something, share what you are building, or
say what must stay together in your contract, use [Discussions](https://github.com/standing-order-labs/strayauth/discussions).

Part of [Standing Order Labs](https://github.com/standing-order-labs), which builds tools for payments
that do only what was agreed. Licensed under [Apache-2.0](LICENSE).
