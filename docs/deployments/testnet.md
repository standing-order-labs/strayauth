# Testnet record

What was deployed, and what happened, on 2026-12-23. Testnet is reset from time to time. When that
happens these contracts disappear and the demo has to be run again.

## What happened

A user signed an authorization entry for a call that a relayer would submit. A stranger took the
signed entry and submitted only the token transfer inside it. Before each attempt, `strayauth replay`
was given the unsigned transaction and made a prediction.

| Specimen | Predicted | The transfer alone | Moved | What the user has |
| --- | --- | --- | --- | --- |
| `vault-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/47dc32210feb22f3c20aeda75f6ae063be4a38e584c0dbf3dec0b0bbff3be43a) | 10,000,000 stroops | 0 shares |
| `vault-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | 0 shares |
| `checkout-loose` | `detached` | [accepted](https://stellar.expert/explorer/testnet/tx/738905158d8b21d4523a9769e256c655e5153b3dc64848562818e1adc65decfb) | 10,000,000 stroops | order paid: false |
| `checkout-tied` | `tied` | refused in simulation, `Error(Auth, InvalidAction)` | 0 | order paid: false |

The network did what strayauth predicted in all four cases. That is a small number, and all four
contracts were written for this repository.

## Contracts

| Specimen | Contract | WASM SHA-256 |
| --- | --- | --- |
| `vault-loose` | [`CD65AK4D…PIPEJ`](https://stellar.expert/explorer/testnet/contract/CD65AK4D3JSRQAOLFC4X2G3PT3OVLOMOJFSIL2S5GPYWQBIJWSKPIPEJ) | `b0b7ee8274da231d5f90b13f9fa8f3e035eed63de4ae563ee657f54ffde7fe8b` |
| `vault-tied` | [`CD6XBIDX…ASQDS`](https://stellar.expert/explorer/testnet/contract/CD6XBIDXC7CJ53KQTY4IZIJ5QUHXL3BYZ45ZFUTE4TYEDNU4IJDASQDS) | `787caa4ae52bc121ddd0340f6bd14694be6b71cbbf5898d2550a9507c91b00f7` |
| `checkout-loose` | [`CCRV7LCF…4KGNX`](https://stellar.expert/explorer/testnet/contract/CCRV7LCFPWHOWCEN6NHDXFNM7RVHPQ7QHEOOFS4HRFVKBA7EAMM4KGNX) | `f270238e30ba3b9b91e9f9d8b4ec99a3c28bca118bbd10dd8ef11ba9d3ca7f70` |
| `checkout-tied` | [`CDA65SGF…IQDEL`](https://stellar.expert/explorer/testnet/contract/CDA65SGF7GC7N3N2522Y4ODUNR4RMKULMZP7ORWMVGQUDKOVVEMIQDEL) | `9c48416f6db6abd6e2d5ffbb182ac3f3616fe9e7aa72f157b844348fe99a6c03` |

Full addresses:

```text
vault-loose     CD65AK4D3JSRQAOLFC4X2G3PT3OVLOMOJFSIL2S5GPYWQBIJWSKPIPEJ
vault-tied      CD6XBIDXC7CJ53KQTY4IZIJ5QUHXL3BYZ45ZFUTE4TYEDNU4IJDASQDS
checkout-loose  CCRV7LCFPWHOWCEN6NHDXFNM7RVHPQ7QHEOOFS4HRFVKBA7EAMM4KGNX
checkout-tied   CDA65SGF7GC7N3N2522Y4ODUNR4RMKULMZP7ORWMVGQUDKOVVEMIQDEL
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
