# operator.arithmetic

`+ - * / %` and a minus in front. `Int / Int` truncates, `%` keeps the left side's sign, overflow panics, `+` also joins text and lists, and a program's own types get them through `Add`, `Sub` and the others.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-prices](basic-add-prices.kav) | basic | positive | `+`, `-`, `*` and `/` work out a bill from whole numbers. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 13 rows | the operator, the method (`add`, `neg`), `+=`, a `T: Add` bound, an own type's operator and method, a minus three ways, text and lists joined |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 8 rows | broken after an operator, inside parentheses, a method on the next line, no spaces, a block comment between |
| [layout-breaks.cases.toml](layout-breaks.cases.toml) | layout | negative, 4 rows | a line that starts with `+ * / %` ends the statement before it (1.1) |
| [layout-line-end.matrix.toml](layout-line-end.matrix.toml) | layout | positive, matrix | 16 number types × `+ - * /` × 5 breaks (after the operator, after it with a comment, before it and each part alone inside parentheses, a block comment over lines), pairwise |
| [layout-line-start.matrix.toml](layout-line-start.matrix.toml) | layout | negative, matrix | 16 number types × a line that starts with `+`, `*` or `/`, pairwise |
| [inputs.matrix.toml](inputs.matrix.toml) | inputs | positive; matrix, pairwise | `+ - * / %` × the left side from a literal, const, let, call, field, item, group, `??`, `if`, method × the right side the same ways |
| [types-negate.cases.toml](types-negate.cases.toml) | types | positive, 6 rows | a minus in front of each number type |
| [types-own-div-by-number](types-own-div-by-number.kav) | types | positive | `Div<Int>` lets a type be divided by an Int on the right, giving the type back. |
| [types-own-sub](types-own-sub.kav) | types | positive | A type that implements Sub gets `-`, which calls its sub method. |
| [types.cases.toml](types.cases.toml) | types | positive, 24 rows | `+ - * / %` on each number type, text and lists |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | precedence and grouping |
| [nest-minus-on-a-literal-then-a-method](nest-minus-on-a-literal-then-a-method.kav) | nest | positive | A minus written right before a number literal belongs to it, so a method called on it gets the negative number; before a name it is the unary minus |
| [nest-minus-on-a-point-literal-then-a-method](nest-minus-on-a-point-literal-then-a-method.kav) | nest | positive | A minus belongs to a number literal with a point too, so `-2.5.abs()` calls abs on -2.5 |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 10 rows | the result feeds `abs`, `max`, `clamp`, `is_even`, `add`, `upper`, `sort`, `join` |
| [places.matrix.toml](places.matrix.toml) | places | positive; matrix, pairwise | `+ - * / %` × a module constant, function, method, lambda, task, loop, match arm, if, template, argument, list item, default, `require` |
| [mix.cases.toml](mix.cases.toml) | mix | positive, 6 rows | with `for` and `match`, `while`, `map` and `sum`, `checked_add` and `??`, a tuple swap, `fail` and `catch` |
| [mix-types-in-places.matrix.toml](mix-types-in-places.matrix.toml) | mix | positive; matrix, pairwise | `+ - * /` on Int, Int8, UInt16, `Int<bits: 12>`, Float, Float32, Decimal, `Decimal<digits: 5, places: 2>` and BigInt × an if condition, template, argument, `return`, typed lambda, match guard, `op=` |
| [mix-precedence.cases.toml](mix-precedence.cases.toml) | mix | positive, 20 rows | arithmetic beside `**`, a minus, shifts, `&` and `\|`, a chain, `and` and `or`, indexing, `??`, `try` and `catch`, on Int, Decimal and Float |
| [mix-with-features.cases.toml](mix-with-features.cases.toml) | mix | positive, 14 rows | a dict of optionals in a `for` and `match`, a `Number` bound, a record's method, named arguments, a union's fields from a tuple, `?.` and `??`, `try` and `fail`, tasks, a `Shared`, a frozen list, a template, a set, `while` with `continue` and `break`, a block's last value |
| [mix-example-and-test](mix-example-and-test.kav) | mix | positive, test pass | Arithmetic on a module constant is checked by an `example` line and a `test` block, and main prints it. |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | limits, infinities, constants past Int, empty text and lists |
| [misuse-int-plus-float](misuse-int-plus-float.kav) | misuse | negative | An Int and a Float can't be added: there are no implicit conversions, so convert one first. |
| [misuse-own-type-on-the-right](misuse-own-type-on-the-right.kav) | misuse | negative | A type's own operator has the type on the left: `2.0 * v` is refused, `v * 2.0` works. |
| [misuse-text-plus-number](misuse-text-plus-number.kav) | misuse | negative | `+` joins two Strings, not a String and a number; a template puts a number in text. |
| [misuse-negate-unsigned](misuse-negate-unsigned.kav) | misuse | negative | An unsigned number has no negative values, so a minus before a UInt8 is refused |
| [misuse-combinations.cases.toml](misuse-combinations.cases.toml) | misuse | negative, 4 rows | an optional before `??` without parentheses, whole-number arithmetic beside a Float in a lambda, a Decimal times a Float, an Int8 and an Int in a match guard |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 10 rows | overflow and division by zero while running |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | A bill is split among friends with `/`, and `%` gives the euros left over. |
| [recipes-clock-from-seconds](recipes-clock-from-seconds.kav) | recipes | positive | seconds shown as h:mm:ss |
| [recipes-average-rating-in-tenths](recipes-average-rating-in-tenths.kav) | recipes | positive | an average rating in tenths |
| [stages-literals-past-int-and-a-known-let](stages-literals-past-int-and-a-known-let.kav) | stages | negative | A sum of literals past Int is worked out exactly as a BigInt, but the same sum with its first number in a let is Int arithmetic the compiler knows always overflows. |
| [stages-generated-divisor](stages-generated-divisor.kav) | stages | positive, test fail | A run that divides by 4 prints the share, but kavach test also tries 0 people and finds the division by zero. |
| [stages-negate-the-known-smallest](stages-negate-the-known-smallest.kav) | stages | negative | A minus before a known Int8 of -128 always panics, as 128 does not fit, so it is a compile error, while a minus before 127 is fine |
