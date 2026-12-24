# Changelog

The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions follow
[docs/releasing.md](docs/releasing.md).

## Unreleased

Nothing yet.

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
