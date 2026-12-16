# 0311. A capability may hold its own code

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [8.2](../spec/08-capabilities-and-agents/02-declaring-capabilities.md#methods-with-a-body), [8.8](../spec/08-capabilities-and-agents/08-running-an-agent.md)

## Context

Writing an agent takes many lines. Each capability method is written twice: its signature in the `capability`, and again in a type that implements it, whose value is then passed to `start`. Most programs have one implementation, so the second copy says nothing new.

## Decision

1. **A capability's methods may have bodies:** all of them, or none.
2. **Then the capability is its own implementation.** `start` may leave it out, and the bodies run. An implementation given to `start` runs instead.
3. **Nothing else changes.** The call goes through the same guard: `can`, limits, approvals, modes, dry run, audit log and journal. Outside an agent it is refused.
4. **`kavach test` never runs a body.** Generated cases get a fake answer. In a `test` block the call is refused, and the message says to give an implementation.
5. **A body has its own `uses`,** and no `self`, contract or `example`.

In the compiler, the capability is one more type that implements it, with no value. Nothing a program writes can make that value or reach a body directly.

## Consequences

- A small agent needs no implementing type and no arguments to `start`.
- **Risk: code for trying things out is left in a capability and shipped.** `start` no longer names what runs, so a `send` that only prints can reach production without an error. What shows it: `kavach audit` lists each body with what it uses (`fn send: Console`, where a real one says `Net`), and the body is in the capability's declaration, where its signature is read. The audit log doesn't tell a body from another implementation.
- An agent's `start` in a test must give an implementation, or the calls are refused. The test fails with a message, not with a real effect.
- A body can't be tested directly. Code worth testing goes in a function that the body calls.

## Alternatives considered

- **A body for some methods only,** as a default an implementation may replace. A reader could not tell from the capability what `start` needs, and an implementation that forgot a method would run the default without a word.
- **Running the bodies in `test` blocks.** A test would send a real email as soon as a capability got a body.
- **A fake answer in `test` blocks too.** It fails now and then by design (11.5), which suits generated cases, and makes a hand-written test hard to read.
- **Fields on a capability, for keys and hosts.** That is a type that implements it, which exists.
