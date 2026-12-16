# 2.24 Types made from other types

Three words make a new type from one that exists ([decision 0185](../../decisions/0185-types-made-from-other-types.md); the words, a maintainer, 2026-12-06):

- `without` and `only` keep some of a record's fields, or some of a union's members or variants.
- `partial` makes every field of a record one that may be left out, for changes sent to update a record.

They are TypeScript's `Omit`, `Pick`, `Exclude`, `Extract` and `Partial`. The new type stays in step with the one it is made from: add a field to `User`, and `User without password` has it too.

```kavach
type User {
    id: Int
    name: String
    email: String
    nick?: String
    secret password: String
}

type PublicUser = User without password        // (id: Int, name: String, email: String, nick?: String)
type Login = User only email, password         // (email: String, secret password: String)

fn public(u: User) -> PublicUser {
    u.without(password)
}
```

The words are written in type positions and worked out when compiling. A type made this way costs nothing while the program runs.

## Fields of a record

`R without a, b` is `R` with every field except `a` and `b`. `R only a, b` is `R` with only `a` and `b`.

- **What `R` may be:** a declared record (2.4), with its type arguments when it is generic (`Pair<Int, String> without right`); an anonymous record or its alias (2.14); or a type made by these words. Any other type, such as a `Frozen<T>` (2.20), an optional or a type parameter, is a compile error.
- **Each name must be a field of `R`.** A name it doesn't have is a compile error that lists the fields it has, as a misspelled field is. So is a name written twice, and a `without` that leaves no field.
- **The result is an anonymous record** (2.14). It matches structurally: `User only id, name` is the same type as `(id: Int, name: String)` written out. Each kept field has its type, and stays one that may be left out when it was one (`nick?: String`, 2.4).
- **Nothing else comes with it:** no methods, no `invariant`s, no interfaces. **Default values stay** (a maintainer, 2026-12-06): a kept field with a default (`age: Int = 0`) may be left out when a value of the shape is built, as for a `User`. This, like a `secret` field, is an exception to 2.14, where anonymous records have no defaults.
- **JSON names stay** (2.12, *JSON names*): a field named `userId` in JSON keeps that name, or all of its names, and such a type isn't the same as `(user_id: Int)` written out, which has no other names. A literal fits both.
- **A `secret` field stays secret** (2.11), a mark that comes along. It still prints as `<secret>`, and the secret rules (8.7) hold for it. A field left out with `without` is gone: it isn't in the value at all, a stronger promise than `secret`. The mark is part of the type ([decision 0292](../../decisions/0292-a-secret-field-is-part-of-the-type.md), for a maintainer's review): `User only password` and the written-out `(password: String)` are two types, and neither fits where the other is expected. Messages show the mark, `(secret password: String)`, which can't be written in a type.

```kavach
type Login = User only email, password
const l: Login = (email: "anna@example.com", password: "s3cret")
print(l)                         // (email: "anna@example.com", password: <secret>)
type Short = User without phone  // compile error: `User` has no field `phone`; its fields are `id`, `name`, `email`, `nick`, `password`
```

- **In generic code**, the fields of `R` must be known where the form is written. Their types may hold type parameters: inside `fn f<T>(p: Pair<T, Int>)`, `Pair<T, Int> without right` is `(left: T)`. `T without name`, on a type parameter, is a compile error, as an inline union's member can't be a type parameter (2.6).

## Making such a value

`u.without(a, b)` and `u.only(a, b)` give the record value with those fields left out or kept. The arguments are field names, not expressions, and they are checked as for the type forms.

```kavach
const anna = User(id: 1, name: "Anna", email: "anna@example.com", password: "s3cret")
const shown = anna.without(password)      // a `User without password`
print(shown)                              // (id: 1, name: "Anna", email: "anna@example.com", nick: none)
const ids = anna.only(id)                 // (id: 1)
```

- They work on every record value, declared or anonymous. The kept fields are copies (6.1).
- **A frozen value** (2.20) gives a value that isn't frozen, as `with` does.
- A method the type declares itself named `without` or `only` is used instead, as for the names in 2.6.
- A literal works too, where the type is written: `const s: User only id, name = (id: 1, name: "Anna")`.
- **A whole record doesn't fit on its own** (a maintainer, 2026-12-06). A `User` given where a `User without password` is expected is a compile error whose help line names `u.without(password)`. So the place where a field is dropped is always written in the code.

## Members of a union

`U without A, B` is the union `U` with every member except `A` and `B`. `U only A, B` keeps only `A` and `B`. For an inline union (2.6) the names are its member types; for a union declared with variants, they are its variants' names.

```kavach
type Item = String | Int | Bool

const a: Item without Bool = 5                     // a `String | Int`
const b: (String | Int | Bool) only String = "hi"  // one member left: a `String`
```

