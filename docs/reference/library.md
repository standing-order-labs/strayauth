# Library reference

The full documentation, with every type, comes from the source: `cargo doc --open -p strayauth`. This
page is a map.

## `Call`

One contract call, stored as XDR.

| Function | Purpose |
| --- | --- |
| `Call::new(env, contract, function, args)` | Describe a call. Fails with `CallError` if the name is too long or an argument has no XDR form. |
| `Call::from(InvokeContractArgs)` | Take a call out of a transaction. |
| `function()`, `as_xdr()` | Read it back. |
| `same_function(other)` | Same contract and same function, whatever the arguments. |

## `Probe`

A repeatable scenario. All methods return the probe, so they chain.

| Method | Purpose |
| --- | --- |
| `Probe::new(setup, call)` | The ledger before the call, and the call. |
| `invariant(name, holds)` | Something that must stay true. |
| `watch(name, read)` | A number to show in the report. |
| `later(ledgers)` | Replay after this many ledgers. |
| `submitted_by(who)` | Name the person who submits the transaction. Their entries are `Covered`. |
| `assume_signed_by(who)` | Take the approval of a deployed contract, such as a smart wallet, for granted. |
| `on_ledger(snapshot)` | Start from saved ledger state. |
| `on_source(source, info)` | Start from entries that are looked up on demand. |
| `run()` | Record, confirm, replay. Returns a `Report`. |
| `record()` | Only record and confirm. Returns the call and its entries. |

## `Report` and `Finding`

`Report` holds the call and one `Finding` for each entry. It prints as text with `{}`.

| Method | Returns |
| --- | --- |
| `detached()` | Findings that went through alone, broken or not. |
| `broken()` | Findings that broke an invariant. |
| `skipped()` | Findings that could not be replayed. |
| `unexpected(functions)` | Detached findings, minus unbroken ones that start at these functions. |
| `assert_no_stray_auth()` and the other two | Panic with the report. See [Writing probes](../guides/writing-probes.md#pick-an-assertion). |

| Field of `Finding` | Meaning |
| --- | --- |
| `entry` | The authorizer and the tree of calls they sign. |
| `verdict` | See [Concepts](../concepts.md#verdicts). |
| `after` | Earlier stray entries that had to go first. |
| `watched` | Watched numbers: before, as intended, after the replay. |
| `differences` | Ledger entries that end up differently. |
| `call_still_works` | Whether the user's own call works after the replay. |

## Stability

Before 1.0, a minor version can change this interface. The [changelog](../../CHANGELOG.md) lists each
change. The crate pins soroban-sdk to one exact version, because it relies on test functions that the
SDK does not promise to keep.
