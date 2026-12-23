# Glossary

**Authorization entry.** A signed statement that an address agrees to a tree of contract calls. It
carries a nonce and an expiration ledger.

**Authorizer.** The address an entry belongs to: an account (`G...`) or a contract (`C...`).

**Credentials.** The part of an entry that proves who agreed. *Source-account* credentials rely on the
signature of the transaction. *Address* credentials carry their own signature and can be moved to
another transaction.

**Detached call.** An inner call that was submitted without the outer call it was signed for.

**Host.** The program that runs Soroban contracts. Validators run it, and so do tests.

**Invariant.** Something that must be true at every moment, such as "tokens held equal shares issued".

**Nonce.** A number that makes an entry usable once.

**Probe.** A repeatable scenario in this library: a ledger, a call, and what must stay true.

**Relayer.** Someone who submits a transaction and pays its fee on behalf of a user.

**Replay.** Here: submitting an entry on its own in a local copy of the ledger. It does not mean using
an entry twice, which the host prevents.

**Root.** The first call in an entry's tree.

**Specimen.** A small contract in this repository that shows one behaviour.

**Stray entry.** An entry whose root is not the call the user meant to make.

**Tied entry.** An entry whose root is the call the user meant to make.
