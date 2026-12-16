# 2. Types: operators for your own types

Conformance tests for spec section [2.16 Operators for your own types](../../../docs/spec/02-types/16-operators.md): operators, indexing and slicing for a program's own types through interfaces. Part of the [02-types](README.md) list; format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 2.16 | [matmul-calls-the-types-own-method.kav](matmul-calls-the-types-own-method.kav) | `a @ b` calls `matmul` of a type with `MatMul`; `@=` too. | runs |
| 2.16 | [operators-call-the-types-own-methods.kav](operators-call-the-types-own-methods.kav) | A type that implements `Add`, `Neg` or `Mul<Float>` gets `+`, unary `-` or `* Float`, which call its methods; `x op= v` is `x = x op v`. | runs |
| 2.16 | [an-operator-can-give-another-type.kav](an-operator-can-give-another-type.kav) | `Mul<Meters, Area>` takes a `Meters` and gives an `Area`. | runs |
| 2.16 | [comparable-gives-ordering-operators.kav](comparable-gives-ordering-operators.kav) | A type that implements `Comparable` gets `<`, `<=`, `>` and `>=` from its `compare`. | runs |
| 2.16 | [operator-methods-are-pure.kav](operator-methods-are-pure.kav) | An operator method can't use capabilities or fail. | compile error |
| 2.16 | [no-operator-without-its-interface.kav](no-operator-without-its-interface.kav) | A program's own type has no operator unless it implements the operator's interface. | compile error |
| 2.16 | [own-type-goes-on-the-left.kav](own-type-goes-on-the-left.kav) | A program's own type is on the left of its operator: `2.0 * v` is an error. | compile error |
| 2.16 | [built-in-types-keep-their-operators.kav](built-in-types-keep-their-operators.kav) | A built-in type can't implement an operator interface. | compile error |
| 2.16 | [operators-in-generic-code.kav](operators-in-generic-code.kav) | A type parameter bounded by an operator interface may use the operator; numbers meet Add, Sub, Mul, Div, Rem, Neg and Comparable, String meets Comparable, and a program's own type its own. | runs |
| 2.16 | [an-operator-bound-needs-the-operator.kav](an-operator-bound-needs-the-operator.kav) | A type given for a `T` with operator bounds must have those operators. | compile error |
| 2.16 | [an-operator-implemented-twice.kav](an-operator-implemented-twice.kav) | A type may implement an operator's interface once for each type on the right; the right operand's type chooses the method. | runs |
| 2.16 | [an-operator-for-another-type-is-an-error.kav](an-operator-for-another-type-is-an-error.kav) | A right operand of a type none of the implementations takes is a compile error. | compile error |
| 2.16 | [one-operator-twice-for-one-type-is-an-error.kav](one-operator-twice-for-one-type-is-an-error.kav) | Two implementations of one operator for the same right operand are a compile error. | compile error |
| 2.16 | [a-method-written-twice-is-an-error.kav](a-method-written-twice-is-an-error.kav) | Only an operator's or indexing method may be written twice in a type; any other name written twice is a compile error. | compile error |
| 2.16 | [pow-gives-the-power-operator.kav](pow-gives-the-power-operator.kav) | A type that implements `Pow` gets `**`, which calls its `pow`. | runs |
| 2.16 | [bit-operators-call-the-types-own-methods.kav](bit-operators-call-the-types-own-methods.kav) | A type that implements `BitAnd`, `BitOr` or `BitNot` gets `&`, `\|` or `~`, which call its methods; `x &= v` is `x = x & v`. | runs |
| 2.16 | [bit-operators-in-generic-code.kav](bit-operators-in-generic-code.kav) | Whole numbers and `Bool` meet `BitAnd`, `BitOr` and `BitNot`; for a `Bool` they are `and`, `or` and `not`. | runs |
| 2.16 | [bit-operators-on-bools-name-and-or-not.kav](bit-operators-on-bools-name-and-or-not.kav) | `&` and `\|` written on two `Bool`s are compile errors that name `and` and `or`. | compile error |
| 2.9, 2.16 | [a-where-bound-may-be-an-operator.kav](a-where-bound-may-be-an-operator.kav) | A method's `where` may name an operator's interface; a call needs a `T` that meets it. | compile error |
| 2.16 | [setting-a-slice-calls-index-set.kav](setting-a-slice-calls-index-set.kav) | `x[a:b] = v` calls `index_set` with a `Part` key; `IndexSet` for one key with several values, chosen by the value's type. | runs |
| 2.16 | [setting-a-slice-needs-index-set-for-its-key.kav](setting-a-slice-needs-index-set-for-its-key.kav) | Setting a slice needs `IndexSet` for the slice's key. | compile error |
| 2.16 | [index-set-twice-for-one-key-and-value-is-an-error.kav](index-set-twice-for-one-key-and-value-is-an-error.kav) | Two implementations of `IndexSet` for the same key and value types are a compile error. | compile error |
| 2.16 | [compare-gives-comparisons-any-result.kav](compare-gives-comparisons-any-result.kav) | `Compare<R, Out>` gives `< <= > >=` each its own method and result type. | runs |
| 2.16 | [comparable-and-compare-is-an-error.kav](comparable-and-compare-is-an-error.kav) | A type implements `Comparable` or `Compare`, not both. | compile error |
| 2.16 | [a-key-of-any-length.kav](a-key-of-any-length.kav) | A type indexed with a list of `Part`s takes a key of any length: each place one `Part`, a number with `single: true` and `#k` counted from its own dimension's end; numbers only call `index`, a slice `slice`. | runs |
| 2.16, 1.8 | [decimal-remainder-keeps-the-sign.kav](decimal-remainder-keeps-the-sign.kav) | `Decimal` is a number type, so it meets `Rem`: `%` works on it, keeping the left side's sign as for other numbers. | runs |
| 2.16 | [float-compare-of-nan-is-zero.kav](float-compare-of-nan-is-zero.kav) | a float's `compare` gives below 0, 0 or above 0 by order, and 0 when neither comes first, as with a `NaN`. | runs |
| 2.7, 2.16, 3.3 | [a-value-fills-an-optional-in-a-lambda-and-a-key.kav](a-value-fills-an-optional-in-a-lambda-and-a-key.kav) | A `T` fills a `T?` also as a lambda's last value after a `return none`, and as a key given to a type's own `index`. | runs |
| 2.16 | [own-types-index-set-and-slice.kav](own-types-index-set-and-slice.kav) | A type gets `x[k]` from `Index`, `x[k] = v` from `IndexSet` and `x[a:b:step]` from `Slice`, whose method is given the slice as a `Part`; `x[#k]` is `x.index(x.len() - k)`. | runs |
| 2.16 | [own-types-take-a-tuple-key.kav](own-types-take-a-tuple-key.kav) | Parts separated by commas give a program's own type a tuple key: `g[1, 2]` is `g.index((1, 2))`. | runs |
| 2.16 | [part-bounds-are-plain-numbers.kav](part-bounds-are-plain-numbers.kav) | `part.bounds(len)` gives `start`, `end` and `step` as plain numbers, as Python's `slice.indices` does: `#k` is `len - k`, missing parts filled in, both ends clamped. | runs |
| 2.16 | [hash-on-an-own-type-needs-len.kav](hash-on-an-own-type-needs-len.kav) | `x[#k]` on a program's own type needs a method `fn len(self) -> Int`. | compile error |
| 2.16 | [an-index-method-is-pure.kav](an-index-method-is-pure.kav) | An `Index` method can't use capabilities or fail, as an operator method can't. | compile error |
| 2.16 | [bit-xor-and-shifts-call-the-types-own-methods.kav](bit-xor-and-shifts-call-the-types-own-methods.kav) | A type that implements `BitXor`, `Shl` or `Shr` gets `^`, `<<` or `>>`, which call its methods; `x <<= n` is `x = x << n`. | runs |
| 2.16, 2.19 | [own-types-set-from-the-end.kav](own-types-set-from-the-end.kav) | `x[#k] = v` on a program's own type is `x = x.index_set(x.len() - k, v)`. | runs |
| 2.16, 1.11 | [a-bounds-methods-may-be-called-by-name.kav](a-bounds-methods-may-be-called-by-name.kav) | A method its bound gives may be called on a `T` by its name, as `a.add(b)`, `a.compare(b)` and, for `T: Display`, `a.display()`. | runs |
| 1.11, 2.9 | [a-display-bound-must-be-met.kav](a-display-bound-must-be-met.kav) | A type given for a `T: Display` must implement `Display`: `Int` doesn't. | compile error |
