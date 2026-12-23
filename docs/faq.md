# Questions

**Is a stray entry always a bug?**
No. It is a bug when something was supposed to happen together with the inner call. See
[Harmless stray entries](concepts.md#harmless-stray-entries).

**How common is it?**
We do not know. Two short samples from 2026-12-23, counting contract calls that carried
address-signed entries:

| Network | Ledgers | Such calls | With a stray entry |
| --- | --- | --- | --- |
| testnet | 230 | 340 | 6 |
| mainnet | 51 | 189 | 116 |

Read these with care. They cover minutes, not months. They count calls, not contracts, and a few
callers that repeat themselves decide the share. They say nothing about harm: we only read public
ledgers, and did not test any contract that is not ours. Most contract calls carried no address-signed
entry at all (3,899 of 4,239 on testnet, 3,095 of 3,284 on mainnet).

**My users always submit their own transactions. Does this matter?**
Less. Wallets then use source-account credentials, which cannot be taken out of the transaction. It
starts to matter when you add a relayer, sponsored fees, or a transaction that two people authorize.
Adding the check costs one line, and you may not control how others call your contract.

**Do the address-bound credentials from CAP-71 fix this?**
No. They add the signer's address to what is signed. They do not add the call the transaction makes. A
test in `crates/strayauth/src/account.rs` shows it.

**Does the check cost my users anything?**
The outer `require_auth` becomes the root of the same entry. The user still signs once.

**Why does my test need `mock_all_auths_allowing_non_root_auth`?**
Because somewhere a contract asks for an address that the outer function did not check. That is the
situation this library examines. Write a probe for that call.

**Can I use it with contracts written in another language?**
Yes, through WASM: register the WASM file in the setup closure, or use the command line.

**Does it send anything to a server?**
The library uses no network. The `replay` command asks the RPC server you name for ledger entries.

**Which networks does `replay` work with?**
Any with a Stellar RPC server. It was run against testnet. It only reads, so the network makes no
difference to safety.
