# Command line reference

`strayauth [--format text|json|markdown] <COMMAND>`

| Global option | Meaning |
| --- | --- |
| `--format text` | A report for people. The default. |
| `--format json` | A report for programs. See [the format](json.md). |
| `--format markdown` | A table for a pull request or a CI job summary. |

## `strayauth entries`

Classifies the authorization entries attached to a transaction. Works offline.

| Option | Meaning |
| --- | --- |
| `--tx <TX>` | The transaction as base64 XDR. Read from standard input when left out. |

Entries with source-account credentials are reported as covered by the transaction signature. All
other kinds, including the address-bound ones from CAP-71, can be taken out of the transaction.

## `strayauth replay`

Runs the call locally on a copy of a network's state and replays its stray parts.

| Option | Meaning |
| --- | --- |
| `--rpc-url <URL>` | A Stellar RPC server. Also read from `STELLAR_RPC_URL`. Required. |
| `--tx <TX>` | The transaction as base64 XDR. Read from standard input when left out. |
| `--later <LEDGERS>` | Submit detached parts this many ledgers from now. Default 0. |
| `--allow <FUNCTION>` | Accept detached parts that start at this function. Can be repeated. |
| `--assume-signed <CONTRACT>` | Take the approval of this smart wallet for granted. Can be repeated. |

The URL never appears in an error message, because it may contain an API key.

RPC methods used: `getLatestLedger`, `getNetwork` and `getLedgerEntries`. None of them changes
anything.

## Transactions it accepts

One operation, which calls one contract function. A fee-bump envelope around such a transaction works
too. Contract uploads, contract creations and classic operations are refused with exit code 2.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Checked, and nothing was found. |
| 1 | Something can be submitted without the call. |
| 2 | The check could not be done: bad input, network trouble, a failing call, or a skipped entry. |