- **What `U` may be:** an inline union written in parentheses, a declared union, an alias of either, or a type made by these words. `without` and `only` take the one type right before them, so `String | Int without Int` is `String | (Int without Int)`, a compile error: write `(String | Int) without Int`.
- **Each name must be a member of `U`**, as written or under another name for the same type. Otherwise it is a compile error that lists the members, and so is a name written twice. None left is a compile error too.
- **It fits where `U` is expected**, as a union with fewer members fits one with more (2.6).
- **An optional union** can't come before these words: `Item? without Bool` and `(String | Int | none) without Int` are compile errors whose help line says to make the result optional instead, `(Item without Bool)?`.

**An inline union's result** is the inline union of the members kept. One member left is that type itself.

### Variants of a declared union

**A declared union's result** (a maintainer, 2026-12-06) holds the same values as `U`, but only of the variants kept. Its variants are still `U`'s: values are written `DbError.Conflict(key: k)`, and a value of it is a `DbError` whose variant is one of those kept.

```kavach
type DbError = NotFound(key: String) | Conflict(key: String) | Down(reason: String)

fn load_settings(id: Int) -> Settings ! DbError uses Db { … }

fn settings_or_default(id: Int) -> Settings ! DbError without NotFound uses Db {
    match load_settings(id) {
        ok(s) => s,
        err(DbError.NotFound(_)) => default_settings(),
        err(other) => fail other,         // `other` is a `DbError without NotFound`
    }
}
```

- **Messages** call it as written, then list its variants: `` `DbError without NotFound`, that is `DbError.Conflict | DbError.Down` ``. `DbError only NotFound` is a type of one variant, still a `DbError`.
- **Fitting:** it fits where `DbError` is expected, and where another form of `DbError` with more variants is. A `DbError` fits where the smaller type is expected only when its variant is known while compiling: a variant written out (`fail DbError.Conflict(key: k)`), or a name narrowed by `match` or `is` (below). Anything else, such as a `try` of a call that fails with a whole `DbError`, is a compile error whose help line says to handle the variants left out first.
- **`match`** on it covers only the variants it has. An arm for a variant left out is a compile error: it could never match.
- **Narrowing:** in a `match` on a declared union, or on its form, a name arm (`other =>`, `err(other)`) after arms that take every value of some variants (no guard, and only names or `_` inside) holds the union without those variants. After `if x is DbError.NotFound { … }`, `else` holds `DbError without NotFound`, as `else` narrows an inline union (2.15), and the `if` branch holds `DbError only NotFound` (for a maintainer's review). A name narrowed this way shows in messages as the union without the variants taken, `DbError without NotFound`, however the arms were written (for a maintainer's review).
- **What it has:** a value of it is a `DbError`, so it has `DbError`'s methods, `name()` and `value()` too (2.6), and it prints, compares and hashes as a `DbError`. `DbError.all()`, `parse` and `from` stay on the union itself.
- **JSON** writes it as a `DbError` (2.12). Decoding reads it as a `DbError`, and a variant left out is a `Mismatch` at its path, expecting "a variant of `DbError without NotFound`", wherever the form is in the type read: the type itself, a field's type, a list's items. Its schema lists only the kept variants.

## Every field optional: `partial`

`partial R` is `R` with every field one that may be left out. Reading a field gives `T?`: `none` when it is left out. A field that is already optional stays `T?`, as optionals don't nest (2.7).

```kavach
type Changes = partial User without id, password   // name, email and nick, each may be left out

const c: Changes = (email: "anna@new.eu")   // `name` and `nick` are left out
print(c.name ?? "unchanged")                // unchanged
```

- `R` may be what it may be for `without` and `only` on a record. A `secret` field stays secret.
- `partial` takes the one type right after it. The words read left to right, so `partial User without id` is `(partial User) without id`, which is the same type as `partial (User without id)`.
- **A literal may leave fields out** where a `partial` type is written, as `c` above. A record value of type `R` doesn't fit on its own, as for `without`.
- A `partial` type is an anonymous record that also knows which fields were given (below). Two `partial` types with the same fields are the same type, and messages show them as written: `partial User without id, password`. An anonymous record written with `?:` fields (2.14) is not a `partial`.

### Given, left out, or cleared

Each field of a `partial` value is in one of three states (a maintainer, 2026-12-06), as in JSON Merge Patch (RFC 7396):

| State | Made by | `x with changes` |
|---|---|---|
| Left out | Not written in the literal, not in the JSON | Keeps `x`'s value |
| Given a value | `(nick: "anna")`, `changes with { nick: "anna" }`, `changes.nick = "anna"`, a value in the JSON | Sets that value |
| Cleared | `(nick: none)`, `changes with { nick: none }`, `changes.nick = none`, `null` in the JSON | Sets `none` |

