# Writing probes

[Getting started](../getting-started.md) shows the smallest probe. This page covers the rest.

## Which calls need one

Probe every function that calls another contract on behalf of a user. Token transfers are the usual
case. Functions that touch only their own storage cannot leave a stray entry, because there is no
inner call to detach.

## Say what must stay true

```rust
probe.invariant("tokens held equal shares issued", |env, s| {
    TokenClient::new(env, &s.token).balance(&s.vault)
        == VaultClient::new(env, &s.vault).shares(&s.user)
})
```

A good invariant links the two sides of a deal: tokens held and shares issued, money received and
order marked paid, votes counted and tokens locked. It has to hold before the call and after it. If
it does not, `run` returns `ProbeError::InvariantNeverHeld`.

An invariant about one side only, such as "tokens are conserved", holds after almost any replay and
proves little.

## Watch numbers

```rust
probe.watch("user shares", |env, s| VaultClient::new(env, &s.vault).shares(&s.user))
```

The report then shows the number before the call, after it, and after the replay.

## Pick an assertion

| Assertion | Fails on |
| --- | --- |
| `assert_no_stray_auth()` | any detached or skipped entry |
| `assert_no_stray_auth_except(&["claim"])` | the same, but an unbroken entry starting at `claim` is accepted |
| `assert_unbroken()` | broken invariants and skipped entries only |

Start with the first. Move to the second when a batch is meant to come apart, and write down why. The
third is only as good as your invariants.

## Submit later

```rust
probe.later(720) // about one hour
```

Whoever holds an entry chooses when to use it, up to its expiration ledger. Use this when prices or
deadlines matter. Ledger time moves five seconds for each ledger.

## Say who signs, and how

```rust
probe.submitted_by(|s| s.user.clone())     // the user sends the transaction themselves
probe.assume_signed_by(|s| s.wallet.clone()) // a smart wallet approves
```

The first is only right if the call can never arrive through a relayer. Entries of that person become
`Covered`. The second replaces the wallet with one that approves everything, so it says nothing about
the wallet's own rules.

## Start from real state

```rust
let snapshot = LedgerSnapshot::read_file("ledger.json").unwrap();
probe.on_ledger(snapshot)
```

The file is the one `stellar snapshot create` writes. Contracts in it must be WASM. For entries fetched
on demand, see `Probe::on_source` in the [library reference](../reference/library.md).

## Errors

| Error | What to do |
| --- | --- |
| `CallFailed` | The call fails even with every authorization granted. Fix the scenario first. |
| `NotEnforceable` | The call works only with mocked authorization. A contract probably needs `authorize_as_current_contract`. |
| `InvariantNeverHeld` | The invariant is false without any replay. Reword it. |
| `NotRepeatable` | The closures did something else in a later run. Make them do the same every time. |
| `Unsupported` | The authorizer cannot be given a test signature. A smart wallet needs `assume_signed_by`. |
