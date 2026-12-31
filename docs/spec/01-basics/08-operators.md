# 1.8 Operators

| Group | Operators | Notes |
|---|---|---|
| Arithmetic | `+ - * / % ** @` | `Int / Int` is an `Int` (truncated). Overflow is checked (see 5.6). `a ** b` is `a` to the power `b`, both the same number type, a whole number or a float (which number types go together: 2.1): on `Decimal` it is a compile error that says to multiply instead, also where its numbers are `Decimal`s only because of where they go: `const r: Decimal = 2 ** 10`. For whole numbers it panics when `b` is negative or the result doesn't fit. `+` also joins two `String`s, two `Bytes` (2.13), and two lists of the same type (2.2). A program's own types get operators through interfaces (2.16). `a @ b` is the matrix product (14.33), for a type with `MatMul`. Unary `-` on an unsigned type (`UInt8`, `UInt`…) is a compile error |
| Comparison | `== != < <= > >=` | `===` and `!==` are compile errors (`not-kavach`) that say to write `==` and `!=` |
| Logic | `and or not` | Words, not symbols, for readability: `!ready`, `&&` and `\|\|` are compile errors that say which word to write. `and` and `or` short-circuit: the right side is worked out only when the left one doesn't decide |
| Bits | `& \| ^ << >> ~` | Integers only. `a << n` panics when the result doesn't fit (5.6); both shifts panic when `n` is negative or not less than the type's width in bits. `>>` keeps the sign. The shift amount `n` is always an `Int`, whatever the type of `a`: `bits << n` with `bits: UInt8` and `n: Int`. A `gpu fn` has no `Int` (15.1), so there `n` has `a`'s type |
| Optional | `??` `?.` | See 2.7 |
| Pipe | `\|>` | `x \|> f(b)` is the call `f(x, b)` (below) |
| Range | `..` `..=` | `0..10` excludes 10; `0..=10` includes it. A range whose end comes before its start, as `3..1`, holds nothing. A range always has an end; `0..infinity` never ends (below) |
| Index and slice | `x[i]` `x[a:b:step]` `x[#k]` `m[i, j]` | One item, a slice, `k` from the end, one part per dimension (2.19). A program's own types get them through interfaces (2.16) |
| Assignment | `= += -= *= /= %= **= @= &= \|= ^= <<= >>=` | Assignment is a statement, not an expression. `x op= v` is `x = x op v`, checked as that operator is. So `n += 1` on an `Int?` is an error, as `n + 1` is (2.7). On a dict's entry, `ages[name] += 1` changes the value under the key, and a missing key panics (2.2), whatever the value's type: `waits[name] += 5.seconds` on a `Duration`, a vector, a `Tensor` or a program's own type with the operator (2.16) too. `(a, b) = (b, a)` sets several places at once (1.14) |

Precedence, from highest to lowest:

1. `.` `?.` calls, indexing and slicing
2. `**`, right to left: `2 ** 3 ** 2` is `2 ** 9`. It binds tighter than a minus on its left, as in mathematics: `-2 ** 2` is `-(2 ** 2)`, `-4`
3. `not` `~` unary `-`, and `try` (5.2): `try total(a) + 1` is `(try total(a)) + 1`
4. `* / % @`
5. `+ -`
6. `<< >>`
7. `&`, then `^`, then `|`
8. `.. ..=`
9. `== != < <= > >=`, and `is` (2.15)
10. `and`
11. `or`
12. `??`, right to left: `a ?? b ?? c` is `a ?? (b ?? c)`, so `b` may be an optional too, and the first value present wins
13. `|>` (below), left to right: `a + b |> f() |> g()` is `g(f(a + b))`
14. `catch` (5.3), loosest of all, right to left: `count(p) + 1 catch 0` is `(count(p) + 1) catch 0`, and `a() catch b() catch c` is `a() catch (b() catch c)`

A minus written right before a number literal, whole or with a point, belongs to the literal (1.7), so a method called on it gets the negative number: `-7.abs()` is `7`, and `-2.5.abs()` is `2.5`. Before anything else, it is unary `-`, below `.`: `-x.abs()` is `-(x.abs())`. `**` is the one exception: `-2 ** 2` is `-4`, as above.

```kavach
let flags: UInt8 = 0b1010
flags &= 0b0110                        // 0b0010
flags <<= 2                            // 0b1000: the shift amount is an Int
print(2 ** 10)                         // 1024
print(2.0 ** 0.5)                      // 1.4142135623730951
print(-2 ** 2)                         // -4
print(-7.abs())                        // 7
print((3..1).to_list())                // []
```

