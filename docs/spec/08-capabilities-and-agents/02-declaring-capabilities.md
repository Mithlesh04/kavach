# 8.2 Declaring your own capabilities

A `capability` names an outside system your code depends on:

```kavach
capability Payments {
    fn refund(order_id: Int, amount: Decimal) -> Receipt ! PaymentError
    fn charge(order_id: Int, amount: Decimal) -> Receipt ! PaymentError
}
```

Code calls it through its name:

```kavach
const receipt = try Payments.refund(order.id, order.amount)
```

An implementation is an ordinary type that implements the capability like an interface. Implementations need their own capabilities (here `Net`):

```kavach
type StripePayments: Payments {
    secret api_key: String

    fn refund(self, order_id: Int, amount: Decimal) -> Receipt ! PaymentError uses Net { … }
    fn charge(self, order_id: Int, amount: Decimal) -> Receipt ! PaymentError uses Net { … }
}
```

An implementation keeps the promise as an interface's does (2.8): it has each of the capability's methods, with the same parameters, value and error, or it is a compile error. Its `uses` is its own, and a method that never fails may leave out its error (for a maintainer's review), as only a refusal can fail that call:

```kavach
type FixedPayments: Payments {   // error: it needs the method `charge`
    fn refund(self, order_id: Int, amount: Decimal) -> Receipt ! PaymentError {
        Receipt(id: "r1")
    }
}
```

Capabilities can be granted whole (`Payments`) or per method (`Payments.refund`).

**A capability is known by its declaration**, not by its name alone. Two modules may each declare a `Payments`: they are two capabilities, and granting one never grants the other. Another module's is named through its module, as a type is (10.2), in `uses`, in `can` (8.3) and in a test's `with` (11.8). A message names a capability by its name, and through its module only when another module declares one of that name too:

```kavach
use pay
use shop

fn settle(order_id: Int) -> String ! Error uses pay.Payments {
    const id = try pay.refund_id(order_id)    // `pay`'s Payments
    const paid = try shop.charged(5)          // error: `settle` uses shop.Payments (through `charged`), but its `uses` clause doesn't list it
    `{id} {paid}`
}
```

**Every capability call can be refused**: by a `limit`, by a person, or because nothing implements the capability here. So the error of a capability's method always has the variant `Denied(reason: String)`, and Kavach adds it when you don't write it ([decision 0310](../../decisions/0310-denied-without-writing-it.md)):

```kavach
type PaymentError = Declined | Unavailable      // and `Denied(reason: String)`

const receipt = Payments.refund(order.id, order.amount) catch e => match e {
    PaymentError.Denied(reason) => fail RefundError.Blocked(reason),
    PaymentError.Declined => fail RefundError.Declined,
    PaymentError.Unavailable => fail RefundError.TryLater,
}
```

A `match` that leaves the refusal out is a compile error, as for any variant (4.3). The variant belongs to the union, so it is there everywhere the union is used, not only at the call. Writing `Denied(reason: String)` in the union yourself means the same.

**A method with no error can be refused too.** Its call fails with the built-in `CapabilityError`, whose only variant is `Denied(reason: String)` (14.16), so it needs `try`, `catch` or `match` as any call that can fail (5.2):

```kavach
capability Email {
    fn send(to: String, body: String)           // no error of its own
}

Email.send("anna@example.com", "Hi") catch e => match e {
    CapabilityError.Denied(reason) => print(`not sent: {reason}`),
}
Email.send("anna@example.com", "Hi")            // error: the call can fail
```

- Kavach adds the variant to a union of the capability's own package, in any of its files. A union of the standard library or of another package gets nothing added, as its own code can't know of the refusal: one without the variant is a compile error there, and so is an error that is no union, such as `String` or `Error`. Declare a union of your own, such as `type EmailError = Failed(message: String)`.
- A `Denied` with other fields, and an enum whose variants have values (2.6), are compile errors there too.
- A type of your own named `Denied`, or a `Denied` in another union, is not touched.

A call is answered by the implementation the running agent was started with (8.8), or the one a test provides (11.8). Anywhere else nothing implements the capability, and the call fails with `Denied("no implementation of Payments")`.

## Methods with a body

A capability's methods may have bodies. Then the capability is its own implementation, and `start` may leave it out (8.8):

```kavach
type EmailError = NotSent | Denied(reason: String)

capability Email {
    fn send(to: String, body: String) ! EmailError uses Console {
        print(`[email to {to}] {body}`)
    }
}

agent Helper {
    can Email.send
    on greet(name: String) ! Error {
        try Email.send("anna@example.com", `Hello, {name}`)
    }
}

fn main() ! Error {
    try Helper.start().greet("Anna")        // runs the body above
}
```

- **Every method has a body, or none has.** Some with and some without is a compile error:

```kavach
capability Email {
    fn send(to: String) ! EmailError uses Console { print(to) }
    fn check(to: String) ! EmailError        // error: `Email.send` has a body and `Email.check` has none
}
```

- A body is a function of its own: it takes no `self` (a compile error), and the capability has no fields. What needs a value, such as a key or a host, is a type that implements the capability, as above.
- A body uses what its own `uses` lists, as an implementation's method does. The agent doesn't need those: its `can` lists `Email.send`. They stay in view in the signature, in `kavach audit` (10.5), and in what a dependency must be granted (10.12).
- Everything that guards a call is the same as for an implementation given to `start`: `can`, limits and approvals (8.3), the agent's mode, `--dry-run`, which doesn't run the body, and the journal (8.5), and the audit log (8.6).
- A body answers only an agent's calls. Anywhere else a call is refused, as above.
- **`kavach test` never runs a body,** so a test can't send a real email by surprise. Its report lists each body as not tested: `not generated: Email.send: a capability's own body, which never runs in a test (8.2)`. Generated cases and scenarios get the fakes of 11.5. An `example` is pure, so it reaches no agent (7.6). In a `test` block, an agent started without an implementation of `Email` has its call refused: `Denied("no implementation of Email: its own body never runs in a test, so give the agent one, `start(Email: …)`")`. A test gives a fake one as before, `Helper.start(Email: FakeEmail())`, or fakes the method, `with Email.send = (to, body) => print(to)`, which an agent started in the test without one gets (11.8). Events a crash left in a journal aren't run again either, as a test keeps no journal (8.5).
- So a method with a body has no contract and no `example` (7.6), a compile error: nothing would check them. Write them on a function that the body calls.
