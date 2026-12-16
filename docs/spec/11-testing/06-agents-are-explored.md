# 11.6 Agents are explored

After the generated tests, `kavach test` explores each agent of the program's own code: it sends it many made-up runs of events while it varies everything outside the agent's control, and checks what the agent declared. A run that names one function or block (`--fn`, `--test`, 10.9) explores nothing.

Each **scenario** is one such run:

- **A fresh agent.** It starts as under `kavach test` (8.5): no state file and no journal. Its audit log is kept in memory and never written to its file.
- **Faked capabilities.** Each call of one of the program's own capabilities gives the fake of 11.5: a generated value or one of the method's declared errors. The built-in capabilities get the fakes of 11.5, and the scenario's world (its files, its clock) is its own.
- **AI answers.** `ask<T>` gives a generated `T`. `T` is a checked type (8.4), so this covers **every answer the model could give**, including unhelpful ones (an empty `reason`, `approve: true` on a suspicious note).
- **Events.** A scenario sends 1 to 8 events, each to a handler chosen from the scenario, with generated arguments (11.3). One argument in four is one of the values 11.3 tries first, and the numbers in the agent's `limit` and `approve` conditions count as a `require`'s there: so `approve Payments.refund when amount > 5_000` is reached for an `amount: Int` too, with `5_001` (for a maintainer's review, 2026-12-10). The answers of `ask` and of the capabilities are chosen the same way, so a rule is also reached when the model gives the amount.
- **Time.** Before each event after the first, the clock moves forward: not at all, 1 second, or 1 second less or more than a window of the agent's limits (a minute, an hour, a day, 7 or 30 days, 8.3). The agent's limit windows and the scenario's `Clock` fake (11.5) see the same clock, so limits are pushed to their edges.
- **Approvals.** Each approval request (8.3) is answered from the scenario: approved, rejected, or timed out. A request that times out moves the clock past its deadline (`within`, or 7 days without it, 8.3), and the call is refused with `Denied`, `not approved by finance within 2 days`, as in a real run.

**How many.** Each agent gets as many scenarios as a function gets generated cases: `cases` in `[test]` (200 by default), `deep_cases` with `--deep` (11.9). Every choice a scenario makes comes from a seed made from the run's seed, the agent's name and the scenario's number, so `--seed` repeats the run exactly (for a maintainer's review).

**What fails the run.** These are checked in every scenario, and each one broken is a failure (`✗`), shown with the scenario's events:

- A handler panics, or breaks a contract: its `ensure`, or a `require` or `invariant` of code it calls. A panic at the handler's own `require` means the generated event wasn't valid, and is skipped, as in 11.2.
- A secret reaches the audit log, a prompt or the output: the text of each `secret` field of the scenario's event arguments, 4 characters or longer, is looked for in each. Such a text is made of capital letters, which no other generated text is, so a plain field is never taken for a secret.
- A capability call has no entry in the audit log.

Limits are kept by the agent's guard (8.3), which refuses each call that would break one, so the report counts what each rule allowed and refused.

**Findings.** Some behaviour holds every rule but may still be a mistake. Kavach shows it as a **finding** (`!`), for a reviewer to look at. A finding doesn't fail the run (for a maintainer's review):

- **A failure after a success.** In one event, a call of a capability succeeded, a later call of another failed (with an error or `Denied`), and the event ended with no other capability call. So the first call's effect stays, with nothing done about it. Each pair is reported once, with how many scenarios had it.
- **A rule never reached.** A `limit` rule or an `approve` no scenario's call came to: it went untested.
- **A limit broken in `observe` mode** (8.5), where the guard only reports it.

The result is a short report, not a wall of test names. For the refund bot of [example 05](../../../examples/05-refund-bot/README.md) in `enforce` mode, with one line for each `limit` rule and `approve`:

```
RefundBot   200 scenarios   ✓
  ✓ limit Payments.refund: amount <= 10_000: 412 calls allowed, 37 refused
  ✓ limit Payments.refund: sum(amount) <= 50_000 per day: 375 calls allowed, 37 refused
  ✓ approve Payments.refund when amount > 5_000 by "finance": 41 approved, 38 rejected, 40 timed out
  ✓ no secret reached the audit log, a prompt or the output
  ✓ every capability call is in the audit log
  ! Email.send fails after Payments.refund succeeded in 61 scenarios, and the event ends there. Is this intended?
```

A failure names the scenario and what it sent:

```
RefundBot   200 scenarios   ✗
  ✗ scenario 17: panicked (index 3 is past the end of a list of 3)
      refund_bot.kav:31   const item = order.items[3]
    request(Order(id: 0, items: [])), 1d 0h 0m 1s later request(Order(id: 1, items: []))
```

Scenarios are shown as they ran, not shrunk (for a maintainer's review).

- **Not explored.** An agent whose handlers take a value that can't be generated (11.2) is listed as not explored, with why. So is an agent a scenario finds reaching C or raw memory: exploring happens in the interpreter, as generated cases do (11.2), so its handlers are tested by examples and `test` blocks only.
