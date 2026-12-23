# Limitations

What a clean result does and does not tell you.

**One call at a time.** A probe examines the call you describe, with the arguments and ledger you set
up. Other functions, other arguments and other states need their own probes.

**Only detached entries.** These are different faults, and this tool does not look for them:

- a function that forgets to check authorization at all;
- `require_auth_for_args` that leaves out an argument that matters;
- an entry that is replayed twice, which the host already prevents with nonces;
- a smart wallet whose `__check_auth` accepts too much.

**Source accounts.** When the user is also the account that submits the transaction, wallets
normally use source-account credentials. Those cannot be taken out of the transaction, and nothing is
exposed. Findings apply when someone else submits: a relayer, a sponsor, or another party to the same
transaction. The tool assumes that case unless you name the submitter with `Probe::submitted_by`.

**Contract authorizers.** When a deployed contract signs, such as a smart wallet, the library cannot
make its signature. The probe ends in an error until you say `assume_signed_by`. The wallet is then
replaced by one that approves everything, so the wallet's own rules are not tested.

**Contract creations.** Entries that authorize creating a contract are reported and not replayed.

**Order.** Stray entries are tried alone, and then after the stray entries recorded before them.
Other orders and other subsets are not tried.

**Live state over RPC.** Entries are read one by one. If a new ledger closes in between, the local
copy mixes two ledgers. Run the check again if a result looks odd.

**Test host and network.** Replays use the SDK's test host. Four contracts, all written for this
repository, have been compared with testnet, on 2026-12-23. See the [testnet record](deployments/testnet.md).

**Changed arguments.** A stray entry says nothing about the outer call, so its submitter can also
keep the outer call and change its arguments. A probe reports the stray entry, and does not try other
arguments. `crates/strayauth/tests/plan.rs` shows a payment schedule changed this way.

**Resource limits.** A probe allows each call slightly more instructions than the network does, and
ignores the network's other limits. Your ordinary tests check those. A replay that uses up its budget
is `Skipped`.

**No audit.** Nobody outside the project has reviewed this code.
