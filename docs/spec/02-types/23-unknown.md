# 2.23 Unknown

`Unknown` holds one value of any type. Any value goes in, but nothing can be done with it until `is` or `match` checks its type. It is TypeScript's `unknown`, not its `any` ([decision 0179](../../decisions/0179-the-unknown-type.md)).

```kavach
fn describe(x: Unknown) -> String {
    match x {
        n: Int => `a number; the next is {n + 1}`,
        s: String => `text of {s.len()} characters`,
        _ => `something else: {x}`,
    }
}

fn main() {
    print(describe(41))            // a number; the next is 42
    print(describe("hi"))          // text of 2 characters
    print(describe([true]))        // something else: [true]
}
```

Use it where other code decides a value's type: a cache, an event's payload, a plugin's settings. When the types are a few known ones, an inline union (2.6) says more, and its `match` must cover them all. Data from outside, in JSON's shape, is a `Json` (2.12). Code that works the same way on every type is generic (2.9).

## Putting a value in

Any value fits where an `Unknown` is expected: a typed `const` or `let`, an argument, a field, a returned value, an item of a list or dict literal. Nothing is written for it.

```kavach
const a: Unknown = 2                          // an `Int`, the literal's own type
const items: [Unknown] = [1, "two", [3.0]]
const settings: {String: Unknown} = {"port": 8080, "name": "shop"}
```

- **The value keeps its type**, whole, as it had it when it went in: an `[Int]` with its item type, a `NetId` (2.21), a `Frozen<Order>` (2.20), an `Int?`, a `Box<String>`. An inline union's value and an interface value go in as what they hold, their member or their concrete value, as `reflect.type_of` gives them (14.32).

  ```kavach
  const s: String | Int = 5
  const u: Unknown = s           // an `Int`
  const age: Int? = 30
  const v: Unknown = age         // an `Int?`, even while it holds a number
  ```

- **An optional inline union** keeps its whole type, as any optional does: a `(String | Int)?` stays a `(String | Int)?`, holding a member or `none`.
- **Inside a generic function or a generic type's method**, a value whose type has a type parameter goes in with the type the running call gives it, through calls from other generic code too, as `reflect.type_of` gives it there (14.32).

  ```kavach
  fn keep<T>(x: T) -> Unknown { x }
  fn listed<T>(x: T) -> Unknown { keep([x]) }

  keep(5)                        // an `Int`
  listed(2.5)                    // a `[Float]`
  ```
- **A value with no type yet**, such as `[]` or `none` alone, is a compile error that asks for its type, as for inline unions (2.6). Give it one first: `const empty: [Int] = []`.
- **Never inferred.** `Unknown` is used only where it is written. An `if` whose branches give different types is still a compile error, and `fn pair<T>(a: T, b: T)` called with `1` and `"a"` doesn't make `T` an `Unknown`.
- **Collections.** A collection of another type is not a collection of `Unknown`: an `[Int]` doesn't fit `[Unknown]`, though a whole `[Int]` fits `Unknown` as one value. A list literal written where `[Unknown]` is expected fits, item by item, as for inline unions (2.6).

  ```kavach
  const xs = [1, 2]
  const one: Unknown = xs        // one value: an `[Int]`
  const many: [Unknown] = xs     // compile error: an `[Int]` isn't an `[Unknown]`
  ```

- **It never comes back out on its own.** An `Unknown` doesn't fit where any other type is expected, not even `Json` or an interface. Check its type first.

  ```kavach
  const n: Int = a               // compile error
  // help: check its type first, with `is` or `match`: `if a is Int { … }`
  ```

## What works without a check

| Use | What it does |
|---|---|
| `x is T`, `match` with type arms | Checks the type of the value it holds (below) |
| `x == y`, `x != y` | Equal when both hold the same type and equal values. `y` may be an `Unknown` or any value, which goes in as above |
| `print(x)`, `` `{x}` ``, `String(x)` | The text of the value it holds, as that value prints |
| `reflect.type_of(x)` | The type of the value it holds (14.32) |
| Keeping it | In a variable, a field, a list, a dict or a set, as a key too (below) |
| `json.of(x)`, `json.stringify(x)` | The JSON of the value it holds (below) |

Everything else is a compile error whose help line names `is` and `match`: a field, a method, an index, an operator (`+`, `<`), a call, a `for`, a conversion such as `Int(x)`, and passing it where another type is expected.

```kavach
const u: Unknown = "kavach"
print(u)                         // kavach
print(u == "kavach")             // true
print(u == 7)                    // false: a `String` and an `Int`
print(reflect.type_of(u))        // String
print(u.len())                   // compile error
// help: check its type first, with `is` or `match`: `if u is String { u.len() }`
```

- Equality never converts: an `Unknown` holding `1` is not equal to one holding `1.0`, and one holding `NetId(1)` is not equal to `1`.

## Checking its type

`x is T` and a `match` arm `n: T =>` work as they do on an inline union (2.6, 2.15): inside `if x is T { … }`, and in the arm, the value is a `T`. Several types joined by `|` give that inline union.

```kavach
fn total(x: Unknown) -> Int {
    if x is Int { return x }
    if x is [Int] { return x.sum(n => n) }
    if x is String | Bool { return 0 }      // `x` is a `String | Bool` here
    -1
}
```

