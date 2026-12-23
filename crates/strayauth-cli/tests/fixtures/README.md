# Fixtures

`vault_loose.wasm` is `contracts/vault-loose` built with stellar-cli 30.1.0 and Rust 1.95.0:

```sh
stellar contract build --package vault-loose --optimize
```

Its SHA-256 is `b0b7ee8274da231d5f90b13f9fa8f3e035eed63de4ae563ee657f54ffde7fe8b`. Rebuild it when the
contract's interface changes. Another operating system may produce different bytes from the same
source, and so may another profile in `Cargo.toml`, so the tests check behaviour, not the hash.

`stray-entry.txt` and `tied-entry.txt` are testnet transactions from 2026-12-23 that call `deposit` on
an early copy of each vault. Each carries one entry signed by a throwaway account. Both entries have
expired.
