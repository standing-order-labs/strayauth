# JSON format

Printed by `--format json`. `version` is raised when a field is removed or changes meaning. New fields
can appear without a new version, so ignore fields you do not know.

## `replay`

```json
{
  "version": 1,
  "call": { "contract": "CB4I…", "function": "deposit" },
  "source": "GBTC…",
  "findings": [
    {
      "authorizer": "GDDL…",
      "root": { "contract": "CDLZ…", "function": "transfer" },
      "verdict": "detached",
      "reason": null,
      "after": [],
      "differences": [{ "kind": "missing", "entry": "CB4I…JYMK Shares(GDDL…7R6I)" }],
      "callStillWorks": false
    }
  ]
}
```

Addresses are printed in full. They are shortened here to fit.

| Field | Meaning |
| --- | --- |
| `root` | Where the entry starts. `null` for a contract creation. |
| `verdict` | `tied`, `covered`, `refused`, `detached`, `broken` or `skipped`. See [Concepts](../concepts.md#verdicts). |
| `reason` | Why it was refused or skipped, or the broken invariants. Otherwise `null`. |
| `after` | Positions in `findings` of stray entries that had to be submitted first. |
| `differences` | Ledger entries that end up differently from the whole call: `missing`, `extra` or `changed`. |
| `callStillWorks` | Whether the call itself still works after the replay. `null` when nothing was replayed. |

`entry` inside `differences` is meant for people. Its wording can change.

## `entries`

```json
{
  "version": 1,
  "call": { "contract": "CB4I…", "function": "deposit" },
  "source": "GBTC…",
  "entries": [
    {
      "authorizer": "GDDL…",
      "root": { "contract": "CDLZ…", "function": "transfer" },
      "expires": 6407600,
      "coveredBySource": false,
      "tie": "stray",
      "exposed": true
    }
  ]
}
```

| Field | Meaning |
| --- | --- |
| `root` | Where the entry starts. `null` for a contract creation. |
| `expires` | The last ledger in which the entry can be used. `null` when `coveredBySource` is true. |
| `coveredBySource` | The transaction's own signature carries this entry. |
| `tie` | `tied`, `stray` or `creation`. |
| `exposed` | Someone who sees the transaction could take this entry out of it. |
