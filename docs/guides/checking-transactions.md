# Checking a transaction

The `strayauth` program checks a transaction that somebody has built and nobody has signed yet. Use it
when you run a relayer, build a wallet, or want to look at a contract you did not write.

```sh
cargo install --git https://github.com/standing-order-labs/strayauth strayauth-cli
```

## Replay against a network

```sh
stellar contract invoke --network testnet --source alice --id CONTRACT_ID --build-only -- \
  deposit --from GABC... --amount 100 > tx.txt

strayauth replay --rpc-url https://soroban-testnet.stellar.org < tx.txt
```

The program reads the ledger entries the call needs, runs the call on your machine, and replays its
stray parts there. It does not ask for a key and it cannot submit anything. The transaction needs no
authorization entries and no signature, because the program records what would be needed.

Without invariants it can say `DETACHED` but never `BROKEN`. Read the lines that start with
`never written`. They name what the whole call stores and the detached part does not:

```text
call CB4I…JYMK.deposit
  DETACHED GDDL…7R6I signs CDLZ…CYSC.transfer; anyone holding it can submit it alone
             never written: CB4I…JYMK Shares(GDDL…7R6I)
             the call the user signed for no longer works
```

## Look at attached entries

```sh
strayauth entries < simulated-tx.txt
```

This works offline on a transaction that already carries entries. It says which of them start
somewhere other than the call. It cannot say whether the inner contract would accept them.

## In CI

The exit code is 0 when nothing was found, 1 when something was, and 2 when the check could not be
done. Accept a batch that is meant to come apart by naming the inner function:

```sh
strayauth replay --rpc-url "$STELLAR_RPC_URL" --allow claim --tx "$TX"
```

`--format json` prints [a stable format](../reference/json.md).

## If you find one in someone else's contract

Tell the owners in private first. A stray entry on a live contract can cost their users money, and a
public issue tells everyone before it is repaired.
