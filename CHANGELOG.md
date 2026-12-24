# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

Nothing yet.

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
