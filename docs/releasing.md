# Releasing

A release happens when there is something worth releasing, and at least once a quarter while there are
unreleased changes. A fix for a wrong clean result is released as soon as it is ready.

## Versions

The crates in `crates/` and the specimens share one version. Before 1.0:

- a **minor** version can change the library's interface, the command line, or the exact soroban-sdk
  version;
- a **patch** version does none of these, unless a wrong clean result cannot be repaired without it. The
  changelog then names the change.

## Steps

1. Check that CI is green on `main`, and that no open issue describes a wrong clean result.
2. Run the demo on testnet and update [the record](deployments/testnet.md).
3. Move the entries under "Unreleased" in the [changelog](../CHANGELOG.md) to the new version, with the
   date. Set the version in `Cargo.toml` and in `crates/strayauth-cli/Cargo.toml`.
4. Run the Release workflow by hand on that branch. It builds the programs and publishes nothing.
   Open a pull request with that change alone, and merge it when CI is green.
5. Tag the merge commit and push the tag:

   ```sh
   git tag -a v0.1.0 -m "strayauth 0.1.0"
   git push origin v0.1.0
   ```

6. The tag starts the [Release workflow](../.github/workflows/release.yml). It tests, builds for Linux
   and Windows, and prepares a draft release with checksums and the changelog section. Read the draft,
   then publish it.

Nothing is published to crates.io yet, so people install from the repository or from a release. The
workflow already checks that both crates build from their packages.

## When a new soroban-sdk comes out

The SDK version is pinned exactly, because the library uses test functions that can change. Raise it in
`Cargo.toml`, run every check, build the fixture again as its
[README](../crates/strayauth-cli/tests/fixtures/README.md) says, and run the testnet demo.
