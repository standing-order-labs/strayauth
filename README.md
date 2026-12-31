<p align="center">
  <img src="docs/assets/banner.svg" width="100%" alt="strayauth: tests whether part of a signed Soroban call can be used alone. A signed deposit call has three inner calls, and one, transfer, has broken away.">
</p>

<p align="center">
  <a href="https://github.com/standing-order-labs/strayauth/actions/workflows/ci.yml"><img src="https://img.shields.io/github/actions/workflow/status/standing-order-labs/strayauth/ci.yml?branch=main&amp;style=for-the-badge&amp;label=CI" height="20" alt="CI"></a>
  <a href="https://github.com/standing-order-labs/strayauth/releases/latest"><img src="https://img.shields.io/github/v/release/standing-order-labs/strayauth?style=for-the-badge&amp;color=0969da" height="20" alt="Latest release"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache--2.0-57606a?style=for-the-badge" height="20" alt="License: Apache-2.0"></a>
  <a href="#status"><img src="https://img.shields.io/badge/status-early%2C%20unaudited-d4541b?style=for-the-badge" height="20" alt="Status: early, unaudited"></a>
  <a href="docs/getting-started.md"><img src="https://img.shields.io/badge/getting%20started-guide-0b6e69?style=for-the-badge" height="20" alt="Getting started"></a>
  <a href="https://github.com/standing-order-labs/strayauth/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22"><img src="https://img.shields.io/github/issues/standing-order-labs/strayauth/good%20first%20issue?style=for-the-badge&amp;label=good%20first%20issues&amp;color=7057ff" height="20" alt="Open good first issues"></a>
</p>

# strayauth

Test whether part of a signed Soroban call can be submitted on its own. For people who write Stellar
contracts that move something on behalf of a user.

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
             transfers 100 to CAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAITA4
             user tokens: 1000 before, 900 as intended, 900 after the replay
             user shares: 0 before, 100 as intended, 0 after the replay
             never written: CAAA…ITA4 Shares(CAAA…D2KM)
               none before, 100 as intended, none after the replay
             the call the user signed for no longer works
```

A clone gives you `main`, which can include work that is not released yet. For the latest release instead:

```sh
git checkout v0.1.1
cargo run --example vaults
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

## On testnet

