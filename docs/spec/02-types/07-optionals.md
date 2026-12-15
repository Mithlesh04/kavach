# 2.7 Optionals

There is no `null`. A value that may be missing has an optional type `T?`.

```kavach
fn find_user(id: Int) -> User? { … }

const user = find_user(7)                      // User?
const name = user?.name ?? "guest"             // ?. reads through, ?? gives a default

if let u = find_user(7) {
    print(`Found {u.name}`)                  // u is a User here, not a User?
}
```

- A `T` can be used wherever a `T?` is expected.
- An optional function type goes in parentheses: `(fn() -> Int)?`. Without them, `fn() -> Int?` is a function that gives an `Int?`. One type in parentheses is that type. A named function, a lambda or `none` fits it, and messages show it the same way:

```kavach
fn call(f: (fn() -> Int)?) -> Int {
    if let g = f { g() } else { 0 }
}
print(call(() => 7))     // 7
print(call(none))        // 0
```
- `none` is the missing value.
- Optionals don't nest: a `T??` is a `T?`. So `e?.time`, where the field is `time: Int?`, is an `Int?`, `none` when `e` is `none` or its `time` is.
- `?.` calls a method too: `x?.m(a)` is `none` when `x` is, else `x`'s value's `m(a)`, as an optional. It is `if let v = x { v.m(a) } else { none }`, so the arguments aren't worked out when `x` is `none`. `?.` covers the rest of its chain ([decision 0285](../../decisions/0285-question-dot-covers-its-chain.md)): in `user?.name.upper().len()`, everything after the `?.` runs on the value inside, and the whole is one optional. An index or a slice belongs to the chain too, `order?.lines[0]`, and so does a tuple's field, `pair?.0`. The chain ends at an operator, at `with` and at `.unwrap()`, which read the optional it gives. A chain reads into nested dicts:

```kavach
const deep: {String: {String: Int}} = {"a": {"b": 7}}
print(deep.get("a")?.get("b"))          // 7
print(deep.get("x")?.get("b") ?? 0)     // 0
const word: String? = none
print(word?.upper() ?? "nothing")       // nothing
print(word?.upper().len() ?? 0)         // 0: one `?.`, for the whole chain
```

- On its own line, `x?.m(a)` calls `m` when `x` holds a value and does nothing when it is `none`, as `logger?.say("hi")`. A method that changes its receiver (`push`, `insert`, `pop`, `remove`, `remove_many`, `swap`, `add`) can't be called through `?.`: it would change the copy `v`, not the value inside, so it is a compile error (`wrong-place`, 13.6), also further along the chain (`order?.lines.push(x)`), that says to test first and change the value itself, as `if d.contains_key(k) { d[k].push(x) }` (2.2).
- An `if` or `match` whose one branch is `none` and other a `T` gives a `T?`: `if found { 5 } else { none }` is an `Int?`.
- A list literal's items and a dict literal's values follow the same rule where no type is written ([decision 0278](../../decisions/0278-values-that-meet-in-one-place.md)): a `none` beside `T`s makes each a `T?`. Only `none` joins: values of two different types are an error, as before. It must be the item, the value or the branch itself: a `none` inside one, as in `[[1], [none]]`, needs the type written:

```kavach
const words = ["a", "b", none]          // [String?]
const ages = {"anna": 31, "liam": none} // {String: Int?}
const mixed = ["a", none, 1]            // compile error: expected `String?`, found `Int`
const deep: [[Int?]] = [[1], [none]]    // the type is written
```

- `a ?? b` with a `T` on the right gives a `T`. With a `T?` on the right it gives a `T?`: the first of the two that holds a value, `none` only when both are. So `??` chains, and only a `T` at the end makes the whole a `T`:

```kavach
fn pick(nick: String?, name: String?) -> String? {
    nick ?? name                        // String?: none when both are
}
print(pick(none, "Anna") ?? "guest")    // Anna
print(pick(none, none) ?? "guest")      // guest
```
- `.unwrap()` returns the value or panics. Outside `test` blocks and `example` clauses it gets a warning, as the panic says nothing of why: handle `none` with `if let`, `match` or `?? default`, or say why it can't happen with `?? panic("…")`. On a value the compiler knows is `none`, it is a compile error (1.8).

```kavach
const port = read_port().unwrap()                       // warning: panics on `none`, says nothing of why
const port = read_port() ?? panic("kavach.toml sets a port")  // no warning: the reason is written
```
