# std-agents

Usage tests for `std.agents` ([spec 14.16](../../../docs/spec/14-standard-library/16-agents.md)): the key of a durable call, and approval requests answered in code. The keywords of agents (`agent`, `can`, `limit`, `approve`, `ask`, `secret`) are in [syntax](../syntax/).

| Item | Covers | Cases |
|---|---|---|
| [call-key](call-key/README.md) | `agents.call_key()` | 2 |
| [waiting](waiting/README.md) | `agents.waiting()` | 3 |
| [answer](answer/README.md) | `agents.answer(id, approved:, by:, reason:)` | 2 |
