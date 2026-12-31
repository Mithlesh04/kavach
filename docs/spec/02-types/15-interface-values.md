# 2.15 Interface values

An interface name is also a type for values ([decision 0029](../../decisions/0029-interface-values.md)). A value of any type that implements the interface fits, and a method call on it finds the concrete type's method at run time:

```kavach
fn announce(sink: Describe) {
    print(sink.describe())
}

fn main() {
    announce(User(name: "Anna"))
    announce(Rect(width: 2, height: 3))
    const all: [Describe] = [User(name: "Liam"), Rect(width: 1, height: 1)]
    for d in all {
        print(d.describe())
    }
}
```

- Only the interface's methods exist on the value. To use it as the concrete type, check it with `is`, below. A closed set of types that must all be covered is a union (2.6).
- Generics are the fast path: `fn show<T: Describe>(x: T)` compiles once per type with the call inlined (2.9). An interface value pays one indirection per call, and is for holding different types together.
- Printing an interface value prints the concrete value. Two interface values are equal when they hold the same concrete type with equal values.
- A method that can fail (`fn read(self) -> Int ! ReadError`) fails the same way through an interface value: the call takes `try` or `catch`, as a direct call does (chapter 5).
- A generic interface is a value type with its type arguments: a `Getter<Int>` holds any type that implements `Getter<Int>`, and its `get` gives an `Int`. A type that implements `Getter<String>` doesn't fit there.
- An interface takes the arguments it declares and no others, as a type does (2.9): `Describe<3>`, `Describe<Int>` and a `Getter` without its type argument are compile errors (`arguments`, 13.6), in a bound and after `type Name:` too.

**Checking a value's type: `is`** ([decision 0149](../../decisions/0149-is-checks-a-type.md)). `x is T` gives a `Bool`: whether `x` holds a `T`, for an interface value, an inline union (2.6), a declared union's variant or an `Unknown` (2.23). Inside `if x is T { … }`, and in the rest of a condition joined by `and`, `x` is a `T`:

```kavach
fn area(s: Describe) -> Float {
    if s is Circle {
        return 3.14 * s.radius * s.radius      // `s` is a `Circle` here
    }
    0.0
}

const a: String | Int = load()
if a is String { print(a.upper()) } else { print(a + 1) }   // else: an `Int`
print(reflect.type_of(a) == String)                         // a type name compared with a `Type` (14.32)
print(shape is Shape.Circle)                                 // a declared union's variant
```

- Narrowing holds for a name the block doesn't assign to. For an inline union, `else` narrows to the members left.
- A generic type's arguments are part of the check: a `Slot<String>` is not a `Slot<Int>`, even when its fields don't show their types (an empty list, `none`, a function or an interface value): the arguments are the ones the value was made with. Inside a generic function, `s is Slot<T>` checks the call's `T`:

```kavach
const hooks: [Hook] = [Slot(value: "a"), Slot(value: 7)]
for h in hooks {
    if h is Slot<Int> { print(h.value + 1) }   // 8: only the `Slot<Int>` passes
}
```
- A check the compiler can already answer is a warning: `b is Name` where `b` is a `Name` is always true. The warning names the value checked: `` `n` is an `Int`, so this is always true ``. So is a variant of another union: `n is Shape.Circle`. Where the value may hold a `Shape`, an `Int | Shape` or an interface value, ask `x is Shape` first: a variant alone is a compile error.
- `is` is a keyword only between a value and a type (1.6).
- `T` has no number of its own: `x is List<Int, len: 2>` and `x is Tensor<Float, dims: 2>` are compile errors, as `is` checks a type, not how much a value holds. Write `x is [Int]`, then `try List<Int, len: 2>(x)` (2.9). An `Unknown` (2.23) knows its value's whole type, and a union may have such a member (`Bytes<len: 2> | Int`), so there it may.
- On an optional that is not an inline union's, `x is T` is a compile error that says to compare with `none` (2.7), as the check could mean either (for a maintainer's review).
- **In a `match`** (a maintainer, 2026-12-06): an arm `c: Circle =>` takes an interface value that holds a `Circle`, as `is` checks it, with `c` the `Circle`. Any type may implement the interface, so the `match` needs a `_ =>` arm too. A type that doesn't implement the interface is a compile error, as the arm could never match:

```kavach
fn area(s: Describe) -> Float {
    match s {
        c: Circle => 3.14 * c.radius * c.radius,
        q: Square => q.side * q.side,
        _ => 0.0,
    }
}
```