- **A field is given a value of `R`'s field type:** `name` takes a `String`, and `nick`, a `String?`, also takes `none`, which clears it. So only a field that is optional in `R` can be cleared: `(name: none)` is a compile error, as `User`'s `name` is a `String`.
- **Reading** `changes.nick` gives a `String?`: `none` when it is left out or cleared. `changes.has(nick)` gives `true` when the field was given a value or cleared, and `false` when it was left out. A method the type declares itself named `has` is used instead.
- **Giving a field only when an optional holds a value** takes an `if let` (a maintainer, 2026-12-06): `(nick: n)` with `n: String?` clears `nick` when `n` is `none`, so to leave it out instead, write `if let v = n { changes.nick = v }`. There is no shorthand.
- **`()` leaves every field out**, where a `partial` type is wanted: `let c: Changes = ()`, then `c.has(name)` is `false`, and fields are given one by one (`c.nick = "ash"`). Elsewhere `()` stays nothing (2.3). It prints `()` and is written to JSON as `{}`.
- **Printing** leaves out the fields left out: `print(c)` prints `(email: "anna@new.eu")`, and a cleared field prints `nick: none`. `==` compares the states too: `(nick: none)` is not equal to `()`.
- **`changes.without(a)` and `changes.only(a)`** give a `partial` of the fields kept, in the states they were in.

### Applying changes with `with`

`x with changes`, where `changes` is a `partial` value, gives a copy of `x` with each field that `changes` gave a value or cleared. A field left out keeps the value it has in `x`.

```kavach
fn update(u: User, changes: (partial User without id, password)) -> User {
    u with changes
}

const anna = User(id: 1, name: "Anna", email: "anna@example.com", nick: "ash", password: "s3cret")
const moved = update(anna, (email: "anna@new.eu", nick: none))
print(moved.email)                // anna@new.eu
print(moved.nick)                 // none: cleared
print(moved.name)                 // Anna: left out of the changes
```

- Every field of `changes` must be a field of `x`, of the same type. Otherwise it is a compile error that names the field. So is a field that is `secret` in `changes` and not in `x` (8.7).
- The result has `x`'s own type, so it is checked as `with { … }` checks a record (2.4): the type's invariants are checked again (7.3), and a frozen `x` gives a value that isn't frozen (2.20).

## Where they are written

A type made by these words goes anywhere a type goes: a `const` or `let`, a parameter, a result, a field, the error type after `!`, a type argument (`json.decode<partial User>(text)`), an alias, and inside other types (`[User without password]`).

- **Where a `,` could end the type**, in a parameter list, type arguments, a tuple or an anonymous record type, a form that names two or more puts the whole type in parentheses, as `uses (Net, Db)` does (3.4): `fn f(u: (User without email, password), n: Int)`.
- **An optional** of such a type is written in parentheses, as an optional function type is (2.7): `(User without password)?`. Without them, `password?` would read as a name.
- **Messages** show the type as it was written, then the fields or members it gives: `` `User only id, name`, that is `(id: Int, name: String)` ``.
- **TypeScript's names** (`Omit`, `Pick`, `Partial`, `Exclude`, `Extract`) are not Kavach types. Writing one, when the program declares no type of that name, is a compile error whose help line shows the Kavach form: `` help: write `User without password` ``.

## JSON

The results of `without` and `only` on records and inline unions are anonymous records and inline unions, so JSON writes and reads them as it does those (2.12). Declared unions are above.

- **Fields the type doesn't have are skipped,** as always (2.12). So `json.decode<User without password>` of an object that holds a `password` gives a value without it: the field can't be smuggled in. With `unknown: JsonUnknown.Refuse` it is a problem at that path.
- **Decoding a `partial`** follows JSON Merge Patch: a missing field is left out, a value is given, and `null` clears the field. A `null` for a field that can't be cleared is a `Mismatch` at its path, expecting the field's type.
- **Writing a `partial`** leaves out the fields left out and writes a cleared field as `null`, so it reads back the same.
- **The schema** (`json.schema<T>()`) has only the kept fields, and lists no `partial` field under `"required"`. A `partial` field allows `null` only when it can be cleared.

```kavach
use std.json

const c = try json.decode<Changes>(`\{"email": "anna@new.eu", "nick": null}`)
print(c.has(name))                // false: left out
print(c.has(nick))                // true: cleared
print(json.stringify(c))          // {"email":"anna@new.eu","nick":null}
```

## Open questions

- **More forms, if a program needs them:** every field required (TypeScript's `Required`), a function's result and parameter types (`ReturnType`, `Parameters`, such as `result of f`), and the type inside a `Task<T>` or a `T?` (`Awaited`, `NonNullable`). Decision 0185 says why they wait.
