# 8.8 Running an agent

An agent is started from ordinary code by providing an implementation for each capability it uses:

```kavach
fn main() ! Error {
    const bot = RefundBot.start(
        Payments: StripePayments(api_key: try env("STRIPE_KEY")),
        Email: SmtpEmail(host: "smtp.example.com"),
    )
    try bot.request(order)      // handle one event
}
```

- `start` takes one implementation, named by its capability, for every declared capability in the agent's `can` (whole or per method). A missing one, an extra one, or a value whose type doesn't implement the capability is a compile error. In a test's body, one the test gives with `with` may be left out: the agent gets the test's (11.8). Built-in capabilities (`Ai`, `Net`, …) need none. A capability whose methods have bodies (8.2) may be left out: its bodies run. An implementation given for it runs instead of them. When the agent `can` use two capabilities of one name (8.3), each is given under that name, and the value's type says which it is for: the one it implements. A type that implements both is a compile error.

  ```kavach
  agent Clerk {
      can pay.Payments, shop.Payments
  }

  const clerk = Clerk.start(
      Payments: Refunder(),   // implements pay.Payments
      Payments: Till(),       // implements shop.Payments
  )
  ```
- `start` gives a running agent. Its type is the agent's name, so a function takes one as `fn serve(bot: RefundBot)`. Each `on` handler is a method on it, with the handler's parameters, giving the handler's value, and it can always fail with an `Error` ([decision 0076](../../decisions/0076-every-send-to-an-agent-can-fail.md)): the handler's own error, a refused call, or, when the handler panics, `panicked: <message> at <file>:<line>`. The panic is printed and written to the audit log (8.6), and the agent goes on serving other events (5.6). The code that sent the event goes on with all its own values as they were, however many sends fail. A running agent has one method of its own besides its handlers: `wait()`, which waits for the events `start` went on with after a restart (8.5).
- **An agent started twice in a program is one agent** ([decision 0313](../../decisions/0313-an-agent-started-twice-is-one-agent.md)): both handles count for the same limits, write to the same journal and audit log, and number their events together. The second `start` leaves events under way alone, and goes on with those left unfinished (8.5). An event runs with the implementations of the handle it was sent through, so give every `start` of an agent the same ones:

  ```kavach
  const a = Clerk.start()
  const b = Clerk.start()
  try a.refund(60)            // under `limit Pay { sum(amount) <= 100 per day }`
  try b.refund(60)            // refused: 120 is over the limit
  ```
- While a handler runs, its capability calls, and those of every function it calls, go to the agent's implementations, checked against its limits and approvals.
