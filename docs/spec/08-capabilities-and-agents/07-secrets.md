# 8.7 Secrets

Fields marked `secret` (2.11) are tracked by the compiler wherever their value goes. A secret value **must not** flow into:

- `print`, `debug` or string interpolation
- AI prompts (`ask`)
- error messages
- the audit log or any log

```kavach
const prompt = `Card ends with {customer.card_number}`   // compile error E0302
```

A secret can only be passed to code that is allowed to receive it: a parameter or field that is itself marked `secret`, such as `StripePayments.api_key`. To deliberately reveal one, write `reveal(value)`. This is visible in code review and listed by `kavach audit`.

**Anything made from a secret is secret** (a maintainer, 2026-11-26). An expression with a secret part is secret, whatever it computes: a method's result (`card.upper()`, `card.len()`, `card == other`), a list, tuple, dict or record holding it, an `if` or `match` whose branch gives it, and text built from it. A variable given a secret, when it is made or later (`=`, `+=`, or into a part of it, `xs[0] = …`), is secret everywhere in its function, even above that line, as a loop may come back to it. So are the names a `for`, `match`, `if let` or destructuring takes from a secret. Only `reveal(…)` makes a value public, so even a secret's length or a comparison with it is written out where it happens:

```kavach
print(customer.card.upper())                 // compile error: a secret
print([customer.card])                       // compile error: a list holding a secret
let last = ""
last = customer.card                         // `last` is secret, above this line too
print(reveal(customer.card.len()))           // allowed, and visible in review
```

