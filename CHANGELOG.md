# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

### Added

- `strayauth entries --require-entries` exits with code 2 and explains on standard error when the transaction carries no authorization entries, catching unsimulated transactions ([#16](https://github.com/standing-order-labs/strayauth/issues/16)).
- `Probe::signed_by` lets a test supply a signing function for a deployed contract account (such as a smart
  wallet), so its own `__check_auth` runs during confirmation and every replay while keeping the same nonces
  ([#29](https://github.com/standing-order-labs/strayauth/issues/29)).
- `strayauth replay` marks findings accepted by `--allow` in the text (`accepted`), JSON (`accepted: true`,
  keeping `verdict: "detached"`) and Markdown (`✅`, `goes through, accepted`) reports without hiding them. A
  finding that broke an invariant is never marked as accepted
  ([#44](https://github.com/standing-order-labs/strayauth/issues/44)).
- `strayauth replay --full-addresses` prints every address in the text report in full. In the library, `{:#}` does
  the same for `Report`, `Finding` and `Difference`
  ([#11](https://github.com/standing-order-labs/strayauth/issues/11)).
- A test compares the fields in the [JSON reference](docs/reference/json.md) with those in real reports, and fails
  when one is missing on either side
  ([#42](https://github.com/standing-order-labs/strayauth/issues/42)).
- `--format github` prints one GitHub annotation for each finding that affects the exit code, so that it shows on
  the pull request
  ([#27](https://github.com/standing-order-labs/strayauth/issues/27)).
- An Action for GitHub, which installs a release, checks its checksum, runs `strayauth` and writes the result to the
  job summary
  ([#50](https://github.com/standing-order-labs/strayauth/issues/50)).
- `Finding::watched_number` returns the watched number with a given name, so that tests do not depend on the
  order of the numbers ([#15](https://github.com/standing-order-labs/strayauth/issues/15)).
- Tests cover `AddressV2` and `AddressWithDelegates` authorization entries in `strayauth entries`, including
  stray and tied entries with their signer and expiration ledger ([#37](https://github.com/standing-order-labs/strayauth/issues/37)).
- `strayauth replay` prints a warning on standard error for each name in `--allow` that matched no detached
  part, such as one with a typing mistake. The report and the exit code do not change
  ([#35](https://github.com/standing-order-labs/strayauth/issues/35)).
- Reports show the arguments of the call where a stray entry starts. A transfer shows its amount and its whole
  recipient, other values are cut, and JSON has them in base64 XDR as `args`
  ([#45](https://github.com/standing-order-labs/strayauth/issues/45)).
- Reports show what a ledger entry holds before the call, after the whole call and after the replay, when these
  values are whole numbers. JSON has them as `before`, `intended` and `detached`, and the library as
  `Difference::numbers` ([#24](https://github.com/standing-order-labs/strayauth/issues/24)).
- `strayauth replay --ledger-file` replays from a ledger saved by `stellar snapshot create`, without a
  network ([#21](https://github.com/standing-order-labs/strayauth/issues/21)).
- `strayauth entries` and `strayauth replay` read the transaction from a file with `--tx-file`, which works the
  same in every shell ([#10](https://github.com/standing-order-labs/strayauth/issues/10)).
- `demo/testnet/others.mjs` and `scripts/build-others.sh` compare replays with testnet for contracts from
  OpenZeppelin, Soroswap and soroban-examples, with a [record](docs/deployments/others.md) of the results. Two
  verdicts disagree with testnet, for entries made by `require_auth_for_args`, as
  [Limitations](docs/limitations.md) now says ([#54](https://github.com/standing-order-labs/strayauth/issues/54)).

### Changed

- `ProbeError::InvariantNeverHeld` is now a struct variant `{ name: String, after_call: bool }` and its
  message says whether the invariant failed before or after the ordinary call
  ([#39](https://github.com/standing-order-labs/strayauth/issues/39)).
- `strayauth replay` fetches the contracts and accounts that a transaction names, and the code of these contracts, in
  two requests before the call runs. Before, each entry had a request of its own
  ([#23](https://github.com/standing-order-labs/strayauth/issues/23)).
- `strayauth replay` reads every ledger entry that it used once more at the end. If one has changed, it starts
  again, three runs in total, and then ends with exit code 2. Before, a result could mix two states of the
  ledger ([#22](https://github.com/standing-order-labs/strayauth/issues/22)).
- When the code of an invariant or a watched number panics after a replay, that entry is shown as not checked,
  with the name, and the other entries still get their results. When it panics before any replay, the probe
  ends in the new error `ProbeError::Panicked` with the name. Before, the panic ended the whole probe
  ([#47](https://github.com/standing-order-labs/strayauth/issues/47)).
- `Skip` has a new case, `Panicked`, and is not `Copy` any more, because it holds the name. Code that matches
  every case of `Skip` or `ProbeError` has to add the new ones.
- `strayauth` RPC errors now explain when a server does not return JSON or JSON-RPC (for example, a Horizon URL instead of a Stellar RPC server) without printing the URL ([#41](https://github.com/standing-order-labs/strayauth/issues/41)).
- An entry that is refused alone is tried after every combination and order of the stray entries before it,
  shortest first, up to `Probe::max_orders` replays. Before, only the order in which they were recorded was
  tried. `Skip` has a new case, `TooManyOrders`, for an entry that reaches the limit. Code that matches every
  case has to add it ([#31](https://github.com/standing-order-labs/strayauth/issues/31)).
- `ProbeError` has a new case, `DelayTooLong`. Code that matches every case has to add it.

### Fixed

- A temporary entry whose lifetime has ended counts as missing. Before, its old value was compared, although no
  contract can read it any more.
- A delay that is too long for the host ends in an error that names it, for `Probe::later` and for
  `strayauth replay --later`. Before, the SDK panicked in the middle of the replay
  ([#40](https://github.com/standing-order-labs/strayauth/issues/40)).

### Internal

- Tests run the built `strayauth replay` against a server on the same machine and check that it exits with 0, 1
  and 2 ([#51](https://github.com/standing-order-labs/strayauth/issues/51)).

## 0.1.1 - 2026-12-24

This version repairs a mistake that could make an unsafe contract look safe.

**Which results of 0.1.0 could be wrong:** those of a `Probe` whose closures did not do the same thing in
every run, for example because they used a counter, a clock or a random number. A stray entry could be
reported as `ok`. Run your probes again: one of this kind now ends in an error. Probes that always build the
same ledger and call, and the commands `strayauth entries` and `strayauth replay`, were not affected.

### Fixed

- A probe whose setup or call differs in a later run ends in an error that names the difference, and gives no
  report. Before, a replay could start from another ledger, and a stray entry was then refused only for that
  reason ([#46](https://github.com/standing-order-labs/strayauth/issues/46)).

### Changed

- `ProbeError` has a new case, `NotRepeatable`. Code that matches every case has to add it. A patch version
  may now do this when a wrong clean result cannot be repaired without it.

## 0.1.0 - 2026-12-24

First version.

### Added

- `strayauth` library: `Probe` records the entries a call needs, replays each stray one alone, and
  returns a `Report`.
- Invariants, watched numbers, and the list of ledger entries that a replay leaves out.
- Replays after a delay, and after earlier stray entries.
- `Probe::submitted_by`, for calls that a user always submits themselves.
- `Probe::assume_signed_by`, for smart wallets.
- Scenarios that start from a ledger snapshot or an on-demand source.
- Real signature checks for classic accounts.
- Assertions for contract tests, with a list of functions that may be stray.
- `strayauth entries` and `strayauth replay`, with text, JSON and Markdown output. Busy servers are asked again.
- Ten specimen contracts and a testnet demo.
