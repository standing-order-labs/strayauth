# 8. The program cannot submit

Status: accepted, 2026-12-23

## Context

A detached entry in a signed transaction can be used by whoever holds it. A program that finds such
entries is one step away from using them.

## Decision

The command line has no function that sends a transaction, takes no secret key, and asks an RPC server
only for ledger entries and settings. It does not write out the stray call in a form that can be
submitted.

## Consequences

- `strayauth replay` can be given a transaction that is not signed yet, which is the right moment to
  check one.
- Someone who wants proof on a network has to build it. The testnet demo does, with its own contracts
  and accounts.
- The program is no protection against misuse. Whoever understands the finding can write the missing
  part. It only avoids handing it over.

## Rejected

- **A `--submit` option for testnet.** The network is a parameter, so the option would work everywhere.
- **Printing the stray call as a transaction.** Useful for a demonstration, and exactly what an
  attacker needs.
