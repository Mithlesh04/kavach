# 0292. A secret field is part of the type

- **Status:** Accepted (a maintainer, 2026-12-16)
- **Date:** 2026-12-16
- **Changes:** spec [2.11](../spec/02-types/11-secret-fields.md), [2.14](../spec/02-types/14-anonymous-records.md), [2.24](../spec/02-types/24-types-made-from-types.md), [8.6](../spec/08-capabilities-and-agents/06-audit-log.md), [8.7](../spec/08-capabilities-and-agents/07-secrets.md), [11.8](../spec/11-testing/08-hand-written-tests.md), [14.6](../spec/14-standard-library/06-io-and-cli.md), [14.34](../spec/14-standard-library/34-table.md)

## Context

A type made from a record keeps its `secret` fields (2.24): `User only password` is `(password: String)` with `password` secret. Anonymous records match by their fields' names and types (2.14), and the checker left the mark out of that comparison. So `u.only(password)` fit a parameter of type `(password: String)`, and no spec rule said what happens to the mark. The interpreter keeps the mark in each value, and printed `<secret>`. Native code keeps it in the type, took the parameter's, and printed the password. The reverse hid a plain value in one engine and not in the other.

The same question was open in other places where a secret changes hands with no type to say so: the error of `Int(card)`, which quotes the text; a method called on a secret; a `-> secret` function used as a function value; and an interface's `secret` parameter that the method implementing it takes as a plain one.

## Decision

1. **The mark is part of an anonymous record's type.** Two such types are one only when the same fields are `secret`. So a value with a secret field never fits a type where that field is plain, nor the reverse, at any depth: in a list, an optional, a tuple, a type argument, a function's type or an interface's method. It is a compile error that names the field and `reveal`. A literal written where the type is expected takes its marks, as before. Messages show the mark: `(secret password: String)`.
2. **`x with changes`** can't put a secret field of `changes` into a plain field of `x`. Taking a field out of such a record with a pattern gives a secret, as `.password` does.
3. **An error made from a secret is a secret.** The name `catch` gives it is one; `try` and `spawn` can't pass it on; `fail` takes none.
4. **In a method called on a secret, `self` is a secret.** The method may give it back, and the call's result is a secret as before. Where the method lets it go elsewhere, the call is the error: on other values the method is fine. The `drop` of a value in a `secret` field is checked in the same way.
5. **A `-> secret T` function can't be a function value,** as a function type can't say it. A method implementing an interface takes a parameter as `secret` where the interface does.
6. **What the runtime writes by itself shows `<secret>`:** a side of a failed `assert` made from a secret, the result of a `-> secret T` call in the audit log, a `secret` option's value and default in `cli.parse`'s messages, and a `secret` column's cell in a `CsvError`.

## Consequences

- A secret can't become plain by a change of type, and both engines agree, as they compile the same types.
- Code that passed such a record on to a plain type no longer compiles. It writes the field it needs with `reveal`, which `kavach audit` lists.
- A plain record doesn't fit a type with a secret field either, though nothing would leak: one rule, and no hidden conversion of a list's items.
- The standard library's own methods are trusted on a secret, as the built-in ones are.

## Alternatives considered

- **The mark travels with the value.** Native code would carry it in every anonymous record, or copy at each change of type, and a list of such records could hold both kinds. It can also be forgotten in the next feature that rebuilds a value. The compile error can't.
- **Only secret to plain refused.** Plain to secret is safe, but needs a conversion where the two types meet inside a list, a dict or a function's type.
- **Errors with the text left out,** so that `try Int(card)` stays allowed: every built-in error would need to know whether its input was a secret, in both engines.
- **`secret self`,** written on a method that may be called on a secret: more to write, and the compiler already knows.
