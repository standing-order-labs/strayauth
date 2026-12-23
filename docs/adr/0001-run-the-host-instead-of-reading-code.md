# 1. Run the host instead of reading code

Status: accepted, 2026-12-23

## Context

A stray authorization can be guessed at from source code: look for a function that moves a user's
tokens without calling `require_auth`. Three existing projects work from code or from the entry
alone. None of them can say whether the inner call would really be accepted.

## Decision

Execute the call in the Soroban test host, take the entries the host recorded, and submit each
stray one alone in a new environment with signature checks on.

## Consequences

- A finding is something that happened, not a pattern that matched. An inner contract that checks
  its caller is reported as refusing, with no special rule for it.
- Only the call the author describes is examined. A contract with ten functions needs ten probes.
- The result depends on the SDK's test host behaving like the network. The
  [testnet record](../deployments/testnet.md) compares the two for one pair of contracts.

## Rejected

- **Static analysis of Rust or WASM.** It covers every function at once, but needs a model of what
  each inner contract accepts. That model is the inner contract's code, which the host already runs.
- **Submitting to testnet.** Real, but slow, dependent on funded accounts, and useless in unit tests.
  It remains the demo.
