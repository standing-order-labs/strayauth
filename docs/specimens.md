# Specimens

Small contracts that show one thing each. They are test material. Do not deploy them for real use,
and do not copy the ones marked loose.

| Contract | Shows |
| --- | --- |
| [`vault-tied`](../contracts/vault-tied/src/lib.rs) | A deposit that checks the user. |
| [`vault-loose`](../contracts/vault-loose/src/lib.rs) | The same deposit without the check. The transfer can be taken out. |
| [`checkout-tied`](../contracts/checkout-tied/src/lib.rs) | A payment to a merchant, tied to an order. |
| [`checkout-loose`](../contracts/checkout-loose/src/lib.rs) | The same payment, which can be made without the order being marked paid. |
| [`swap-tied`](../contracts/swap-tied/src/lib.rs) | Two people trade, and both authorize the trade. |
| [`swap-loose`](../contracts/swap-loose/src/lib.rs) | The same trade, where either side can be taken without the other. |
| [`plan-tied`](../contracts/plan-tied/src/lib.rs) | Three payments over time, taken from a token approval. |
| [`plan-loose`](../contracts/plan-loose/src/lib.rs) | The same plan, where the approval can be left behind without a plan, and the payer never agreed to the schedule. |
| [`rewards`](../contracts/rewards/src/lib.rs) | A claim that is complete on its own. |
| [`batcher`](../contracts/batcher/src/lib.rs) | Many claims in one call. They come apart, and that is harmless. |

Each loose contract differs from its tied twin only by the missing `require_auth`. Both twins pass the same unit tests.

## Storage

| Contract | Key | Storage | Why |
| --- | --- | --- | --- |
| vaults | `Token` | instance | Read on every call and never grows. |
| vaults | `Shares(Address)` | persistent | Losing it would lose a user's claim. |
| checkouts | `Shop` | instance | Read on every call and never grows. |
| checkouts | `Order(u64)` | persistent | Without it an order could be opened and paid twice. |
| plans | `Terms` | instance | Read on every call and never grows. |
| plans | `Plan(Address)` | persistent | Without it someone could join, and be charged, twice. |
| `rewards` | `Points(Address)` | persistent | Without it an address could claim twice. |

Every write extends its entry to 30 days, and so does every read of instance storage. Reads of
persistent entries do not extend them. An entry nobody writes for 30 days is archived, not deleted,
and has to be restored before the next use.

The swaps and `batcher` store nothing.

## Events

| Event | Topics | Data |
| --- | --- | --- |
| `deposited` | `from` | `amount` |
| `withdrawn` | `from` | `amount` |
| `opened` | `order` | `price` |
| `paid` | `order`, `buyer` | `price` |
| `swapped` | `a`, `b` | `gave_a`, `gave_b` |
| `joined` | `who` | `price`, `every` |
| `collected` | `who` | `price`, `left` |
| `claimed` | `who` | `points` |

The first topic is always the event name. A stray transfer emits the token's own event and none of
these, so an indexer that follows only the vault does not see the money arrive.

## Errors

| Contract | Code | Name |
| --- | --- | --- |
| vaults | 1 | `InvalidAmount` |
| vaults | 2 | `InsufficientShares` |
| vaults | 3 | `Overflow` |
| vaults | 4 | `NotInitialized` |
| checkouts | 1 | `InvalidPrice` |
| checkouts | 2 | `AlreadyOpen` |
| checkouts | 3 | `UnknownOrder` |
| checkouts | 4 | `AlreadyPaid` |
| checkouts | 5 | `NotInitialized` |
| swaps | 1 | `InvalidAmount` |
| swaps | 2 | `SamePerson` |
| plans | 1 | `InvalidPrice` |
| plans | 2 | `Overflow` |
| plans | 3 | `AlreadyJoined` |
| plans | 4 | `NoPlan` |
| plans | 5 | `NotDue` |
| plans | 6 | `Finished` |
| plans | 7 | `NotInitialized` |
| `rewards` | 1 | `AlreadyClaimed` |
| `batcher` | 1 | `BatchSize` |
