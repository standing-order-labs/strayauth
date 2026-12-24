# Roadmap

Four milestones. An open item links to its issue. One that says "idea" has none, which means that nobody
has promised it. The [milestones](https://github.com/standing-order-labs/strayauth/milestones) list smaller issues too.

## 1. Find and replay (done, 0.1.0)

- Record the entries of a call and replay each stray one.
- Invariants, watched numbers, and the ledger entries a replay leaves out.
- Classic accounts with real signature checks.
- Replays after a delay, and after earlier stray entries.
- A command line that checks a transaction against live state.
- Ten specimens and a testnet demo.

## 2. More signers (next)

- Real signatures for contract accounts, supplied by the test, so that the wallet's own rules count ([#29](https://github.com/standing-order-labs/strayauth/issues/29)).
- Entries that authorize creating a contract ([#25](https://github.com/standing-order-labs/strayauth/issues/25)).
- Multisig accounts, to show which signers a stray entry needs ([#30](https://github.com/standing-order-labs/strayauth/issues/30)).

## 3. More ways to come apart

- Other orders and subsets of stray entries, with a limit on the number tried ([#31](https://github.com/standing-order-labs/strayauth/issues/31)).
- Replay from a snapshot file on the command line, without a network ([#21](https://github.com/standing-order-labs/strayauth/issues/21)).
- One report for several calls, for a contract's whole interface ([#26](https://github.com/standing-order-labs/strayauth/issues/26)).
- Other arguments for the outer call, which a stray entry does not fix ([#52](https://github.com/standing-order-labs/strayauth/issues/52)).
- A search through the arguments of a call ([#53](https://github.com/standing-order-labs/strayauth/issues/53)).
- A change to the ledger before a replay, such as a new price ([#48](https://github.com/standing-order-labs/strayauth/issues/48)).

## 4. Everyday use

- Reports that show the arguments of a stray call ([#45](https://github.com/standing-order-labs/strayauth/issues/45)) and mark accepted findings ([#44](https://github.com/standing-order-labs/strayauth/issues/44)).
- A release on crates.io (idea).
- A ready-made GitHub Actions step for contract repositories ([#50](https://github.com/standing-order-labs/strayauth/issues/50)).
- A comparison of replays with testnet for contracts that other people wrote ([#54](https://github.com/standing-order-labs/strayauth/issues/54)).

## Not planned

- **Submitting anything.** The tool stays unable to use what it finds.
- **Scanning other people's contracts in bulk.** It would produce a list of targets before it produced
  a repair.
- **Judging harm without the author.** See [decision 4](adr/0004-authors-supply-the-invariants.md).
- **Faults other than detached entries.** Other tools cover them, and the
  [README](../README.md#related-work) names them.

## If the maintainer is not available

[GOVERNANCE.md](../GOVERNANCE.md#if-the-maintainer-is-unavailable) says what happens. The project is
built so that it can be carried on: no hosted service, no private infrastructure, and every step of a
release is written down.
