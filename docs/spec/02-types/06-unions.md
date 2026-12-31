# 2.6 Unions

A union is a value that is exactly one of several variants.

```kavach
type Status = Pending | Paid | Refunded

type Shape = Circle(radius: Float) | Rect(width: Float, height: Float)

const s = Shape.Circle(radius: 2.0)
```

- A union may run over lines, with the `|` at the start or at the end of each line. With `|` at the start, one may stand before the first variant too. Comments may stand between the variants; a doc comment (`///`) before a variant is for people who read the code, and isn't in the type's JSON schema (2.12), so `ask` doesn't send it (8.4).

  ```kavach
  type BankError =
      | NoMoney
      | Closed(until: String)    // a holiday
      | Denied(reason: String)
  ```

- Variants may carry named fields. Like record fields (2.4), they may have defaults, which may be left out: `Circle(radius: Float = 1.0)`, then `Shape.Circle()`. A field may be marked `secret` (2.11): `Card(secret number: String)`.
- A variant is always written with its union's name, as a value and in a `match` case alike: `Status.Paid`, `Shape.Circle(radius: 2.0)`, `FsError.NotFound(path)` ([decision 0070](../../decisions/0070-variants-are-written-with-their-type.md)). So what a name means never depends on which other unions exist. A bare variant name is a compile error that says what to write, and `kavach fix` rewrites it:

  ```kavach
  const chosen = Status.parse("Paid") ?? Pending   // error: write `Status.Pending`
  ```

- A variant with fields can't stand without them: `Shape.Circle` alone is a compile error that says to write `Shape.Circle(…)`, with `()` when every field has a default.
- A name the union has no variant of is a compile error, as a value and in a `match` case alike: `Shape.Triangle(side: 1.0)` and `Status.Late` are `unknown-name` (13.6). A variant of another union where this one is expected is a `type-mismatch`, in a `match` case too: matching a `Shape` against `Status.Paid` is one error, not also an arm that could never match (2.24).
- A variant is not a type: `fn area(c: Shape.Circle)` is a compile error that says to write `Shape only Circle` (2.24). Only `is` and a `match` case test for a variant by its name (2.15, 4.3).
- A variant may have the name of a built-in type, such as `List` or `Error`: `Kind.List` is the variant, and `List` stays the built-in type.
- Unions are inspected with `match` (chapter 4), which must cover every variant.
- A union may have one variant: `type Id = Id(value: Int)`.
- A variant may hold its own union directly, so a tree needs no wrapper:

  ```kavach
  type Expr = Num(value: Int) | Add(left: Expr, right: Expr)
  const e = Expr.Add(left: Expr.Num(value: 1), right: Expr.Num(value: 2))
  ```

**Enums.** A union whose variants carry no fields is an enum:

```kavach
type Status = Pending | Paid | Refunded

for s in Status.all() {
    print(s.name())                       // Pending, Paid, Refunded
}
const chosen = Status.parse("Paid") ?? Status.Pending
```

- `Status.all()` gives every variant, in the order they are written.
- `s.name()` gives the variant's name as text (`"Paid"`). It works on any union value.
- `Status.parse(text)` gives the variant with that name, or `none`.

Each variant of an enum may carry a **value**: a whole number, for wire formats, files and C, or a text, for the names other systems use, which often aren't names a variant can have:

```kavach
type Code = Ok = 200 | NotFound = 404 | Failed = 500

print(Code.NotFound.value())              // 404
const c = Code.from(500) ?? Code.Failed
```

```kavach
type Method = Get = "GET" | Post = "POST" | Put = "PUT" | Delete = "DELETE"
type Country = Spain = "ES" | UnitedStates = "US" | UnitedKingdom = "GB"
type Currency = Pound = "GBP" | Dollar = "USD" | Euro = "EUR"
type Mime = Json = "application/json" | Html = "text/html"

print(Method.Post.value())                // POST
const home = Country.from("GB") ?? Country.Spain
print(home)                               // UnitedKingdom
```

- `c.value()` gives its value: an `Int` for numbers, a `String` for text. `Code.from(value)` gives the variant with that value, or `none`.
- Past `value()` and `from`, the value changes only JSON, which writes and reads it instead of the name (2.12). A variant still prints as its name, `home.name()` is `"UnitedKingdom"`, `Country.parse(text)` reads a name, and `match` works as on any enum.
- Either every variant has a value or none does, no two have the same one, and one type's values are all numbers or all text.
- A text value is written in quotes, exactly as it is: spaces, dots, any script (`Japanese = "日本語"`), and empty text too. Text with a `"` in it is written in backticks with nothing filled in: `` Inch = `"` ``. A value is fixed when compiling, so a `{…}` to fill in is a compile error.
- A variant's name is one name, with no dots or spaces; the text other systems use goes in the value. `type Country = Spain | U.S` is a compile error that says to write `US = "U.S"`, and so is a variant written as text, as TypeScript writes a union, `type Lang = "en" | "fr"`, which says to write `En = "en"`.
- A function or method the type declares itself with one of these names (`all`, `name`, `parse`, `value`, `from`) is used instead.

**Inline unions** (a maintainer, 2026-11-27). A value that is one of a few types needs no declaration: write the types joined by `|` wherever a type goes. A value of any of them fits as it is, with no wrapping, as anonymous records (2.14) need no `type` either:

```kavach
const a: [String | Int] = ["2", "3", 2]
print(a)                                    // ["2", "3", 2]

for x in a {
    match x {
        s: String => print(`text {s}`),
        n: Int => print(`number {n + 1}`),
    }
}

type Item = String | Int                    // a name for it, once it's shared
```