- **The check is exact.** `T` is compared with the whole type the value went in with, a generic type's arguments included, as for an interface value (2.15). An `Unknown` made from `[1, 2]` is an `[Int]`, not an `[Int32]`. One made from an `Int?` is an `Int?`, not an `Int`, and a `Frozen<Order>` is not an `Order`.
- **Functions:** a function value's type is the one it went in with, its `!` and `uses` parts included, so a check never lets a function past a `uses` limit its type didn't have (3.4, 8.1).

  ```kavach
  const f: fn() -> Int = () => 1
  const u: Unknown = f
  print(u is fn() -> Int)              // true
  print(u is fn() -> Int uses ())      // false: its type sets no limit
  ```

- **A type parameter:** inside a generic function or a generic type's method, `x is T`, `x is [T]` and an arm `v: T =>` check for the type the running call gives `T`, through calls from other generic code too, as a value going in gets it (above).

  ```kavach
  fn first<T>(items: [Unknown], fallback: T) -> T {
      for item in items {
          if item is T { return item }
      }
      fallback
  }

  const items: [Unknown] = ["Anna", 3]
  first(items, 0)                      // 3
  first(items, "")                     // "Anna"
  ```

- **Names the code can't write can't be checked.** A type private to another module (10.1) can't be named there, so the value stays an `Unknown`. A sealed value (2.20) comes out sealed.
- **`else` doesn't narrow:** the value is still an `Unknown` there. Narrowing holds for a name the block doesn't assign to, as in 2.15.
- **Not yet:** an interface as `T` (`x is Describe`) is a compile error (Open questions). So is a variant (`x is Shape.Circle`): check `x is Shape` first.

**In a `match`**, the arms are type arms, with or without a guard, and a `_ =>` arm is needed, as any type may be inside. Other patterns (`42`, `Status.Paid`, a record pattern) are compile errors on an `Unknown`: take the type with a type arm, then match on the value it gives.

```kavach
match item {                                 // item: Unknown
    n: Int if n > 0 => print(n + 1),
    v: String | Char => print(`text {v}`),
    xs: [Int] => print(xs.sum(n => n)),
    _ => print(`other: {item}`),
}
```

## Keys

A dict's key or a set's item may be an `Unknown`, as an inline union may (2.6). Keys are equal as `==` says, so `1` and `1.0` are two keys.

```kavach
const names: {Unknown: String} = {1: "an Int", "1": "a String", 1.0: "a Float"}
print(names.len())                           // 3
const k: Unknown = 1.0
print(names[k] ?? "-")                       // a Float
```

## Secrets

A secret stays secret inside an `Unknown`. Anything made from a secret is secret (8.7), an `Unknown` too, and so is what a check takes out of it. Printing it, or passing it to a parameter that isn't `secret`, is a compile error, as for the secret itself. A record with a `secret` field prints that field as `<secret>` from inside an `Unknown` too.

```kavach
const u: Unknown = customer.card            // `u` is secret
print(u)                                    // compile error: `u` is secret
if u is String { print(u.len()) }           // compile error: still secret
```

## JSON

`json.of` and `json.stringify` write the value an `Unknown` holds, as they write that value (2.12). Reading has no type to read with, so `json.decode`, `decode_value`, `json.schema`, `ask<T>` (8.4) and `cli.parse<T>` (14.6) of a type that holds an `Unknown` are compile errors. The help line says to use `Json`.

```kavach
const row: {String: Unknown} = {"id": 7, "tags": ["a"]}
print(json.stringify(row))                  // {"id":7,"tags":["a"]}
const back = try json.decode<{String: Unknown}>(text)   // compile error
// help: JSON whose shape isn't known is read as `Json`: `json.decode<{String: Json}>(text)`
```

## Other rules

- **Not a member of an inline union.** It already holds every type, so `Int | Unknown` is a compile error that says to write `Unknown`. `Unknown?`, also written `Unknown | none`, is an optional `Unknown`, as for any type (2.7).
- **No `Unknown` inside an `Unknown`.** An `Unknown` given where one is expected is passed as it is.
- **No interfaces.** `Unknown` implements none, so it doesn't go where an interface value, or a type parameter with a bound (`T: Display`), is expected. A type parameter without a bound takes it: `Box<Unknown>`, `[Unknown]`. `Unknown.members()` is empty (14.32).

## Cost

An `Unknown` carries the type of its value while the program runs, as an inline union's member and an interface value do. That takes a little memory, and the value may be kept in a place of its own, one step away. So a list of `Unknown` is bigger and slower to read than a list of one type. A check compares types: one comparison, or a few more for a generic type's arguments.

## Open questions

- **Interfaces in a check:** `x is Describe`, true when the held type implements `Describe`, giving an interface value (2.15). It needs a table, while the program runs, of which types implement which interfaces.
- **A check whatever the items are:** `x is [_]`, giving an `[Unknown]`, and the same for dicts and generic types.
- **Optionals, for a maintainer's review:** should an `Int?` that holds a number also pass `x is Int`, as TypeScript sees only the value? Today the check is exact, so it doesn't.
- **`x.has_member(name)`** asking the held value's type, while the program runs, rather than `Unknown`, as 14.32 asks for interface values.
