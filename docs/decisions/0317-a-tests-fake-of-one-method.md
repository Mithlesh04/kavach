# 0317. A test's fake of one capability method

- **Status:** Proposed
- **Date:** 2026-12-23

## Context

A test of an agent needs a fake implementation of each capability the agent uses. Today that is a whole type, with the method's signature written again (spec 8.2, 11.8):

```kavach
type FakePayments: Payments {
    fn refund(self, order_id: Int, amount: Int) -> Receipt ! PaymentError {
        Receipt(id: `r{order_id}`)
    }
}

test "a refund gets a receipt" uses Payments {
    const bot = Bot.start(Payments: FakePayments())
    assert (try bot.refund(7, 80)).id == "r7"
}
```

A new user writing agents found this the longest part of a test (16 Dec). The form is a maintainer's choice, so this record waits for one. Nothing is built yet.

## Decision (recommended: option A)

**A. A lambda for one method, in the test's `with`, which reaches the agents the test starts:**

```kavach
test "a refund gets a receipt" with Payments.refund = (order_id, amount) => Receipt(id: `r{order_id}`) {
    const bot = Bot.start()
    assert (try bot.refund(7, 80)).id == "r7"
}
```

- The lambda's parameters and result take their types from the method, so nothing is written twice. It is worked out before the body, as every `with` is, so it sees module constants, not the body's variables.
- Several methods: `with Payments.refund = …, Payments.charge = …`. A method the test doesn't give panics when called: ``Payments.charge has no fake in this test: give it one, `with Payments.charge = …` (spec 11.8)``. Writing both `with Payments = …` and `with Payments.refund = …` is a compile error.
- **New rule:** in a test's body, an agent's `start` may leave out a capability the test gives with `with` (this form or `with Payments = FakePayments()`): the agent gets the test's. Today the test's implementation answers only calls outside agents.
- Built as an implementation the compiler writes from the lambdas, so `kavach run`, native code and native tests (11.2) run it as any implementation; limits, approvals and `approvals: [yes, no]` are unchanged.

## Consequences

- An agent test loses its fake type (5 lines and a second copy of the signature) and the `start` argument.
- The new `start` rule touches the checker (only lexically in a test's body) and both ways of running (an agent started without the capability takes the test's implementation).
- A fake that must count its calls or keep state still needs a type.

## Alternatives considered

- **B. `with Payments = fake(refund: (order_id, amount) => …)`.** Reuses the `fake(…)` of built-in capabilities (`with Ai = fake(answers: […])`), so no new syntax; longer, and `fake` would mean "generated" for built-in ones and "these lambdas" here.
- **C. Lambdas in `start`: `Bot.start(Payments.refund: (order_id, amount) => …)`.** Works outside tests too and may capture the test's variables (a counter), but native code would need function values inside capability dispatch, and production code would gain a second way to implement a capability.
- **Keep the type.** No change; the user's finding stays.
