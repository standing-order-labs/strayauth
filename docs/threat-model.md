# Threat model

Two questions: what does strayauth help against, and what could go wrong with strayauth itself?

## The attack it tests for

**Who.** Anyone who sees a signed authorization entry before it is used: the relayer it was sent to,
another signer of the same transaction, someone reading an unprotected API, or a validator or
observer who sees the transaction before it is included.

**What they can do.** Submit the call at the root of the entry, once, until the entry's expiration
ledger, at a moment they choose.

**What they cannot do.** Change the arguments, change the calls below the root, or use the entry
twice. The host prevents all three.

**What they gain.** Often nothing. In the vault example the attacker pays a fee to destroy someone
else's deposit. If they hold shares in the vault themselves, the stranded tokens may raise the value
of their shares. In a two-sided trade they could take one side and drop the other.

Entries carried by source-account credentials are outside this model, because they cannot be taken out
of the transaction.

## Risks of the tool

| Risk | What is done about it |
| --- | --- |
| A clean result that is wrong | Unknown cases fail instead of passing ([decision 5](adr/0005-not-checked-is-not-safe.md)). The gaps are listed in [the limitations](limitations.md). |
| A hostile RPC server | It can lie about ledger entries and so change the result. Use a server you trust. It cannot make the tool sign or send, since the tool can do neither. |
| A hostile contract | Its WASM runs inside the Soroban host's sandbox, with the host's test budget. |
| A hostile transaction | Decoding has a size limit and a depth limit. |
| A leaked API key | Error messages leave out the RPC URL. |
| Helping an attacker | The output describes a fault that the contract's code already shows. The tool cannot submit. See [the disclosure policy](../SECURITY.md). |
| A changed dependency | `Cargo.lock` is committed, the SDK is pinned exactly, CI actions are pinned by commit, and cargo-deny runs weekly. |

## Not covered

The specimens and the demo are not hardened. The demo runs on testnet only and creates new accounts
each time.
