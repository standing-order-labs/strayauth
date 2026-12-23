# Concepts

## Authorization entries

When a contract calls `user.require_auth()`, the host looks for proof that the user agreed. If the
user submits the transaction themselves, their signature on the transaction is enough. If somebody
else submits it, the user signs an *authorization entry* and hands it over.

An entry contains a tree of calls. The top of the tree, its *root*, is the first contract in the call
chain that asked for this user. Everything below it is what that contract calls next that also asks
for the user.

## Tied and stray

The signature covers the tree and nothing above it. Take a vault whose `deposit` moves the user's
tokens:

| `deposit` checks the user | `deposit` does not |
| --- | --- |
| root: `vault.deposit` | root: `token.transfer` |
| below it: `token.transfer` | |
| the transfer is valid only inside the deposit | the transfer is valid on its own |

On the left the entry is **tied** to the call. On the right it is **stray**. The user meant to deposit,
but what they signed says only "move my tokens to this address". Whoever holds the entry can submit
exactly that. The vault gets the tokens, no shares are issued, and the nonce is used up, so the real
deposit fails afterwards.

## Why ordinary tests miss it

The deposit works. Balances are right, events are right. `mock_all_auths()` does refuse such a call,
and many authors then switch to `mock_all_auths_allowing_non_root_auth()` to make the test pass. The
SDK documentation warns about that function: the calls it allows can be front-run.

## Harmless stray entries

Being stray is not always a fault. A batch that claims rewards for ten people produces ten stray
entries. Each can be submitted alone, and each then does exactly what its owner agreed to. What
decides is whether something was supposed to happen *together* with the inner call.

## Verdicts

| Verdict | Meaning |
| --- | --- |
| `Tied` | The entry starts at the call itself. There is nothing smaller to submit. |
| `Covered` | The entry is stray, but its authorizer submits the transaction themselves. |
| `Refused` | The entry is stray, but the inner contract refused it. |
| `Detached` | The inner call went through without the outer one. No invariant broke. |
| `Broken` | It went through and broke an invariant you gave. |
| `Skipped` | It could not be replayed. Treat it as unknown. |

## Repair

Call `require_auth` on the user at the start of the outer function, before calling the other
contract. The entry's root then becomes the outer call. That is the only difference between
[`vault-loose`](../contracts/vault-loose/src/lib.rs) and
[`vault-tied`](../contracts/vault-tied/src/lib.rs).
