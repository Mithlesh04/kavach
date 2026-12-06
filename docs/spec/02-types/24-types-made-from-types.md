# 2.24 Types made from other types

Three words make a new type from one that exists ([decision 0185](../../decisions/0185-types-made-from-other-types.md)):

- `without` and `only` keep some of a record's fields, or some of an inline union's members.
- `partial` makes every field of a record one that may be left out, for changes sent to update a record.

They are TypeScript's `Omit`, `Pick`, `Exclude`, `Extract` and `Partial`. The new type stays in step with the one it is made from: add a field to `User`, and `User without password` has it too.

```kavach
type User {
    id: Int
    name: String
    email: String
    secret password: String
}

type PublicUser = User without password        // (id: Int, name: String, email: String)
type Login = User only email, password         // (email: String, password: String)

fn public(u: User) -> PublicUser {
    u.without(password)
}
```

The words are written in type positions and worked out when compiling. A type made this way costs nothing while the program runs.

The exact words are for a maintainer's review (Open questions).

## Fields of a record

`R without a, b` is `R` with every field except `a` and `b`. `R only a, b` is `R` with only `a` and `b`.

- **What `R` may be:** a declared record (2.4), with its type arguments when it is generic (`Pair<Int, String> without right`); an anonymous record or its alias (2.14); or a type made by these words. Any other type, such as a union, a `Frozen<T>` (2.20), an optional or a type parameter, is a compile error.
- **Each name must be a field of `R`.** A name it doesn't have is a compile error that lists the fields it has, as a misspelled field is. So is a name written twice, and a `without` that leaves no field.
- **The result is an anonymous record** (2.14). It matches structurally: `User without password` is the same type as `(id: Int, name: String, email: String)` written out. Each kept field has its type, and stays one that may be left out when it was one (`nickname?: String`, 2.4).
- **Nothing else comes with it:** no methods, no `invariant`s, no interfaces, and no default values. A field that had a default (`age: Int = 0`) must be given.
- **A `secret` field stays secret** (2.11), the one mark that comes along. It still prints as `<secret>`, and the secret rules (8.7) hold for it. A field left out with `without` is gone: it isn't in the value at all, a stronger promise than `secret`.

```kavach
type Login = User only email, password
const l: Login = (email: "asha@example.com", password: "s3cret")
print(l)                         // (email: "asha@example.com", password: <secret>)
type Short = User without phone  // compile error: `User` has no field `phone`; its fields are `id`, `name`, `email`, `password`
```

- **In generic code**, the fields of `R` must be known where the form is written. Their types may hold type parameters: inside `fn f<T>(p: Pair<T, Int>)`, `Pair<T, Int> without right` is `(left: T)`. `T without name`, on a type parameter, is a compile error, as an inline union's member can't be a type parameter (2.6).

## Making such a value

`u.without(a, b)` and `u.only(a, b)` give the record value with those fields left out or kept. The arguments are field names, not expressions, and they are checked as for the type forms.

```kavach
const asha = User(id: 1, name: "Asha", email: "asha@example.com", password: "s3cret")
const shown = asha.without(password)      // a `User without password`
print(shown)                              // (id: 1, name: "Asha", email: "asha@example.com")
const ids = asha.only(id)                 // (id: 1)
```

- They work on every record value, declared or anonymous. The kept fields are copies (6.1).
- **A frozen value** (2.20) gives a value that isn't frozen, as `with` does (for a maintainer's review).
- A method the type declares itself named `without` or `only` is used instead, as for the names in 2.6.
- A literal works too, where the type is written: `const s: User only id, name = (id: 1, name: "Asha")`.
- **A whole record doesn't fit on its own.** A `User` given where a `User without password` is expected is a compile error whose help line names `u.without(password)`. So the place where a field is dropped is always written in the code.

## Members of an inline union

`U without A, B` is the inline union `U` (2.6) with every member except `A` and `B`. `U only A, B` keeps only `A` and `B`. The names are types, the members of `U`.

```kavach
type Item = String | Int | Bool

const a: Item without Bool = 5                     // a `String | Int`
const b: (String | Int | Bool) only String = "hi"  // one member left: a `String`
```

- **What `U` may be:** an inline union written in parentheses, its alias, or a type made by these words. `without` and `only` take the one type right before them, so `String | Int without Int` is `String | (Int without Int)`, a compile error: write `(String | Int) without Int`.
- **Each name must be a member of `U`**, as written or under another name for the same type. Otherwise it is a compile error that lists the members, and so is a name written twice.
- **The result** is the inline union of the members kept. One member left is that type itself. None left is a compile error.
- **It fits where `U` is expected**, as a union with fewer members fits one with more (2.6). A `match` on it covers only the members it has.
- **An optional union** can't come before these words: `Item? without Bool` and `(String | Int | none) without Int` are compile errors whose help line says to make the result optional instead, `(Item without Bool)?`.
- **A union declared with variants**, such as `type Status = Pending | Paid | Refunded`, is a compile error for now: its variants belong to the type (Open questions).

The main use is an error type: a function that handles some of its errors and passes on the rest says so, and stays right when the union grows.