`in` belongs to `for` alone. `x in xs` anywhere else is a compile error (`not-kavach`) that says to write `xs.contains(x)`:

```kavach
if "admin" in roles { … }              // error: write `roles.contains("admin")`
```

When in doubt, use parentheses. `kavach fmt` never removes parentheses that help readability.

More rules for single operators:

- `and` and `or` stop early: `b` in `a and b` is worked out only when `a` is `true`, and in `a or b` only when `a` is `false`. So `xs.len() > 0 and xs[0] == 1` never reads past the end.
- A range whose end comes before its start holds nothing: `for i in 3..1` runs no round.
- An optional compares with a plain value of its type: `found == 3` with `found: Int?` is `true` only when it holds 3.
- A minus written before a literal belongs to the literal (1.7), so a method call takes it along: `-7.abs()` is `7`.
- A unary minus on an unsigned type (`UInt8` … `UInt64`) is a compile error: its result would never fit.
- `x in xs` outside a `for` is a `not-kavach` error that says to write `xs.contains(x)`.

```kavach
const xs = [1, 2]
print(xs.len() > 2 and xs[5] == 0)    // false: xs[5] is never read
print(-7.abs())                       // 7
```

Operands are worked out left to right, as written: the left one before the right one, and a method's value before its arguments ([3.10](../03-functions.md#310-the-order-things-are-worked-out-in)).

**Equality** (`==`, `!=`) compares contents, at every depth: two lists are equal when they hold equal items in the same order, two records when their fields are equal, two dicts and two sets when they hold the same keys (with equal values), **in any order**. Shared values are equal at once: a copy not yet changed (spec 6.1) is not looked inside ([decision 0039](../../decisions/0039-equality-is-deep-and-fast.md)).

```kavach
const a = {"x": [1, 2], "y": [3]}
const b = a
print(a == b)                          // true, in one step: b is a's copy
print({"a": 1, "b": 2} == {"b": 2, "a": 1})   // true: order doesn't count
print([1, 2] == [2, 1])                // false: lists keep order
```

An optional compares with a value of the type it holds: `found == 5`, with `found: Int?`, is `true` when `found` holds 5, and `false` when it holds another number or is `none`.

**Functions can't be compared.** `==` and `!=` on two functions, named or lambdas, are a compile error, as no answer would be reliable: the same lambda written twice is two functions, and the compiler may merge or copy functions. So is comparing two values that hold a function: records, unions, lists, dicts, sets, tuples and optionals with a function inside. In a generic function, `a == b` on a type parameter `T` is checked where `T` gets a real type: the call that gives `T` a type holding a function is the compile error, and so is each call through other generic functions that pass the parameter on. A generic type whose methods compare its `T` is checked the same way, where the type gets its arguments: the value made, the static function called, or the type written, as `Memo<Button>`, is the compile error. The one exception is `std.memo` (14.37): its own code compares each function inside the props as the very same function value ([decision 0197](../../decisions/0197-std-memo.md)), and no other code can. Comparing with `none` stays: `on_click != none` asks whether a value is there. Compare a key or a name that stands for each function instead:

```kavach
print(add == sub)                      // error: functions can't be compared with `==`
print(button_a == button_b)            // error: `Button` holds a function, its `on_click`
print(button_a.id == button_b.id)      // compare what names them
```

**Order** (`<`, `<=`, `>`, `>=`) is defined for numbers, text, characters, `Bool`, `Bytes`, and tuples, lists, rings and text views (2.18) of them; for a distinct type of one of these (2.21); and for a program's own type that implements `Comparable` (2.16), by its `compare`. These are the **types with an order**, and they are exactly what can be sorted: `sort`, `min` and `max` of a list, and the key of `sort_by`, `min_by` and `max_by` (14.2), take every one of them and nothing else. Other values have no order, and comparing or sorting them is a compile error: a set or a dict has none (compare `s.to_list().sort()` instead), nor an optional. A type with `Compare` (2.16) has `<` but no order, as its `<` may give something other than a `Bool`, such as a tensor's mask.

- Text compares character by character, by Unicode code point: every capital letter comes before every small one, and letters with accents come after both, so `"Apple" < "apple" < "zebra" < "Éclair"`. It is not dictionary order for any language.
- `false` comes before `true`.
- Tuples compare item by item: the first pair that differs decides, so sorting by `(age, name)` sorts by age, then by name among equal ages.
- Lists, rings and `Bytes` compare the same way, item by item (a byte for `Bytes`); when one runs out first, it is the smaller: `[1, 5] < [2, 3]` and `[1, 2] < [1, 2, 3]`. A list of lists, or of tuples, sorts too. The whole comparison is one `Bool`: it is not item by item as some array libraries are, where `[1, 5] < [2, 3]` would be `[true, false]`.

