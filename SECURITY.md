# Security

## Report in private

Use GitHub's [private form](https://github.com/standing-order-labs/strayauth/security/advisories/new).
Please do not open a public issue.

Report these:

- strayauth says a call is clean and it is not, outside the [known limitations](docs/limitations.md);
- a transaction, a contract or an RPC server that makes the tool run something, read files, or leak a
  key or URL;
- anything that would make the tool sign with a real key or submit a transaction.

Say which commit you used and how to repeat it. A failing test is the best report.

You get a first answer within 5 business days. We then agree with you on when to publish. Reporters are
credited in the changelog unless they prefer not to be.

## If you find a stray authorization in someone else's contract

Do not report it here and do not post it in public. Tell that contract's owners in private and give
them time to repair it. Do not submit anybody's entry to prove the point: on a public network that
moves real money. A local replay is proof enough.

## Supported versions

Only the latest commit on `main`, until the first release. After that, the latest release.

## Status

The code has not been audited. The contracts under `contracts/` are examples, and those with `loose` in their name are
faulty on purpose. Do not deploy any of them for real use.
