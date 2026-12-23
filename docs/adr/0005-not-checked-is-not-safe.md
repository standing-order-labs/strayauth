# 5. Not checked is not safe

Status: accepted, 2026-12-23

## Context

Some entries cannot be replayed: contract creations, and authorizers that are contracts deployed by
the scenario. Over RPC a ledger lookup can also fail halfway.

## Decision

- Entries that were not replayed get the verdict `Skipped`, and both assertions fail on it.
- A call that works only with mocked authorization is an error, not a report.
- The command line exits with 2 when the check could not be done, which differs from 0 and 1. If any
  ledger lookup failed, the whole run is an error, whatever the host concluded.

## Consequences

Some users will meet an error where a warning would have let them pass. That is intended. A gap in
this tool must not look like a clean result.

## Rejected

- **Warning and passing.** Nobody reads warnings in a passing CI job.
