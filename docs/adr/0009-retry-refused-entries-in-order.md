# 9. Try refused entries again, in order

Status: accepted, 2026-12-23

## Context

An entry can be useless alone and useful after another. A batch that first approves and then spends is
an example: the second call is refused until the first one has run. The first version tried each entry
alone, and called such an entry refused.

## Decision

Try each stray entry alone. When it is refused, try it once more after every stray entry before it that
works, in the order in which the call would have used them. Report which ones had to come first.

## Consequences

- Each stray entry costs at most one more run, so the number of runs grows with the number of entries
  and not with their combinations.
- A case that needs another order, or needs an earlier entry to be left out, is still reported as
  refused. The [limitations](../limitations.md) say so.

## Rejected

- **Every order of every subset.** Ten entries have almost ten million of them.
- **Only the second attempt.** It would say that an entry needs the others when it does not.
