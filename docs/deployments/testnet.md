# Testnet record

What was deployed, and what happened, on 2026-12-24, with the code of version 0.1.0. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

A user signed an authorization entry for a call that a relayer would submit. A stranger took the
signed entry and submitted only the token transfer inside it. Before each attempt, `strayauth replay`
was given the unsigned transaction and made a prediction.

| Specimen | Predicted | The transfer alone | Moved | What the user has |
| --- | --- | --- | --- | --- |
| `vault-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/5a34d2ea89b1b73bb053de311b804c9ee739f3bffac0b768284ba390146b5979) | 10,000,000 stroops | 0 shares |
| `vault-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | 0 shares |
| `checkout-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/b928a77900cf071d9ff902ed52c305862607cbeb5b98a96597d846a48ca978fe) | 10,000,000 stroops | order paid: false |
| `checkout-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | order paid: false |

The network did what strayauth predicted in all four cases. That is a small number, and all four
contracts were written for this repository. A run on 2026-12-23, with other copies, gave the same
results.

## Contracts

| Specimen | Contract | WASM SHA-256 |
| --- | --- | --- |
| `vault-loose` | [`CCAEGM2G…RVSHJ`](https://stellar.expert/explorer/testnet/contract/CCAEGM2GYRVR5A7USC7FFICLXJCE4E7NRCVRQBARTVLDDKFLTAPRVSHJ) | `b0b7ee8274da231d5f90b13f9fa8f3e035eed63de4ae563ee657f54ffde7fe8b` |
| `vault-tied` | [`CACOM4R4…MHC2F`](https://stellar.expert/explorer/testnet/contract/CACOM4R4YVMMVZWXJ34Z5GL5H3RXMSJJ7MN5ZROXE3JBWXXIOIUMHC2F) | `787caa4ae52bc121ddd0340f6bd14694be6b71cbbf5898d2550a9507c91b00f7` |
| `checkout-loose` | [`CBQBOUCT…GGO3P`](https://stellar.expert/explorer/testnet/contract/CBQBOUCTSW3DMMA7HTYIP5T62UITAB6BH3PKIKPLOOSDVNLCV3OGGO3P) | `f270238e30ba3b9b91e9f9d8b4ec99a3c28bca118bbd10dd8ef11ba9d3ca7f70` |
| `checkout-tied` | [`CCYFXAQF…NX5HI`](https://stellar.expert/explorer/testnet/contract/CCYFXAQFCHUQIQWJV4L7KNQZVJM2HNORGTBYLXLPY4Z2CRWFPPZNX5HI) | `9c48416f6db6abd6e2d5ffbb182ac3f3616fe9e7aa72f157b844348fe99a6c03` |

Full addresses:

```text
vault-loose     CCAEGM2GYRVR5A7USC7FFICLXJCE4E7NRCVRQBARTVLDDKFLTAPRVSHJ
vault-tied      CACOM4R4YVMMVZWXJ34Z5GL5H3RXMSJJ7MN5ZROXE3JBWXXIOIUMHC2F
checkout-loose  CBQBOUCTSW3DMMA7HTYIP5T62UITAB6BH3PKIKPLOOSDVNLCV3OGGO3P
checkout-tied   CCYFXAQFCHUQIQWJV4L7KNQZVJM2HNORGTBYLXLPY4Z2CRWFPPZNX5HI
```

All use test XLM through the native asset contract. None has an admin or an upgrade function.

## Versions

| | |
| --- | --- |
| Network | testnet, protocol 30 |
| soroban-sdk | 30.1.0 |
| stellar-cli | 30.1.0 |
| Rust | 1.95.0, on Windows |
| @stellar/stellar-sdk | 17.5.0 |
| Node.js | 22 |

## Do it again

You need stellar-cli 30.1.0 and Node.js 22. The script creates and funds its own accounts and never
writes a key to disk. It deploys new copies, so your contract addresses will differ. It takes about two
minutes after the builds.

```sh
scripts/build-wasm.sh
cargo build -p strayauth-cli
cd demo/testnet
npm ci
npm start
```

The script ends with an error if any contract behaves differently from what was expected or predicted.