A few cases follow from these rules (for a maintainer's review):

- **Calls.** A call gives a secret only when its result is `-> secret` (below), or when it is a method of a secret: a secret argument is refused unless its parameter is `secret`, so it can't come back another way. The parameters of built-in methods aren't, so `name.contains(card)` and `cards.push(card)` are refused too.
- **Parts.** Storing a secret in a part of a variable makes the variable secret: after `xs[0] = card`, `xs` is. A field that isn't `secret` can't take one, later as when the record is made. A copy made with `with` (2.4) follows the same rule as the record made with its type's name: `s with { key: key }` puts the secret in the `secret` field `key`, and the copy isn't secret, as `Server(cert: c, key: key)` isn't; `s with { cert: key }` is refused. Nor can a part of `self`, or an `inout` parameter (3.9) or a part of one: the caller would get the secret unseen.
- **`inout secret`.** A parameter marked with both (3.9) may be given a secret inside the function, so what comes back is one: after `renew(token)`, the variable `token` is secret. A field given to it must be `secret`. An interface's method and the one that implements it mark the same `inout` parameters `secret`.

  ```kavach
  fn renew(inout secret token: String) {
      token = token + "-2"
  }

  let key = "abc"
  renew(key)
  print(key)                                 // compile error: `key` is secret
  ```

- **Lambdas.** A lambda given to a method of a secret takes secrets as its parameters, and may return what they hold: in `cards.map(c => c.upper())` the result is secret anyway. A dot lambda (3.3) is a lambda too: in `cards.map(.upper())` the value it takes is a secret, so `` cards.map(.len() + `{.upper()}`.len()) `` is refused, and `customers.sort_by(.card)` is refused as `customers.sort_by(c => c.card)` is.
- **Tasks.** A task of any kind (`spawn`, `spawn thread`, `spawn cores`, `spawn process`, 9.8) takes a secret for a `secret` parameter only. A task whose call gives a secret is one, and so is what its `wait` gives. `spawn process` hands the new process its arguments through a pipe: they are never in its command line or its environment variables, where other programs can read them.
- **Between tasks.** A channel (9.4) takes no secret by itself: send a record with a `secret` field, which stays secret at the other end. `Shared(key)` is a secret, and a `Shared` that isn't one takes none (9.5). What a loop `on cores` or `parallel_map` makes from secrets is a secret.
- **Conditions.** The condition of an `if`, or the value a `match` looks at, doesn't make the result secret: `if card == "" { "none" } else { "some" }` is not.

**No change of type makes a secret plain** ([decision 0292](../../decisions/0292-a-secret-field-is-part-of-the-type.md), for a maintainer's review):

- **Types.** Whether a field is `secret` is part of a type made from a record (2.24). `User only password` and `(password: String)` are two types, in a list, an optional, a tuple, a type argument or a function's type too, so neither fits where the other is expected.
- **Errors.** The error of a built-in conversion or method quotes what it was given, so one made from a secret is a secret. In `Int(card) catch e => …`, `e` is one. `try Int(card)` and `spawn Int(card)`, which pass it on, are refused, and so is `fail card`.
- **Methods.** In a method called on a secret, `self` is the secret. The method may give it back, as the result is a secret anyway. When it lets `self` go where no secret may, the call on the secret is refused, and the message says where. A `secret` field's value is dropped as a secret, so its type's `drop` (6.1) is checked in the same way, and the field is refused. The standard library's methods are trusted, as the built-in ones are.
- **Function values.** A function with `-> secret T` can't be a function value: its type couldn't say so.
- **Interfaces.** Where an interface's method takes a `secret` parameter, so does each method that implements it.

```kavach
fn show(p: (password: String)) { … }

show(user.only(password))                    // compile error: `password` is secret in the value
show((password: reveal(user.password)))      // allowed, and visible in review

const n = Int(user.password) catch e => {
    print(e)                                 // compile error: `e` is secret
    0
}
```

Encoding is covered too: `json.of` and `json.stringify` write a `secret` field as `"<secret>"`, as `print` does (2.12, [decision 0132](../../decisions/0132-json-for-every-value.md)), and so does `grpc.encode<T>`, which builds JSON before its Protocol Buffers. The secret's value never leaves this way; to send it, pass it to a `secret` parameter or `reveal` it. The agent journal (8.5) is the one deliberate exception: it holds secrets as state, not as a log.

```kavach
fn charge(secret card: String, amount: Decimal) -> Receipt ! PaymentError uses Net { … }
fn remember(text: String) { … }

const receipt = try charge(order.card, order.amount)   // fine: `card` is secret
remember(order.card)                                  // compile error: `text` isn't secret
remember(reveal(order.card))                          // allowed, and visible in review
```

Inside `charge`, `card` is a secret like the field it came from, and so is a variable set from a secret (`const c = order.card`). The audit log writes `<secret>` for an argument of a `secret` parameter, and for the result of a `-> secret T` method (8.6).

A value read from the environment with `env(name)` is a secret too (10.13): keys and passwords usually come that way.

**A key written in the program.** A plain value fits a `secret` parameter, so a key, a password or a token can be written in the code, where anyone who can read the program can read it. Giving one to the standard library gets a warning that says so, with the code `secret` (decided by a maintainer, 2026-12-16):

```kavach
const signing_key = "made-up-key-7731"

fn sign(data: Bytes) -> Bytes {
    crypto.hmac_sha256(signing_key.bytes(), data)        // warning: this key is written in the program
}

fn sign_well(data: Bytes) -> Bytes ! Error uses Env {
    crypto.hmac_sha256((try env("APP_KEY")).bytes(), data)   // the key stays outside (10.13)
}
```

- **Where:** the `secret` parameters `key`, `password` and `token` of the standard library's functions: `std.crypto`'s (14.19), the private key of TLS and `http.serve` (14.10, 14.11), `http.basic` and `http.bearer` (14.11.11), `http.sign_cookie` and `http.signed_cookie` (14.11.8), and `system.add_user` (14.25).
- **What counts as written:** a value made of nothing but literals: text, a list of numbers as `Bytes`, a template or a sum of such parts, their `.bytes()`, `.repeat(n)`, `.trim()`, `.lower()` or `.upper()`, what `base64.decode` or a `crypto.sha…` hash makes of them, and a `const` set to one, in the function or in a module. A value with any other part, such as a parameter or what `env` gave, gets no warning. Nor does empty text, or a TLS `key` that isn't a private key's PEM text.
- **Not in tests:** a `test` block, an `example` clause and a `name.test.kav` file use made-up keys, so they get no warning.
- Data, public keys, hashes and signatures never get one.

**Returning a secret.** A function that returns a secret says so in its result: `-> secret T` ([decision 0094](../../decisions/0094-secret-results.md)). A call to it gives a secret, like the field it came from. Returning a secret from a function whose result isn't `secret` is a compile error, so a helper can't turn a secret into plain text. Interface methods and the methods that implement them agree on it.

```kavach
fn database_url() -> secret String ! Error uses Env {
    try env("DATABASE_URL")
}

fn leak() -> String ! Error uses Env {
    try env("DATABASE_URL")              // compile error: the result isn't `secret`
}

fn main() ! Error uses Env {
    const url = try database_url()       // a secret
    print(`using {url}`)                 // compile error: `url` is secret
    print(`using {reveal(url)}`)         // allowed, and visible in review
}
```

A lambda can't return a secret: a function type has no way to say so, so a named function with `-> secret T` does it. The one exception is a lambda written in the call of a list's `map`, `flat_map` or `parallel_map`, the methods whose result holds what the lambda gives (14.2, 9.3). Its last value may be a secret, and the list the call makes is a secret then, as what `parallel_map` makes from secrets is (decided by a maintainer, 2026-12-24). A dot lambda there may too: `customers.map(.card)` is a secret `[String]`. A lambda kept in a variable, given to a function of the program or to any other method, or a `return` of a secret inside one, is still refused:

```kavach
fn renew(key: String) -> secret String { … }

const renewed = keys.parallel_map(k => renew(k))   // a secret `[String]`
print(renewed)                                     // compile error: `renewed` is secret
print(reveal(renewed.len()))                       // allowed, and visible in review

const again = k => renew(k)                        // compile error: a lambda can't return a secret
```

**Panics about a secret.** A panic shows the values it is about, so one made from a secret would get out. Where an expression is made from a secret, a panic there shows `<secret>` for each of its values: the other values too, as the sum or the limit beside a number may give it away. The message keeps its kind and its place, in the interpreter, in native code and on a board (decided by a maintainer, 2026-12-16).

```kavach
fn check(secret pin: Int, xs: [Int]) {
    const small = Int8(pin)     // panic: <secret> doesn't fit in Int8
    const big = pin * pin       // panic: integer overflow: <secret> * <secret> doesn't fit in Int
    const x = xs[pin]           // panic: index <secret> is out of range: the list has <secret> items
}
```

- In a method called on a secret, `self` is the secret, so a panic about `self` hides its values there, in every call of the method. So do the methods behind the operators (2.16) used on a secret, for both operands.
- What a panic says with no value in it stays: `division by zero`, or a contract's own text, `contract failed: require pin > 999`.
- So do the messages made from it: the error `.wait()` gives for a task that panicked, the audit log's line and a crash report.
- With `catch`, `Int8(pin) catch e => …`, there is no panic, and `e` is a secret.
