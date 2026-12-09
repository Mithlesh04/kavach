# 11.1 What you write, what Kavach tests

| You write | Kavach generates and checks |
|---|---|
| Types and invariants (2, 7.3) | Valid values of every type, including edge cases |
| `require` / `ensure` (7.1, 7.2) | Property tests: many inputs that meet `require`; every result must meet `ensure` |
| `example` clauses (7.6) | Concrete cases that also serve as documentation |
| Capabilities (8) | Fake implementations that return every success and every declared error |
| Agents (8.3) | Scenario exploration: AI answers, approvals, limit windows |
| `test` blocks (11.8) | Only multi-step stories the above can't express |

Nothing in the first five rows is extra work. Types, contracts and capabilities are already part of the code. Writing them makes the code clearer **and** makes it tested.
