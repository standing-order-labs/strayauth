# Architecture

## Parts

| Path | Contents |
| --- | --- |
| `crates/strayauth` | The library. All the reasoning is here. |
| `crates/strayauth-cli` | The `strayauth` program: reads transactions, reads the network, prints. |
| `contracts/` | Specimens: small contracts with and without the fault. |
| `demo/testnet` | A script that uses a stray entry on testnet for real. |

The program depends on the library and never the other way round.

## One run

```mermaid
flowchart TD
    A[setup and call closures] --> B[Record: grant everything,<br/>read the entries]
    B --> C[Confirm: sign only those entries,<br/>enforce, compare invariants]
    C --> D{For each entry:<br/>where does it start?}
    D -->|at the call| E[Tied]
    D -->|at an inner call| F[Replay: fresh ledger,<br/>submit the inner call alone]
    F -->|refused| G[Retry after earlier<br/>stray entries]
    G -->|refused again| H[Refused]
    F -->|accepted| I[Check invariants, compare writes,<br/>try the user's call again]
    G -->|accepted| I
    I --> J[Detached or Broken]
```

Each box that touches a ledger uses a new environment. Nothing carries over from one to the next
except XDR.

## Library modules

| Module | Job |
| --- | --- |
| `crates/strayauth/src/call.rs` | A call as XDR, so that it can move between environments. |
| `crates/strayauth/src/entry.rs` | An entry, and whether it is tied to the call. |
| `crates/strayauth/src/probe.rs` | The run shown above. |
| `crates/strayauth/src/enforce.rs` | Turns recorded entries into signed ones and makes the host check them. |
| `crates/strayauth/src/account.rs` | Real ed25519 signatures for classic accounts, with a test key. |
| `crates/strayauth/src/state.rs` | What the call wrote, and what the replay did not. |
| `crates/strayauth/src/report.rs` | Verdicts, assertions and the printed text. |

## Program modules

| Module | Job |
| --- | --- |
| `crates/strayauth-cli/src/tx.rs` | Decodes a transaction, with size and depth limits. |
| `crates/strayauth-cli/src/entries.rs` | The offline command. |
| `crates/strayauth-cli/src/rpc.rs` | Three read-only RPC methods behind a trait that tests replace. |
| `crates/strayauth-cli/src/replay.rs` | Feeds ledger entries to the library on demand and remembers failures. |
| `crates/strayauth-cli/src/json.rs` | The machine-readable report. |

## Signatures in a replay

The host enforces authorization in every step except the recording. How an entry gets a signature
depends on who authorizes it:

- a `C...` address with nothing deployed at it gets the SDK's accept-everything account;
- a `G...` account gets a test key as its only signer, and a real signature;
- a contract that the scenario deployed gets nothing, unless the author asked to assume its approval.

An entry keeps its nonce from one step to the next. That is why the report can say whether the
user's own call still works after a replay.
