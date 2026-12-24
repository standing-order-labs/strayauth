# Continuous integration

## Your contract's tests

A probe is an ordinary test. If your CI runs `cargo test`, nothing else is needed.

To see that the check works, take the `require_auth` out of the outer function once and watch the test
fail. If it still passes, the probe does not make the call you think it does.

## A deployed contract

Check the transactions your app builds, on a schedule or before a release. Build each one without
signing it, and give it to `strayauth replay`:

```yaml
name: Stray authorizations
on:
  schedule:
    - cron: "0 5 * * 1"
permissions:
  contents: read
jobs:
  replay:
    runs-on: ubuntu-latest
    steps:
      - uses: actions/checkout@v7
      - run: cargo install --locked --git https://github.com/standing-order-labs/strayauth strayauth-cli
      - run: ./build-deposit-transaction.sh > tx.txt
      - run: strayauth replay --rpc-url "$RPC_URL" < tx.txt
        env:
          RPC_URL: ${{ secrets.RPC_URL }}
```

`build-deposit-transaction.sh` stands for whatever your app uses to build one. It must not sign.

The job fails with exit code 1 on a finding, and with 2 when the check could not be done. Treat both
as a failure. When a server is unreliable, repeat the step instead of ignoring code 2.


To see the result on the job's page, add `--format markdown` and append the output to
`$GITHUB_STEP_SUMMARY`. The exit code stays the same.

## Accepting a finding

When a function is meant to come apart, name it. Then the job still fails on anything new:

- in a test, `assert_no_stray_auth_except(&["claim"])`;
- on the command line, `--allow claim`.

Write the reason next to it.
