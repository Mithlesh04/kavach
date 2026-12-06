# 14.32 std.reflect

What a type or a module offers, for tools, plugins and libraries that adapt to the code they are given. One word for it everywhere: a type's or a module's **members**. Everything here is known while compiling, so it costs nothing to work out at run time.

```kavach
use std.math
use std.reflect.{MemberOrigin}

type Order {
    pub id: Int
    pub total: Float
}

extend String {
    fn shout(self) -> String { self.upper() + "!" }
}

fn main() {
    for m in Order.members() {
        print(`{m.kind} {m.name}: {m.result}`)   // Field id: Int, Field total: Float
    }
    for m in String.members() {
        if m.origin != MemberOrigin.BuiltIn {
            print(`{m.name}: {m.origin}`)         // shout: Extended(module: "main")
        }
    }
    print("hi".has_member("shout"))               // true
    print(math.members().map(m => m.name))        // ["acos", "acosh", …, "gcd", …]
}
```

| Call | Gives |
|---|---|
| `T.members() -> [Member]` | Every field and method of type `T`: built in, declared in its body, or added by an `extend`, sorted by name. `T` is a type's name: `String`, `Int`, `Order`, and `List`, `Dict`, `Set` and `Ring` for collections. A collection's include those only some items allow: `List.members()` has `join`, for lists of text, and `sort`, `min` and `max`, for items with an order |
| `m.members() -> [Member]` | What module `m` offers to the code that uses it: its `pub` functions, types and constants, and for a standard library module the functions the compiler provides, sorted by name |
| `x.has_member(name) -> Bool` | Whether `x`'s type has a field or method `name`; `name` is a text literal. For an interface value (2.15), whether the interface has it |
| `reflect.type_of(x) -> Type` | `x`'s type, as Go's `reflect.TypeOf` gives it (a maintainer chose this shape 2026-11-27): `t.kind` is what kind of data it is, a value of the enum `reflect.Kind` for checks and `match`, and `t.name` the whole type as code writes it, `[Int]`, `{String: Float}`, `String?`, `Order`. A `Type` prints as its name, and compares with a type name: `reflect.type_of(a) == Order` (2.15). Known while compiling, except for a value whose type is only known when the program runs: an interface value (2.15), an inline union (2.6) or an `Unknown` (2.23) gives the type of what it holds, `type_of(shape).name` giving `Circle`. Inside generic code, a value whose type has a type parameter gives the type the running call gave it, as Go's `reflect.TypeOf` and Rust's `type_name::<T>()` do (a maintainer, 2026-12-06): in `fn show<T>(x: T)`, `show(NetId(3))` gives `NetId` and `show(5)` gives `Int` |

`reflect.Kind` has one variant per built-in type, `String`, `Char`, `Bool`, `Int`, `Int8` to `Int64`, `UInt8` to `UInt64`, `Float`, `Float32`, `Decimal`, `BigInt`, `Bytes`, `Json`; one per collection, `List`, `Dict`, `Set`, `Ring`, `Tuple`, `Tensor`; and `Record`, `Union`, `Enum`, `Optional`, `Function`, `Interface`, `Shared`, `Task`, `Channel` for the rest. A wider whole number (`Int<bits: 128>`) is `Int`, and a range number its base type. JavaScript's `typeof` gives loose text (`[]` and `null` are both `"object"`); a `Kind` is checked by the compiler, and `t.name` keeps the item types Python and Java lose:

```kavach
const t = reflect.type_of([2, 3, 4])
print(t)                 // [Int]
print(t.kind)            // List
match reflect.type_of(x).kind {
    Kind.String => print("text"),
    Kind.BigInt => print("a big number"),
    _ => print("something else"),
}

fn show<T>(x: T) -> String { `{reflect.type_of(x)}` }
print(show(NetId(3)))    // NetId, the type this call gave `T` (2.21)
print(show([5]))         // [Int]
```

The program needs no `use std.reflect` for `members` and `has_member`; it does for `reflect.type_of`, a function of the module, and to name the types below, as `MemberOrigin` above.

```kavach
pub type Member {
    pub name: String
    pub kind: MemberKind
    pub params: [Param]       // a method's or function's, without `self`
    pub result: String        // what it gives ("Nothing" for none), a field's or constant's type, or a type's name
    pub origin: MemberOrigin
}

pub type MemberKind = Method | Field | Function | Type | Constant

pub type Param {
    pub name: String
    pub type_name: String     // as written: `[Int]`, `String?`
}

pub type MemberOrigin = BuiltIn | Declared | Extended(module: String)

pub type Type: Display {
    pub kind: Kind
    pub name: String          // as code writes it: `[Int]`, `String?`, `Order`
}
```

- Types are written as in code: `[Int]`, `String?`, `fn(Int) -> Bool`. A built-in method's parameters are named `a`, `b`, … in order, as the compiler knows only their types.
- A generic type's members show its parameters' names: `Box<T>`'s `get` gives `T`. For a collection, `T` is the item type, and `K`, `V` a dict's key and value.
- Members that aren't `pub` are listed only inside their own package (10.1), where they can be used.
- A module's members are those it declares `pub` (10.1). A standard library module also has the functions the compiler provides, from the built-in catalog ([decision 0168](../../decisions/0168-one-built-in-catalog.md)), with origin `BuiltIn`: `math.members()` lists `gcd`, written in Kavach, and `sin(x: F) -> F`. A capital letter there is a type the call settles, as the catalog writes it: `F` is `Float` or `Float32`, `N` any number type (`math.abs(x: N) -> N`), and `T` any type (`json.of(value: T) -> Json`). A result of nothing, even one that can fail, is `Nothing`.
- The functions only the standard library may call (14.1), which its Kavach code is built on, aren't members: `fs.members()` lists `info` but not `stat`, and `cli.members()` lists `on_stop` but not `stop_hold`.

## Open questions

- The standard library functions the compiler types outside the built-in catalog (`json.decode<T>`, whose result is the type it is given, `net.connect`, `crypto.sha256`, whose result's length is in its type, and every function of `process` and the other modules the catalog doesn't hold yet) and its constants (`math.pi`) in `m.members()`.
- `has_member` on an interface value asking the value's own type, at run time, rather than the interface.
- A member's documentation comment and examples in `Member`, for tools.
