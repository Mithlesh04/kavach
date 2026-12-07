# 0186. Audit records in a hash chain, optionally signed with Ed25519

- **Status:** Accepted (a maintainer, 2026-12-08: accepted as built, its open points settled as written)
- **Date:** 2026-12-07
- **Changes:** spec [8.6](../spec/08-capabilities-and-agents/06-audit-log.md) (the chain, signing and checking), [8.5](../spec/08-capabilities-and-agents/05-agent-modes.md) (`Audit.signing_key_env`) and [10.5](../spec/10-modules-and-packages/05-command-line.md) (`kavach audit verify`); to-do "Noted for later", *Agent activity to outside tools*

## Context

An agent's audit log (spec 8.6) says what the agent did. A person who can write the file can also change it: take out a refund, change an amount. Teams that answer to auditors, and the chip-design harness Sakshi, asked for a log whose changes can be found: "who audits the agents".

What Kavach already has: the log is a file the runtime appends to, as text or as JSON lines, with each entry also sent to an OpenTelemetry collector when asked. `std.crypto` (decision [0093](0093-std-crypto.md)) has SHA-256 and Ed25519 from `ring`, and secrets are kept out of logs (8.7).

The format is hard to change once logs exist: tools that read them, and logs kept for years, depend on it.

## Decision

1. **Every record carries the hash of the one before.** A record is an entry or a note: a line not starting with two spaces, with the lines after it that do. Its last line is `prev: <SHA-256 of the previous record, as written, in lowercase hex>`, or 64 zeros for a file's first record. In JSON lines, `prev` is the last field. The chain is always on when the log is: there is no setting to turn it off.
2. **A line break in a value goes on indented by two spaces**, so a record's end is never in doubt.
3. **Signing is optional**: `Audit(signing_key_env: "AUDIT_KEY")` names an environment variable holding the base64 of `crypto.ed25519_secret()`. Each record then ends with `signature:`, the Ed25519 signature of the record up to and with its `prev`, in base64; in JSON lines, `signature` after `prev`, over the line as it would be without it. A key that is missing or isn't one stops the program when the agent starts.
4. **`kavach audit verify <log> [--key <public key>]`** checks the chain, and with `--key` every signature, and names the first record that breaks.
5. The hashing and signing are `ring`'s, through `kavach_runtime_net`, given to the runtime core when an agent starts, as the OTLP sender is. A build without `std.crypto` (the browser playground) writes records without the chain.

## Consequences

- A record changed, removed or put in after it was written breaks the chain at the next record, and one removed from the start at the first. Records cut from the end break nothing; the collector's copy, or the last hash kept elsewhere, shows that.
- With signing, someone who can write the file but hasn't the key can't make a new chain that checks.
- Each record costs a SHA-256 of the one before, and with a key, a signature: microseconds, against a capability call.
- Writing is serialized for each file in the program, so the chain follows the file's order. Two programs writing one log would fork the chain; `verify` shows where.
- The text format gains a line per record, two with signing.

## Alternatives considered

- **A chain only when asked for.** One more setting, and logs without it can't be checked later. The cost is small, so it is always on.
- **A Merkle tree or a transparency log** (as Certificate Transparency keeps). It proves a record is in the log without reading all of it, but needs a service and more format. A plain chain does the job for one file.
- **HMAC instead of a signature.** The checker would need the secret key too, so anyone who can check could also forge.
- **Signing only a periodic checkpoint.** Fewer signatures, but records after the last checkpoint can be changed unseen.
- **SHA-256 written by hand in the runtime core**, so builds without `ring` chain too. Decision 0093 keeps cryptography to vetted libraries.