| | |
| --- | --- |
| Vault without the check | [`CCEIEN46…RGUIN`](https://stellar.expert/explorer/testnet/contract/CCEIEN462F3QCUX3WHK2ZANVF5EGPKBGLDWNGATH4PR65QTUKRJRGUIN) |
| A transfer submitted without its deposit | [`4a557cb9…`](https://stellar.expert/explorer/testnet/tx/4a557cb9a86c20119349cd9886a01e500b52fde983077e6da4f71cde2ffcc3cc) |
| Vault with the check, where the same attempt fails | [`CCFEGI4C…6PANK`](https://stellar.expert/explorer/testnet/contract/CCFEGI4C7H74GEEU7I4SV3PHSVJH77JR25N4IPU3SE4W7NJEF7N6PANK) |
| A shop paid without its order being marked paid | [`34f88efd…`](https://stellar.expert/explorer/testnet/tx/34f88efd5352f84388d6dbf33bf36bcd89e7369d4a298ef9e844230b80cf5981) |

For four contracts, strayauth predicted from the unsigned transaction what the network then did.
[The testnet record](docs/deployments/testnet.md) has the versions, hashes and commands.

## Status

Early. Nobody outside the project has reviewed the code, and we know of no users. Please use the
[latest release](https://github.com/standing-order-labs/strayauth/releases/latest). The library and the command line work and are tested on Linux and Windows. The fault
itself was reproduced on testnet.

How often real contracts have it is not known. In a sample of 230 testnet ledgers on 2026-12-23, 6 of
the 340 calls that carried address-signed entries had a stray one. The
[FAQ](docs/faq.md) has the full numbers and what they do not show. When users always submit their own
transactions, nothing is exposed.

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

## What a clean result means

It covers one call with one set of arguments. When a smart wallet signs, its approval is assumed and its own
rules are not tested. Functions that check nothing at all are a different fault, which this tool does not look
for. [The limitations](docs/limitations.md) are short and worth reading before you rely on a result.

What you can rely on is written down as [numbered guarantees](docs/guarantees.md), each with the test that
proves it.

## Similar projects

- **[sorohunter](https://github.com/Galmanus/sorohunter)** is the closest. It runs contract WASM against several
  classes of authorization fault, including missing checks and `__check_auth` mistakes, which strayauth does not
  cover. It does not take a recorded entry out of a call and submit it alone.
- **[Breakwater](https://github.com/Belvast-Innovation/Breakwater)** runs random sequences of calls against
  invariants that you declare. It finds faults that need several calls, and does not submit part of an
  authorization alone.

[The full comparison](docs/comparison.md) has two more, and what `mock_all_auths` in soroban-sdk already does
for you.

## Roadmap

A ticked box is in a release, unless it says that it is not. [The full roadmap](docs/ROADMAP.md) also lists what
is not planned.

**1. Find and replay** (done, 0.1.0)

- [x] Record what a call asks people to sign, and submit each stray part alone
- [x] Invariants and watched numbers, so that the author says what must stay true
- [x] Check a transaction against live state from the command line

**2. More signers** (next)

- [ ] Real signatures for smart wallets, so that their own rules count ([#29](https://github.com/standing-order-labs/strayauth/issues/29))
- [ ] Entries that authorize creating a contract ([#25](https://github.com/standing-order-labs/strayauth/issues/25))
- [ ] Which signers of a multisig account a stray entry needs ([#30](https://github.com/standing-order-labs/strayauth/issues/30))

**3. More ways to come apart**

- [ ] Other orders and combinations of stray entries ([#31](https://github.com/standing-order-labs/strayauth/issues/31))
- [ ] Replay from a snapshot file, without a network ([#21](https://github.com/standing-order-labs/strayauth/issues/21))
- [ ] One report for several calls ([#26](https://github.com/standing-order-labs/strayauth/issues/26))

**4. Everyday use**

- [x] Start again when the ledger changes during a replay ([#22](https://github.com/standing-order-labs/strayauth/issues/22)), **not released yet**
- [ ] Show the arguments of a stray call ([#45](https://github.com/standing-order-labs/strayauth/issues/45))
- [x] A GitHub Actions step ([#50](https://github.com/standing-order-labs/strayauth/issues/50)), **not released yet**
- [ ] A release on crates.io (idea)

## Find what you need

| You want to | Read |
| --- | --- |
| **Test a contract you write** | [Getting started](docs/getting-started.md), then [Writing probes](docs/guides/writing-probes.md) |
| **Check a transaction before it is signed or relayed** | [Checking a transaction](docs/guides/checking-transactions.md) |
| **Run it on every change** | [Continuous integration](docs/guides/continuous-integration.md) |
| **Understand a finding** | [Concepts](docs/concepts.md), [Questions](docs/faq.md), [Troubleshooting](docs/troubleshooting.md) |
| **Decide how far to trust it** | [Guarantees](docs/guarantees.md), [Limitations](docs/limitations.md), [Threat model](docs/threat-model.md), [Testnet record](docs/deployments/testnet.md) |
| **Look up a type, an option or a field** | [Library](docs/reference/library.md), [Command line](docs/reference/cli.md), [JSON](docs/reference/json.md) |
| **Change strayauth itself** | [Development](docs/development.md), [Architecture](docs/architecture.md), [Decision records](docs/adr/README.md) |

## Contributing

Start with [CONTRIBUTING.md](CONTRIBUTING.md), which also shows where each kind of change goes. Report security problems in private, as [SECURITY.md](SECURITY.md) explains.

Bugs and questions go to [Q&A](https://github.com/standing-order-labs/strayauth/discussions/categories/q-a), and ideas to
[Ideas](https://github.com/standing-order-labs/strayauth/discussions/categories/ideas). The maintainer turns
accepted ones into issues and credits you. A first answer comes within 24 to 48 hours. To share what you
are building, or to say what must stay together in your contract, use [Discussions](https://github.com/standing-order-labs/strayauth/discussions).

**Contributors.** Thank you to
[@akinosho-oluwatimilehin](https://github.com/akinosho-oluwatimilehin),
[@beckyb-11](https://github.com/beckyb-11),
[@BestBisong](https://github.com/BestBisong),
[@BuddiBisong](https://github.com/BuddiBisong),
[@Codesmith313](https://github.com/Codesmith313),
[@codetiti01](https://github.com/codetiti01),
[@devchinon](https://github.com/devchinon),
[@efebeh-11](https://github.com/efebeh-11),
[@hessax24](https://github.com/hessax24),
[@JosephOladele](https://github.com/JosephOladele),
[@Josh-leaz](https://github.com/Josh-leaz),
[@Just-busayo](https://github.com/Just-busayo),
[@Mike008-Div](https://github.com/Mike008-Div),
[@newchannelid432-code](https://github.com/newchannelid432-code),
[@techrich90](https://github.com/techrich90),
[@temmy-lang23](https://github.com/temmy-lang23),
[@Vic-Soso](https://github.com/Vic-Soso) and
[@WebDeveloper-Jose](https://github.com/WebDeveloper-Jose), whose work is merged.

Part of [Standing Order Labs](https://github.com/standing-order-labs), which builds tools for payments
that do only what was agreed. Licensed under [Apache-2.0](LICENSE).