```kavach
print((30, "Anna") < (30, "Liam"))     // true: equal ages, so the names decide
print([1, 5] < [2, 3])                 // true: 1 < 2 decides
print([1, 2] < [1, 2, 3])              // true: the shorter runs out first
print([[2, 1], [1, 9]].sort())         // [[1, 9], [2, 1]]
const by_age = people.sort_by(p => (p.age, p.name))
const cheapest = prices.min()          // a list of `Money`, which is `Comparable` (2.16)
```

**Comparisons chain**, as in mathematics and Python: `a op1 b op2 c` means `a op1 b and b op2 c`, for any mix of `== != < <= > >=` and any length ([decision 0040](../../decisions/0040-chained-comparisons.md)). Each operand is worked out once, left to right (3.10), and the chain stops at the first link that is false. Only neighbours are compared: `a != b != c` says nothing about `a` and `c`. On a program's own type, each pair calls the type's method as it does alone (2.16); a pair that gives something other than a `Bool` is a compile error in a chain. Parentheses group as usual, and ranges don't chain.

```kavach
if 0 <= i < items.len() { print(items[i]) }
print(b == a == c)                     // b == a and a == c
print(1 < f() <= 10)                   // f is called once
```

**A `<` after a name, closed by a `>` right before `(`, is a call with type arguments**, never two comparisons: `x < y > (z)` is the call `x<y>(z)`, as `ask<Decision>(…)` is (2.9). When `y` names a value, not a type, and `x` is not a function or a type, the compile error says how to write the comparison (a maintainer's choice, 2026-12-10): without the parentheses, `x < y > z`, or with `and`, `x < y and y > z`. Parentheses around the first pair don't help: `(x < y) > z` compares a `Bool` with `z` (for a maintainer's review: the choice named `(x < y) > (z)`, which is that mistake, so the help names `x < y > z` instead).

```kavach
print(low < mid > (high))              // error: `mid` is a value, not a type
                                       // help: to compare, write `low < mid > high` or `low < mid and mid > high`
print(low < mid > high)                // two comparisons: low < mid and mid > high
```

**Five things that work but rarely mean what they say** give a warning:

- `==` or `!=` on floats worked out while the program runs. Rounding makes most such values differ in their last bits, so `a + 0.2 == 0.3` is `false` for `a = 0.1`. Use `a.near(b)` (14.2), or `Decimal` for exact amounts. Comparing with a whole number (`x == 0.0`), comparing two constants (2.1), and `example` lines give no warning. Only two `Float` or `Float32` operands get it: comparing lists, records, tuples, tensors or optionals that hold floats gives none.
- `x % 2 == 1` on a signed number. `%` keeps the sign of `x`, so `-3 % 2` is `-1` and the test misses negative odd numbers. Write `x % 2 != 0`.
- `/` between two whole-number literals that don't divide evenly. `1 / 2` is `0`, since whole numbers divide to a whole number. Write `1.0 / 2.0` for `0.5`, or `1.div_floor(2)` when the whole part is meant.
- `Float(a / b)`, `Float32(a / b)` or `Decimal(a / b)` with whole numbers `a` and `b`: the division loses the fraction before the conversion. Write `Float(a) / Float(b)`, or `Float(a.div_floor(b))` when the whole part is meant.
- `net * (vat / 100)` in a `Decimal<digits: d, places: p>`: the rate is rounded to `p` places before it multiplies (2.1). The same rate inside a factor (`net * (1 + vat / 100)`), given to `net.mul(…)`, named by a `const`, or a `let` never set again, that only multiplies (`const rate = vat / 100`), or divided by `.div` (`vat.div(100)`, 2.16) gives it too, as does a rate read from fields (`order.vat / 100`). Work it out in plain `Decimal`s and round once: `Decimal<digits: 10, places: 2>(Decimal(net) * Decimal(vat) / 100)`. (`net * vat / 100` rounds twice, the product and then the quotient, so it may be a cent off.) A rate that is known and fits its places gives no warning, nor does an amount, as `total / 3`.

**Beside a `Decimal`, or where one is expected, and in generic code, an uneven division is a compile error** ([decision 0268](../../decisions/0268-written-numbers-and-typed-variables.md)). There the same text could be either number: `18 / 100` is `0` on a line of its own, and would be `0.18` in a `Decimal`. The error shows the exact number to write, or a division that says what it divides when the number has no end. A division that comes out even, as `100 / 4`, and one with a point in it, as `18.0 / 100`, have one meaning and are allowed.

```kavach
fn bill(price: Decimal) -> Decimal {
    const half: Decimal = 7 / 2            // error: write `3.5`
    const third: Decimal = 1 / 3           // error: write `Decimal(1) / 3`
    price * (18 / 100)                     // error: write `0.18`
}

fn tax<T: Number>(price: T) -> T {
    price * (18 / 100)                     // error: 0 for an `Int`, 0.18 for a `Decimal`:
                                           // write `price * 18 / 100`
}
```

**Arithmetic that always panics** is a compile error (`always-fails`, 13.6), when the compiler knows the values: a whole-number division or remainder by `0`, `+`, `-` or `*` of known values whose result doesn't fit the type, an index outside a list whose length is known (a list literal, or a variable set to one, counting its pushes and removals), and `.unwrap()` on a value known to be `none` (2.7), such as what a dict whose keys are all known gives for a key it doesn't have (`{"tea": 2}["milk"].unwrap()`). So is every other operation on known values that always panics: a unary `-`, `**` or a shift (`1 << 64`); a method such as `add`, `neg`, `abs` or `pow`; a conversion to a type the value doesn't fit (`Int8(300)`, 2.1); and a call whose standard-library contract the values break (7.7). The message is the one the run would give. A known value is a literal (`none` too), a `const` set to one, a known whole number converted to a whole-number type it fits (`Int8(i)`), or a `let` set to one with nothing in between that may change it (an item read out of a list, as `[7][0]`, is not a known value): a branch, a loop or a lambda may or may not run, so a `let` it sets is known no more, nor is a `let` an `if`, `while` or `match` tests, since the test may be what keeps the arithmetic safe. A `const` such a test names is not known in the code the test decides about (7.7).

An overflow of a type smaller than `Int` gets a help line naming both ways out, and the editor and `kavach fix` offer the first, `kavach fix` only where it leaves no error in its place (a maintainer, 2026-11-27): `help: for 254, widen first: Int(a) + Int(b); to wrap: a.wrapping_add(b)`. `count += 1` keeps `count`'s type, so its help names a wider type for `count` instead, with `count = count.wrapping_add(1)`; a range type can't wrap (2.1), so it gets only the first way. Arithmetic keeps its operands' type wherever it is used, stored or not, so moving `a + b` into a variable never changes its result.

A `for` over a range of known numbers counts too, when nothing in its body can leave early (`break`, `continue`, `return`, `fail` or `try`): each statement that always runs in the body is checked for the loop's first and last values, and a `+=` or `-=` of a known number for all its rounds. The message is that of the first round that panics. A body that can leave early may be what keeps that round from running, so it gets no error; nor does a statement inside an `if`, a `match` or an inner loop that may not run.

```kavach
const limit: Int32 = 2147483647
print(limit + 1)      // error: this always panics: integer overflow: 2147483647 + 1 doesn't fit in Int32
print(total / 0)      // error: this always panics: division by zero
const sizes = [1, 2, 3]
print(sizes[5])       // error: this always panics: index 5 is out of range: the list has 3 items

let found: Int? = none
print(found.unwrap()) // error: this always panics: `.unwrap()` on `none`

const low: Int8 = -128
print(-low)           // error: this always panics: -(-128) doesn't fit in Int8
print(low.abs())      // error: this always panics, as `-low` does
print(1 << 64)        // error: this always panics: a shift must be less than Int's 64 bits
print(Int8(300))      // error: this always panics: 300 doesn't fit in Int8
print(math.isqrt(-4)) // error: this always breaks `require n >= 0` of `math.isqrt` (7.7)

let count: Int8 = 120
count += 7
count += 1            // error: this always panics: integer overflow: 127 + 1 doesn't fit in Int8

let safe: Int8 = 127
if safe < 127 {
    safe += 1         // no error: the `if` tests it
}

for i in 0..4 {
    print(sizes[i])   // error: this always panics: index 3 is out of range: the list has 3 items
}
for d in 0..3 {
    print(12 / d)     // error: this always panics: division by zero
}
let hits: Int8 = 0
for _ in 0..200 {
    hits += 1         // error: this always panics: integer overflow: 127 + 1 doesn't fit in Int8
}
for i in 0..100 {
    print(Int8(i) * 2)  // error: this always panics: integer overflow: 64 * 2 doesn't fit in Int8
}
```

**A range counts whole numbers**, whatever they are used for. One whose numbers are used as another type is a compile error: convert them where they are used.

```kavach
const price: Decimal = 5
for n in 1..3 { print(price * n) }           // error: `n` is an `Int`: write `price * Decimal(n)`
for n in 1..3 { print(price * Decimal(n)) }  // 5, then 10
```

**A range that never ends.** A range always has an end: `0..` is a compile error that says to write `0..infinity`. `a..infinity` counts on from `a`, with no end. It is a range of `Int`s, and only a `for` counts it (4.4). A slice with an end cuts it: `(a..infinity)[k:n]` is the list of its numbers at positions `k` up to, not including, `n`, as if it were the list `[a, a + 1, …]`, and no endless list is made. The slice follows 2.19, counted from the start: a slice without an end, `#k`, a written negative number and a negative step are compile errors, as there is no end to count from, and a step worked out below 1 panics. Any other use would build an endless list, so it is a compile error: give the range an end (`0..n`), or number a list's items with `enumerate()` (2.2). `a..=infinity` is a compile error too, as it has no last number to include.

```kavach
for i in 0..infinity {              // counts until the loop is left (4.4)
    if i * i > 50 { break }
}
for i in 0.. { print(i) }           // error: a range needs an end: write `0..infinity` for one that never ends
const squares = (0..infinity).map(i => i * i)   // error: a range that never ends is counted only by a `for`
print((1..infinity)[:5])            // [1, 2, 3, 4, 5]
print((10..infinity)[2:8:3])        // [12, 15]
const rest = (1..infinity)[3:]      // error: a slice of a range that never ends needs an end
for i in 1..=infinity { }           // error: `..=infinity` has no last number to include
```

**The pipe `|>` passes a value on to a call** ([decision 0332](../../decisions/0332-pipe-operator.md)): `x |> f(b)` is the call `f(x, b)`, written in the order the work is done. `x` becomes the first argument, before those in the parentheses. It is that call in every way: the same checks, the same errors, the same steps while running ([3.10](../03-functions.md#310-the-order-things-are-worked-out-in)), and the same speed.

```kavach
fn add(a: Int, b: Int) -> Int { a + b }
fn times(n: Int, by: Int = 2) -> Int { n * by }

add(1, 2) |> print()                   // 3: print(add(1, 2))
add(1, 2) |> times(by: 5) |> print()   // 15: print(times(add(1, 2), by: 5))
const label = 7
    |> times()                         // a line that starts with `|>` goes on (1.1)
    |> String()
```

- **A call comes after it**, always with its parentheses: a function, one of a module (`|> math.sqrt()`), a function held in a value or a field, a method of another value (`|> cart.add()` is `cart.add(x)`), a function with type arguments (`|> json.decode<User>()`), a type that makes or converts a value (`|> Float()`), or a lambda in parentheses (`|> ((n: Int) => n + 1)()`). A name alone, `x |> f`, is a compile error that says to write `f()`.
- **The value goes into the first call after `|>`**, and what follows goes on from its result: `x |> f().trim()` is `f(x).trim()`, and `x |> f()?.name` is `f(x)?.name`. Parentheses make a call before it a value: `x |> (shop.cart()).add()` is `shop.cart().add(x)`. A method of `x` itself is called with `.`, as ever: `x |> .trim()` is a compile error.
- **`try`** goes before the call that can fail: `path |> try load() |> parse()` is `parse(try load(path))`, and `try load(path) |> parse()` is the same. A `catch` at the end takes the failure of the whole chain: `path |> load() catch ""` is `load(path) catch ""`. A `|>` after the `catch` belongs to its handler; put the first part in parentheses to go on from both.
- **Every operator but `catch` binds tighter**, so what stands before the `|>` is one value: `a ?? b |> f()` is `f(a ?? b)`. After the call, another operator is a compile error that says to use parentheses, as `x |> f() + 1` reads two ways: write `(x |> f()) + 1`.
- **`|` alone is still the bitwise or.** `x | f()` where it can't be one, as `f` still needs an argument or `x` is no whole number, is a `not-kavach` error that says to write `x |> f()`.
- **An `inout` parameter** (3.9) changes the variable before the `|>`: `n |> bump()` is `bump(n)`.
- **Only the first argument.** To pass a value as another one, name it, or call the function as usual. A record with named fields takes no first argument, so `x |> User()` gives the error `User(x)` gives.

```kavach
print(`total: {prices |> sum_of()}`)
const names = users.map(u => u.name |> shorten(max: 10))
if (input |> is_ready()) and open { start() }
print(x |> double)                     // error: write `|> double()`
print(x |> double() + 1)               // error: write `(x |> double()) + 1`
print(" a " |> .trim())                // error: write `" a ".trim()`
```
