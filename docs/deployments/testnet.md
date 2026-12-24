# Testnet record

What was deployed, and what happened, on 2026-12-24, with the code of version 0.1.1. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

A user signed an authorization entry for a call that a relayer would submit. A stranger took the
signed entry and submitted only the token transfer inside it. Before each attempt, `strayauth replay`
was given the unsigned transaction and made a prediction.

| Specimen | Predicted | The transfer alone | Moved | What the user has |
| --- | --- | --- | --- | --- |
| `vault-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/4a557cb9a86c20119349cd9886a01e500b52fde983077e6da4f71cde2ffcc3cc) | 10,000,000 stroops | 0 shares |
| `vault-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | 0 shares |
| `checkout-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/34f88efd5352f84388d6dbf33bf36bcd89e7369d4a298ef9e844230b80cf5981) | 10,000,000 stroops | order paid: false |
| `checkout-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | order paid: false |

The network did what strayauth predicted in all four cases. That is a small number, and all four
contracts were written for this repository. Two earlier runs with other copies, on
2026-12-23 and with version 0.1.0, gave the same results.

## Contracts

| Specimen | Contract | WASM SHA-256 |
| --- | --- | --- |
| `vault-loose` | [`CCEIEN46…RGUIN`](https://stellar.expert/explorer/testnet/contract/CCEIEN462F3QCUX3WHK2ZANVF5EGPKBGLDWNGATH4PR65QTUKRJRGUIN) | `b0b7ee8274da231d5f90b13f9fa8f3e035eed63de4ae563ee657f54ffde7fe8b` |
| `vault-tied` | [`CCFEGI4C…6PANK`](https://stellar.expert/explorer/testnet/contract/CCFEGI4C7H74GEEU7I4SV3PHSVJH77JR25N4IPU3SE4W7NJEF7N6PANK) | `787caa4ae52bc121ddd0340f6bd14694be6b71cbbf5898d2550a9507c91b00f7` |
| `checkout-loose` | [`CD7XIMXP…KNHHM`](https://stellar.expert/explorer/testnet/contract/CD7XIMXPKNRJFNOP7MZWJOTUQH7ZO4CWAENZZS5ZVMLPKFIQX6LKNHHM) | `f270238e30ba3b9b91e9f9d8b4ec99a3c28bca118bbd10dd8ef11ba9d3ca7f70` |
| `checkout-tied` | [`CBZMUXJQ…O7YPO`](https://stellar.expert/explorer/testnet/contract/CBZMUXJQMYEZTXJWZNUVYRZY3E7EJO3Y37VATLWKDLJU4V4CHYDO7YPO) | `9c48416f6db6abd6e2d5ffbb182ac3f3616fe9e7aa72f157b844348fe99a6c03` |

Full addresses:

```text
vault-loose     CCEIEN462F3QCUX3WHK2ZANVF5EGPKBGLDWNGATH4PR65QTUKRJRGUIN
vault-tied      CCFEGI4C7H74GEEU7I4SV3PHSVJH77JR25N4IPU3SE4W7NJEF7N6PANK
checkout-loose  CD7XIMXPKNRJFNOP7MZWJOTUQH7ZO4CWAENZZS5ZVMLPKFIQX6LKNHHM
checkout-tied   CBZMUXJQMYEZTXJWZNUVYRZY3E7EJO3Y37VATLWKDLJU4V4CHYDO7YPO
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
