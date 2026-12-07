# operator.arithmetic

`+ - * / %` and a minus in front. `Int / Int` truncates, `%` keeps the left side's sign, overflow panics, `+` also joins text and lists, and a program's own types get them through `Add`, `Sub` and the others.

Spec: [1.8 Operators](../../../../docs/spec/01-basics/08-operators.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-add-prices](basic-add-prices.kav) | basic | positive | `+`, `-`, `*` and `/` work out a bill from whole numbers. |
| [types-negate.cases.toml](types-negate.cases.toml) | types | positive, 6 rows | a minus in front of each number type |
| [types-own-div-by-number](types-own-div-by-number.kav) | types | positive | `Div<Int>` lets a type be divided by an Int on the right, giving the type back. |
| [types-own-sub](types-own-sub.kav) | types | positive | A type that implements Sub gets `-`, which calls its sub method. |
| [types.cases.toml](types.cases.toml) | types | positive, 24 rows | `+ - * / %` on each number type, text and lists |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | precedence and grouping |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 10 rows | limits, infinities, constants past Int, empty text and lists |
| [misuse-int-plus-float](misuse-int-plus-float.kav) | misuse | negative | An Int and a Float can't be added: there are no implicit conversions, so convert one first. |
| [misuse-own-type-on-the-right](misuse-own-type-on-the-right.kav) | misuse | negative | A type's own operator has the type on the left: `2.0 * v` is refused, `v * 2.0` works. |
| [misuse-text-plus-number](misuse-text-plus-number.kav) | misuse | negative | `+` joins two Strings, not a String and a number; a template puts a number in text. |
| [fails.cases.toml](fails.cases.toml) | fails | failure, 10 rows | overflow and division by zero while running |
| [recipes-split-a-bill](recipes-split-a-bill.kav) | recipes | positive | A bill is split among friends with `/`, and `%` gives the rupees left over. |
| [stages-literals-past-int-and-a-known-let](stages-literals-past-int-and-a-known-let.kav) | stages | negative | A sum of literals past Int is worked out exactly as a BigInt, but the same sum with its first number in a let is Int arithmetic the compiler knows always overflows. |
| [stages-generated-divisor](stages-generated-divisor.kav) | stages | positive, test fail | A run that divides by 4 prints the share, but kavach test also tries 0 people and finds the division by zero. |
