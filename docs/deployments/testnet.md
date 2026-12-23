# Testnet record

What was deployed, and what happened, on 2026-12-23. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## Contracts

| Specimen | Contract | WASM SHA-256 |
| --- | --- | --- |
| `vault-loose` | [`CB4I4NK4…RJYMK`](https://stellar.expert/explorer/testnet/contract/CB4I4NK4Q3ZO665Y4KBQ3LQHBDTEH6ZREDG3EWF3EDZB64RQWXFRJYMK) | `7df0940be38f64738569c5b0307e39dcb47e2454b646229644792c32f4a5e712` |
| `vault-tied` | [`CDVOH5XS…H73NXK`](https://stellar.expert/explorer/testnet/contract/CDVOH5XSYATRVKSDKMS76XFGM4PGTRDF3VJ2Z534KTPYONBJLTH73NXK) | `787caa4ae52bc121ddd0340f6bd14694be6b71cbbf5898d2550a9507c91b00f7` |

Full addresses:

```text
vault-loose  CB4I4NK4Q3ZO665Y4KBQ3LQHBDTEH6ZREDG3EWF3EDZB64RQWXFRJYMK
vault-tied   CDVOH5XSYATRVKSDKMS76XFGM4PGTRDF3VJ2Z534KTPYONBJLTH73NXK
```

Both hold test XLM through the native asset contract. Neither has an admin or an upgrade function.

## What happened

A user signed an authorization entry for a deposit of 1 XLM, for a relayer to submit. A stranger
took the signed entry and submitted only the token transfer.

| | `vault-loose` | `vault-tied` |
| --- | --- | --- |
| The transfer alone | [accepted](https://stellar.expert/explorer/testnet/tx/d168d5aebff776821ee6cbb0899056b143f04797a740ccb0842a08889436d01c) | refused in simulation, `Error(Auth, InvalidAction)` |
| Vault received | 10,000,000 stroops | 0 |
| User received | 0 shares | 0 shares |

`strayauth replay` was then run on the unsigned deposit transactions. It reported `DETACHED` for the
first and `ok` for the second, so the local replay agreed with the network in both cases.

## Versions

| | |
| --- | --- |
| Network | testnet, protocol 30 |
| soroban-sdk | 30.1.0 |
| stellar-cli | 30.1.0 |
| Rust | 1.95.0 |
| @stellar/stellar-sdk | 17.5.0 |
| Node.js | 22 |

## Do it again

You need stellar-cli 30.1.0 and Node.js 22. The script creates and funds its own accounts and never
writes a key to disk. It deploys new copies, so your contract addresses will differ.

```sh
scripts/build-wasm.sh
cd demo/testnet
npm ci
npm start
```

The script prints each deposit as base64. From the top folder, check one before anyone signs it:

```sh
cargo run --release -p strayauth-cli -- replay \
  --rpc-url https://soroban-testnet.stellar.org \
  --tx "<the base64 text after 'deposit'>"
```
