# 2.11 Secret fields

A field marked `secret` holds sensitive data such as card numbers, passwords or tokens.

```kavach
type Customer {
    name: String
    secret card_number: String
}
```

Secret values must not flow into `print`, `debug`, logs, AI prompts or error messages, and anything made from one, such as `card_number.upper()` or a list holding it, is a secret too. The compiler rejects code that tries. A record with a secret field never fits a type where that field isn't secret (2.24). Details are in [8.7](../08-capabilities-and-agents/07-secrets.md#87-secrets).

**Any type can be `secret`**, in a field and in a parameter (8.7): a number, a `Bool`, a list, a dict, a record, an optional, a tuple, `Bytes`, `Json` or a function. The whole value is secret, and so is each part of it and anything worked out from it.

```kavach
type Account {
    name: String
    secret pin: Int
    secret codes: [String]
    secret limits: {String: Int}
    secret check: fn(Int) -> Bool
}

print(account)                  // Account(name: "Anna", pin: <secret>, codes: <secret>, limits: <secret>, check: <secret>)
print(account.codes[0])         // compile error: `codes` is secret
if account.pin == 1234 { … }    // allowed: a condition makes nothing secret (8.7)
```

A secret function can be called as any other, and what it gives is not a secret: a lambda can't return one (8.7).

A field of a union's variant (2.6) may be marked `secret` too, and the same rules hold: it prints as `<secret>`, JSON writes it `"<secret>"` (2.12), and a name a `match` takes from it is a secret.

```kavach
type Payment = Cash | Card(holder: String, secret number: String)

const p = Payment.Card(holder: "Anna", number: "4242")
print(p)                                  // Card(holder: "Anna", number: <secret>)
match p {
    Payment.Card(holder, number) => print(number),   // compile error: `number` is secret
    Payment.Cash => print("cash"),
}
```
