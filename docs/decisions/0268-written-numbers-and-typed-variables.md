# 0268. Written numbers fit floats, and variables keep their type

- **Status:** Accepted (a maintainer's choice, 2026-12-15)
- **Date:** 2026-12-15
- **Changes:** spec [1.7](../spec/01-basics/07-literals.md), [1.8](../spec/01-basics/08-operators.md), [2.1](../spec/02-types/01-built-in-types.md), [13.6](../spec/13-ai-tooling/README.md). Reverses, for written numbers only, the rule of 2026-12-08 that a whole-number literal is not a float

## Context

Two questions about the same thing: when may a number change its type without a conversion in the code?

**A whole number beside a float.** Since 2026-12-08, `1 + 1.50` was a compile error that said to write `1.0 + 1.50`. People who come from JavaScript or Python find this hard to believe: the code is right, and its answer is 2.5.

**A `let` with no type.** A later line could decide what an earlier one held. So a new line changed what an old one printed:

```kavach
let rate = 0.1
let price: Decimal = 2.50
print(rate + 0.2)         // 0.30000000000000004
```

Add `print(price * rate)` at the end, and `rate` became a `Decimal`. The line above, which nobody touched, then printed `0.3`.

People will work out money with these rules. So the test for each choice is: can a wrong amount come out with no error and nothing in the code to see?

## Decision

1. **A whole number written in the source fits where a `Float` or a `Float32` is expected, and beside one.** `1 + 1.50`, `x * 2`, `x < 3`, `const f: Float = 2` and `area(2)` compile. A minus, `_` and parentheses may be around it.
2. **Only the written number.** What arithmetic gives is not one. `7 / 2` is the `Int` 3 (1.8), so `x + 7 / 2` is an error. It is never 3.5, and never a silent 3.0.
3. **Exact, or refused.** A written number the float can't hold exactly, as 9007199254740993 in a `Float`, is a compile error.
4. **Variables stay strict.** An `Int` variable never meets a float without a conversion in the code: not beside a `Float` variable, not beside a written float (`cents * 1.1`), and not where a `Float` is expected.
5. **A `Decimal` and a float never mix**, either way round. `Decimal` and `BigInt` take written whole numbers as before.
6. **A variable with no written type keeps its number's own type.** This now holds for a `let` as for a `const`: `Int` for `0`, `Float` for `0.1` (`Int32` and `Float32` in a `gpu fn`). No later use decides it. Another type is written: `let total: Decimal = 0`. The same holds for every other name that gets a written number: a loop's variable (`for x in [100, 50]`), a name in a pattern, a lambda's parameter. A value with no type of its own, such as an empty list or `none`, still takes its type from how it is used, and the first written number given to it settles it. The rule behind all of these: a number takes a type from its own statement, never from a later one.
7. **No setting.** There is one set of rules.

Type parameters, lists with no type, unions and patterns stay as they were. `add(1, 2.5)` for an `add<T>(a: T, b: T)` is an error, and so is `[1, 2.5]`. `Int | Float` takes 2 as an `Int`.

### Why a written number is safe

The compiler sees its value. It can check, once and for all runs, that the float holds that number exactly. Nothing about it can change later, as it is in the source. A variable has none of this: its value comes while the program runs, and its type may be chosen in another file.

### Why variables stay strict

Money is often kept as whole cents in an `Int`, because whole numbers are exact. Floats are not:

```kavach
fn main() {
    const cents: Int = 110
    print(Float(cents) * 1.1)      // 121.00000000000001, not 121
    print(Decimal(cents) * 1.1)    // 121.0
}
```

With free mixing, `cents * 1.1` would give that first result with no conversion in the code. A reader would see a multiplication of cents and nothing else. Today the same line is an error, and the person who writes `Float(cents)` has decided to leave exact numbers.

It is worse at a distance. Say `total` is an `Int` in one file, and forty lines in other files add other variables to it, pass it on and compare it with them. Someone changes its type to `Float` for a good reason of their own. With free mixing, all forty lines still compile, and every total that follows is now a float that may be off by a little. With strict variables, each line that meets another variable, a parameter or a field of type `Int` is an error that names both types.

### Why in this order

A strict rule can be relaxed later, and no program breaks. A relaxed rule can't be tightened: programs rely on it by then. So where a case was not clear, it stays an error.

### The errors teach

Each refused case names both types, says why in a few words, and gives the line to write: `x * Float(count)`, or `x + Float(7) / 2` for a division whose fraction is already gone. For a `let` with no type, the message gives the type to write at the `let`. It doesn't offer a conversion at the use: `Decimal(rate)` on a `Float` turns an inexact number into a `Decimal` after the exact digits are lost. With a `Decimal` anywhere in the expression, the advice is always to keep to `Decimal`s, never to write a `Float`. And a conversion goes on the numbers that are divided, never around the division: for `total / people` the message says `Float(total) / Float(people)`, as `Float(total / people)` has lost the fraction before it converts. A test follows each message word for word and checks that the number is right (`tools/cli/tests/number_advice.rs`). `kavach fix` applies none of these: whether a number may become another type is a person's decision.

## Added later

Each of these is a maintainer's choice.

- **2026-12-16: an uneven division of written whole numbers has one meaning, or is an error.** Beside a `Decimal`, where one is expected (`const d: Decimal = 7 / 2`), and in generic code, the compiler refuses it and shows the exact number (`3.5`), or `Decimal(1) / 3` when it has no end (1.8). Before, `18 / 100` was 0.18 beside a `Decimal` and 0 on a line of its own. A plain `7 / 2` stays 3, with its warning.
- **2026-12-16: a `Decimal` division keeps 18 places, or its operands' places if more** (2.1). Keeping every place of a division that ends was tried and taken back: a value halved in a loop never reached 0, and each step got slower.
- **2026-12-16: the sum of limited whole numbers is a plain `Int`** (14.2). A limit is about each number, not about a total. `Int8` is `Int<bits: 8>`, so the rule holds for every whole-number type smaller than `Int`. A `UInt64` and wider types keep theirs, and `min` and `max` keep the type of the number they give.
- **2026-12-16: written numbers fit three more places, where the value is exact** (2.1). A whole number written alone fits `std.math`'s functions of floats (`math.sqrt(4)`, `math.pow(x, 2)`) and a `Float?`. `1 + 1.50` and `price * (1 + 0.15)` are `Decimal`s where one is expected or beside one. And a range's value fits an `Int?`, as it fits an `Int` ([0269](0269-a-range-fits-its-base-type.md)). Variables stay strict.
- **2026-12-16: two new warnings about a fraction lost before it is used** (1.8): `Float(a / b)` of two whole numbers, and `net * (vat / 100)` in a `Decimal` with places. They change no result.

## Consequences

- Formulas read as they do on paper: `2 * 3.14 * r`, `x / 2`, `0 <= x <= 1`.
- A new line never changes what an earlier line gives.
- Code that set a number with `let` and gave it its type by a later use must write the type. In this repository that was one line, in a test.
- **What this gives up.** A line whose only other number is written alone compiles for an `Int` and for a `Float`. So when a variable's type changes from `Int` to `Float`, `total * 2` and `total > 0` no longer become errors, and `total / 100` changes its meaning: 110 gives 1 as an `Int` and 1.1 as a `Float`. Before this decision those lines stopped the build too. The lines that mix in other variables still do.
- **What is left of a later line.** A lambda written before the numbers it is given, in a call of a generic function, as in `apply((a, b) => { … }, 7, 2)`, doesn't know its parameters' type yet. There a later line of the lambda can still decide it. The arguments would have to be checked in another order.
- `x / 0` is `inf` for a `Float` `x`, as `x / 0.0` is. It stays a compile error for whole numbers (1.8).
- `x + 7 / 2` is an error where JavaScript adds 3.5. The message says what to write.
- `x * (1 + 2)` is an error although its value is known, so the rule stays easy to say: one number, written alone.
- Some written whole numbers near floats still need a point: one given for a `T: Floating` of a program's own function, and one in a pattern.

## Alternatives considered

- **Mix freely, and check while running that each whole number is held exactly.** 110 is held exactly, and `cents * 1.1` is still 121.00000000000001. The harm is in the float arithmetic that follows, and no check of the operands finds it. A check that fails for one large number in a million is also a surprise in production.
- **A strict or an easy mode, as a setting.** That makes two languages. Code copied from one project into another would fail to compile, or compile and mean something else. A reader would need the settings file to know what a line does.
- **Let an `Int` variable meet a `Decimal`.** This looks safe, as a `Decimal` holds every `Int`. But a fraction lost on an earlier line then reaches a price unnoticed: with `const share = total / 3` for an `Int` `total`, `price * share` would compile and charge the wrong amount. The error asks about that number at the moment it enters the price.
- **`/` always gives a `Float`.** Then `cents / 100` is a float, which is how exact money turns inexact in other languages. Languages that do this have a second operator for whole division, `//`, and that is a comment in Kavach.
- **The expected type decides a division**, so that `const f: Float = 7 / 2` is 3.5. Then `const n = 7 / 2` on a line of its own, followed by `Float(n)`, gives 3.0: moving a piece of code to its own line would change the answer.
- **Keep `1.0 + 1.50`.** It is safe, but it refuses code that has only one meaning, and it teaches people that the compiler's number errors are noise. The errors that protect money must be ones people read.
- **Keep taking a `let`'s number type from a later use.** Shorter code, but the example above stays wrong without a message, and a `let` and a `const` read the same number differently.
