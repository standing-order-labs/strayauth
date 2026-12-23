# 7. Read the ledger on demand

Status: accepted, 2026-12-23

## Context

`strayauth replay` needs the contracts, balances and settings that a call touches. Which entries those
are is known only once the call runs.

## Decision

Run the call locally, and fetch each entry from the RPC server the first time the host asks for it.
Keep it for all later replays of the same run. If any lookup fails, throw away the whole result.

## Consequences

- The user prepares nothing. A transaction and an RPC address are enough.
- Each entry costs a request, and the ledger can move on between two of them. The
  [limitations](../limitations.md) say so.
- A lookup that fails looks to the host like an entry that does not exist, which could turn a finding
  into a refusal. That is why one failure discards everything. A test makes every lookup fail in turn.

## Rejected

- **The footprint from `simulateTransaction`.** It lists what the whole call touches. A replay can take
  another path and touch something else.
- **A snapshot of the ledger first.** `stellar snapshot create` downloads a lot and needs to be told
  which addresses matter. The library accepts such a snapshot, for people who have one.
- **Replaying through the server's own simulation.** It would send a usable stray call to somebody
  else's server, and every check would depend on what that server allows.
