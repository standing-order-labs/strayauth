# Command line reference

`strayauth [--format text|json|markdown|github] <COMMAND>`

| Global option | Meaning |
| --- | --- |
| `--format text` | A report for people. The default. |
| `--format json` | A report for programs. See [the format](json.md). |
| `--format markdown` | A table for a pull request or a CI job summary. |
| `--format github` | One GitHub annotation for each finding that affects the exit code, and nothing for the others. See [Continuous integration](../guides/continuous-integration.md#annotations-on-a-pull-request). |

## `strayauth entries`

Classifies the authorization entries attached to a transaction. Works offline.

| Option | Meaning |
| --- | --- |
| `--tx-file <PATH>` | A UTF-8 file that holds the transaction. Cannot be combined with `--tx`. |
| `--tx <TX>` | The transaction as base64 XDR. Read from standard input when left out. |
| `--require-entries` | Exit with code 2 when no authorization entries are attached. Use in CI or scripts to catch unsimulated transactions. |

Entries with source-account credentials are reported as covered by the transaction signature. All
other kinds, including the address-bound ones from CAP-71, can be taken out of the transaction.

## `strayauth replay`

Runs the call locally on a copy of a network's state and replays its stray parts.

| Option | Meaning |
| --- | --- |
| `--rpc-url <URL>` | A Stellar RPC server. Read from `STELLAR_RPC_URL` when neither this nor `--ledger-file` is given. |
| `--ledger-file <PATH>` | A ledger saved by `stellar snapshot create`. Nothing is read over the network. Cannot be combined with `--rpc-url`; `STELLAR_RPC_URL` is then ignored. |
| `--tx-file <PATH>` | A UTF-8 file that holds the transaction. Cannot be combined with `--tx`. |
| `--tx <TX>` | The transaction as base64 XDR. Read from standard input when left out. |
| `--later <LEDGERS>` | Submit detached parts this many ledgers from now. Default 0. A delay that ends too close to the highest ledger number is an error. |
| `--allow <FUNCTION>` | Accept detached parts that start at this function. Can be repeated. |
| `--assume-signed <CONTRACT>` | Take the approval of this smart wallet for granted. Can be repeated. |
| `--full-addresses` | Print addresses in full in the text report and in errors, to copy them into an explorer or into `--assume-signed`. The other formats stay the same. |

The URL never appears in an error message, because it may contain an API key.

If no detached part starts at a name in `--allow`, a warning on standard error says so. The name may have a
typing mistake, or its part is refused or tied by now. A part that was skipped was not checked, so it does not
count as a match, and the name may still be needed. A part that broke an invariant counts as a match. The
report and the exit code are the same with and without the warning.

RPC methods used: `getLatestLedger`, `getNetwork` and `getLedgerEntries`. None of them changes
anything. With `--ledger-file` none is used. A file that cannot be read, or is not a ledger, ends with exit
code 2.

## Transactions it accepts

One operation, which calls one contract function. A fee-bump envelope around such a transaction works
too. Contract uploads, contract creations and classic operations are refused with exit code 2.

## Exit codes

| Code | Meaning |
| --- | --- |
| 0 | Checked, and nothing was found. |
| 1 | Something can be submitted without the call. |
| 2 | The check could not be done: bad input, network trouble, a failing call, a ledger that kept changing, or a skipped entry. |
