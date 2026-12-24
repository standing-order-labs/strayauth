# 2. Scenarios are closures

Status: accepted, 2026-12-23

## Context

Every replay needs the ledger as it was before the call. The SDK can save an environment with
`to_snapshot` and restore it. Contracts that a test registers from Rust code have no WASM in the
ledger, so the host cannot call them after a restore. Most contract tests register them that way.

## Decision

A `Probe` takes two closures, one that sets up the ledger and one that describes the call. Both run
again in a new environment for the recording, the confirmation and each replay.

## Consequences

- Works for contracts registered from Rust and from WASM.
- The closures must do the same thing every time. The SDK generates the same addresses in each new
  environment, so ordinary test setup already does. Since 0.1.1 the library compares the start of every
  run with the first one, and ends in an error when they differ.
- Setup cost is paid for every replay. The model test runs 48 random chains in under a second, so
  this has not mattered yet.

## Rejected

- **Snapshots only.** Would force every user to build WASM before running a unit test.
- **Undoing the call.** The host rolls back failed calls, but offers no way to undo a successful one.
