# 4. Authors supply the invariants

Status: accepted, 2026-12-23

## Context

A detached call can be harmless. A batch of reward claims comes apart into claims, and each does
exactly what its owner agreed to. A deposit that comes apart into a bare transfer loses the money.
The host sees no difference between the two.

## Decision

The author states what must stay true with `Probe::invariant`. A replay that breaks one is `Broken`.
A replay that breaks none is `Detached`. An invariant that is false before or after the ordinary
call is an error, since it could not tell the cases apart.

Without invariants, the report lists ledger entries that the whole call writes and the replay does
not. This is a hint for a person to read, not a verdict.

## Consequences

- The severity comes from someone who knows the contract.
- A probe with no invariants never says `Broken`. The strict assertion therefore fails on
  `Detached` too.

## Rejected

- **Scoring harm automatically**, for example "tokens left the user and nothing came back". The user
  in a donation also gets nothing back, and shares, orders and votes all look different.
- **Reporting every detached call as a bug.** The [batcher](../../contracts/batcher/src/lib.rs)
  specimen exists to keep that from happening.