```kavach
use std.fs
use std.json

type LoadError = FsError | JsonError

fn read_settings(path: String) -> Settings ! LoadError uses Fs {
    const text = try fs.read_text(path)
    try json.decode<Settings>(text)
}

fn settings_or_default(path: String) -> Settings ! LoadError without FsError uses Fs {
    const text = fs.read_text(path) catch _ => {
        return default_settings()          // a missing or unreadable file: the defaults
    }
    try json.decode<Settings>(text)        // only a `JsonError` is passed on
}
```

## Every field optional: `partial`

`partial R` is `R` with every field one that may be left out: `name?: T` (2.4), so each field's type is `T?`, and `none` when it is left out. A field that is already optional stays `T?`, as optionals don't nest (2.7).

```kavach
type Changes = partial User without id, password   // (name?: String, email?: String)

const c: Changes = (email: "asha@new.in")   // `name` is left out: it is `none`
print(c.name ?? "unchanged")                // unchanged
```

- `R` may be what it may be for `without` and `only`, and the result is an anonymous record in the same way. A `secret` field stays secret.
- `partial` takes the one type right after it. The words read left to right, so `partial User without id` is `(partial User) without id`, which is the same type as `partial (User without id)`.
- **A literal may leave fields out** where a `partial` type is written, as `c` above. A record value of type `R` doesn't fit on its own, as for `without`.

### Applying changes with `with`

`x with changes`, where `changes` is a `partial` value, gives a copy of `x` with each field `changes` holds a value for. A field that is `none` in `changes` keeps the value it has in `x`.

```kavach
fn update(u: User, changes: (partial User without id, password)) -> User {
    u with changes
}

const asha = User(id: 1, name: "Asha", email: "asha@example.com", password: "s3cret")
const moved = update(asha, (email: "asha@new.in"))
print(moved.email)                // asha@new.in
print(moved.name)                 // Asha: not in the changes
```

- Every field of `changes` must be a field of `x`, with `x`'s field type made optional. Otherwise it is a compile error that names the field.
- The result has `x`'s own type, so it is checked as `with { … }` checks a record (2.4): the type's invariants are checked again (7.3), and a frozen `x` gives a value that isn't frozen (2.20).
- **`none` means "keep".** So a field of `x` that is itself optional can be set by `changes`, but not set back to `none` (Open questions).

## Where they are written

A type made by these words goes anywhere a type goes: a `const` or `let`, a parameter, a result, a field, the error type after `!`, a type argument (`json.decode<partial User>(text)`), an alias, and inside other types (`[User without password]`).

- **Where a `,` could end the type**, in a parameter list, type arguments, a tuple or an anonymous record type, a form that names two or more puts the whole type in parentheses, as `uses (Net, Db)` does (3.4): `fn f(u: (User without email, password), n: Int)`.
- **An optional** of such a type is written in parentheses, as an optional function type is (2.7): `(User without password)?`. Without them, `password?` would read as a name.
- **Messages** show the type as it was written, then the fields or members it gives: `` `User without password`, that is `(id: Int, name: String, email: String)` ``.
- **TypeScript's names** (`Omit`, `Pick`, `Partial`, `Exclude`, `Extract`) are not Kavach types. Writing one, when the program declares no type of that name, is a compile error whose help line shows the Kavach form: `` help: write `User without password` ``.

## JSON

The results are anonymous records and inline unions, so JSON writes and reads them as it does those (2.12).

- **Decoding a `partial` type:** a missing field is `none`, and so is a field set to `null`.
- **Fields the type doesn't have are refused,** as always (decision [0096](../../decisions/0096-unknown-fields-are-refused.md)). So `json.decode<User without password>` of an object that holds a `password` is a problem at that path: the field can't be smuggled in.
- **The schema** (`json.schema<T>()`) has only the kept fields, and lists no `partial` field under `"required"`.

```kavach
use std.json

const c = try json.decode<Changes>(`\{"email": "asha@new.in"}`)
print(c.name)                     // none
```

## Open questions

- **The words, for a maintainer's review:** `without`, `only` and `partial`, with `partial` before the type, as `distinct` is (2.21).
- **Unions declared with variants**, such as `DbError without NotFound`, the most wanted form for errors. The variants belong to the type (`DbError.NotFound`), so the smaller type would need to say whose variants it holds, and its values would have to go where a `DbError` is expected. Not decided.
- **Setting an optional field back to `none`** with `x with changes`: `none` in `changes` means "keep". A way to say "clear this field" is needed, perhaps as JSON Merge Patch (RFC 7396) reads `null`, which would make a missing field and a `null` mean different things in a `partial`. Not decided.
- **A record fitting on its own** where a smaller shape is expected, as TypeScript allows: a `User` passed where a `User without password` is expected, dropping the field without `.without(password)`. Not allowed today, so every dropped field is written.
- **Default values** of the fields kept by `without` and `only`, which aren't kept today.
- **More forms, if a program needs them:** every field required (TypeScript's `Required`), a function's result and parameter types (`ReturnType`, `Parameters`, such as `result of f`), and the type inside a `Task<T>` or a `T?` (`Awaited`, `NonNullable`). Decision 0185 says why they wait.
