# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

### Fixed

- **A result could be wrong.** When a setup or call closure did something else in a later run, a replay started
  from another ledger. A stray entry could then be refused for that reason and be reported as `ok`. Such a probe
  now ends in an error that names the difference ([#46](https://github.com/standing-order-labs/strayauth/issues/46)). Probes whose closures do the
  same every time, and the command line, were not affected.

### Changed

- `ProbeError` has a new case, `NotRepeatable`. Code that matches every case has to add it.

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