- **Members** are types, at least two, each different; their order doesn't matter, so `String | Int` and `Int | String` are one type. A member that is itself an inline union is flattened.
- **Any type can be a member:** text, every number type (`Int`, `Float`, `Int32`, `Decimal`, `Int<bits: 8>` …), `Bool`, `Char`, `Bytes`, lists, dicts, sets, tuples, records (named or anonymous), declared unions and enums, `Json`, and functions:

  ```kavach
  const settings: {String: String | Int | Bool} = {"name": "shop", "port": 8080, "debug": false}
  const cell: [Int] | {String: Int} | Json = json.parse(text)
  ```

- **No value:** `none` may be a member, meaning the whole is optional: `String | Int | none` is `(String | Int)?`, written either way, and is used with `match` or `??` as any optional is (2.7). JavaScript's `null` and `undefined` are both `none` here.
- **Which member a value is** is fixed where it fits, from its type when compiling, and kept with it, so `match` never has to guess: in `[Int] | [String]`, a list made as `[1]` is the `[Int]` one. A value whose member can't be told, such as `[]` for `[Int] | [String]`, is a compile error that asks for its type: give the value one first, as `const none_yet: [Int] = []`.
- **Fitting:** a value of a member type fits where the inline union is expected, and an inline union fits where one with more members is expected: `String | Int` fits `String | Int | Bool`. A number literal takes its own default type, so `2` is an `Int` there, and `Int | Float` takes `2` as an `Int` and `2.0` as a `Float`. Text of one character is a `String` there in the same way: `String | Char` takes `"h"` as a `String` and `'h'` as a `Char`. A union with `Char` and no `String`, as `Char | Int`, takes only `'h'` (2.1). A collection of a member type is not a collection of the union: `[String]` doesn't fit `[String | Int]`, while a list literal written where one is expected does, item by item (for a maintainer's review). The branches of an `if` or `match` that give different members need the union written where the value goes, as `const a: String | Int = if …`. Without it, branches that give different types are a compile error whose help line says to write the union: `` help: if either is meant, write the union where the value goes: `const v: String | Int = …` ``.
- **A member may have a limit of its own** (2.2, 2.9): `String<max: 3> | Int` takes text of at most 3 bytes, a literal checked while compiling and other text while running, as a plain `String<max: 3>` does. A `[Int]` doesn't fit `[Int]<max: 2> | String`: make the limited list first, with `try`. A value doesn't show its limit, so one union can't have `[Int]<max: 2>` and `[Int]` both.
- **Mixed literals:** a list or dict literal whose values have different types, with no type written, is an error whose help line writes the type that holds them all, as `let xs = ["a", 2]` gets `` help: to hold both, write the type: `let xs: [String | Int] = …` ``. More than three types, or a collection among them, get `[Json]` where every value can go in one, else `[Unknown]` (2.23); numbers of different types get none, as one is nearly always a slip.
- **Using one:** `match` on its type, with a name for each member, `s: String =>`, covering every member (4.3); `_: Int =>` takes a member without a name. Or check one member with `is`, which narrows (2.15): `if x is String { x.upper() }`. No other method can be called on it directly: the error's help line shows the check, `` help: check which member it holds first, with `is` or `match`: `if x is String { x.upper() }` ``. `print`, interpolation and `==` (same member type and equal values) work.
- **Several members at once** (a maintainer, 2026-12-06): an arm or an `is` may take more than one member, joined by `|`. The name is then the smaller union, and `else` narrows to the members left:

  ```kavach
  fn show(x: Int | String | Bool) {
      match x {
          v: Int | String => print(`not a bool: {v}`),   // `v` is an `Int | String`
          b: Bool => print(`bool {b}`),
      }
      if x is Int | Bool { print("number or bool") }
  }
  ```

- **Keys** (a maintainer, 2026-12-06): an inline union may be a dict's key or a set's item, as any value may (2.2). Keys compare as `==` does, so the same value as two members is two keys: `1` as an `Int` and `1.0` as a `Float`.

  ```kavach
  const ids: {String | Int: String} = {"a": "first", 2: "second"}
  const k: String | Int = 2
  print(ids[k] ?? "-")                        // second
  ```

- **Not members** (a maintainer, 2026-12-06): a type parameter (`fn f<T>(x: T | Int)`) is a compile error, as a value's member must be known when compiling; and so is an inline union that holds itself through an alias, `type Tree = Int | [Tree]`. Each error's help line says to declare a union with variants, as `type Tree = Leaf(value: Int) | Node(items: [Tree])`.
- **JSON** writes the value as it is (`none` as `null`). `json.decode` takes the first member, in the order written, that the JSON fits with no field left over; when there is none, the first that it fits with the fields it doesn't have skipped (2.12), so `{"id": 1, "name": "Anna"}` as `Id | User` is the `User`. A member that would fit but for a field's own name in place of its JSON name is a problem, not passed over ([2.12](12-json.md#unknown-fields)). A `Json` member takes whatever the others don't, wherever it is written; two members whose JSON looks the same (`Int | Int32`, `[Int] | [Int32]`) are a compile error there. When a program writes one set of members in two orders, the first one written is the order of both (for a maintainer's review).
- **Names:** `type Item = String | Int` is a name for the inline union, as an alias is for an anonymous record (2.14), because every member is a type. When any member is not a type, the line declares variants, as before: `type Kind = List | Other` (for a maintainer's review). A bare name counts as a type when it is a built-in type that needs no type arguments (`List` alone doesn't), a type or interface its module declares or imports by name, or a public type of a standard library module that the file uses. So `use std.fs` and `use std.json` come before `type LoadError = FsError | JsonError`: without them, the line declares two new variants named `FsError` and `JsonError`, with no error there. A member written as only a type can be (`[Int]`, `Int?`, `Box<Int>`, `geo.Point`, `none`) makes the line an inline union whatever the others are.
