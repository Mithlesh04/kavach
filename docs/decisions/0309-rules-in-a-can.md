# 0309. A permission's rules may be written in its `can`

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [8.3](../spec/08-capabilities-and-agents/03-agents.md#a-permissions-rules-written-in-its-can)

## Context

An agent with guardrails names each permission again and again: once in `can`, once in `limit`, and once in every `approve`. What one permission may do is spread over the agent, and a reader must put it together.

## Decision

1. **A `can` line that names one permission may have a block** with its rules: limit rules as in a `limit` block, and `approve when … by …` with no name.
2. **It is only another way to write the same thing.** The parser turns it into the `can`, `limit` and `approve` it stands for. The checks, their order, the messages, the audit log and the saved totals are the same.
3. **`limit` and `approve` stay.** With both forms for one permission, every rule holds, as two `limit`s for one method already do.

## Consequences

- The example agent of 8.3 names `Payments.refund` once, not three times.
- A rule in a block can't be about a permission the agent doesn't have. A `limit` for a method that isn't in `can` is accepted today, and does nothing.
- There are two ways to write a rule. `kavach fmt` changes neither into the other.

## Alternatives considered

- **A block after a list**, `can Ai, Email.send { count <= 10 per day }`: it isn't clear whether each gets 10 calls or they share them.
- **Removing `limit` and `approve`**: agents in use would break for no gain in safety.
- **A keyword around each kind of rule**, `limit { … }` inside the block: more words, and the rules can't be mixed up without it.
