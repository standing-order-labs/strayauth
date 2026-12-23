# 3. An entry is tied by contract and function

Status: accepted, 2026-12-23

## Context

An entry records what `require_auth` or `require_auth_for_args` was called with. With the second
form the recorded arguments can differ from the arguments of the call.

## Decision

An entry is tied when its root names the same contract and function as the call. Arguments are not
compared.

## Consequences

- `require_auth_for_args` does not raise false alarms.
- An entry that leaves out an important argument counts as tied. Someone holding it could submit the
  same function with another value for that argument. That is a different fault from the one this
  tool looks for, and [the limitations](../limitations.md) say so.

## Rejected

- **Comparing arguments as well.** Every use of `require_auth_for_args` would be flagged, including
  the correct ones, and authors would learn to ignore the result.
