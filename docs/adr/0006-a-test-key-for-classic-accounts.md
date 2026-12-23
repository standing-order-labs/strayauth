# 6. A test key for classic accounts

Status: accepted, 2026-12-23

## Context

Most users have `G...` accounts. The host verifies their signatures against the signers stored in the
account's ledger entry. The SDK's `mock_auths` replaces the authorizer with an accept-everything
contract, which only works for `C...` addresses.

## Decision

In the test ledger only, replace the account's signers with one fixed test key, and sign the entry
with that key. The host then verifies a real ed25519 signature over the real payload.

## Consequences

- What was signed is still checked: a test shows that changing the function name after signing is
  refused.
- The account's own multisig setup is not exercised. A probe answers what a valid signature permits,
  not who can produce one.
- The test key is public and is never funded.

## Rejected

- **`mock_all_auths` during replays.** It accepts everything, including what the network refuses.
- **Asking for the user's key.** A tool that asks for keys teaches people to hand them over.
