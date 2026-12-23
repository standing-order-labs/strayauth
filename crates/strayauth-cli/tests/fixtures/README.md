# Fixtures

`vault_loose.wasm` is `contracts/vault-loose` built with stellar-cli 30.1.0 and Rust 1.95.0:

```sh
stellar contract build --package vault-loose --optimize
```

Its SHA-256 is `7df0940be38f64738569c5b0307e39dcb47e2454b646229644792c32f4a5e712`. Rebuild it when the
contract's interface changes. Another operating system may produce different bytes from the same
source, so the tests check behaviour, not the hash.

`stray-entry.txt` and `tied-entry.txt` are testnet transactions that call `deposit` on the two
vaults in [the testnet record](../../../../docs/deployments/testnet.md). Each carries one entry
signed by a throwaway account. Both entries have expired.
