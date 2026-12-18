# 1. Basics

Conformance tests for spec chapter [1. Basics](../../../docs/spec/01-basics/README.md). Format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 1.1 | [line-continuation.kav](line-continuation.kav) | A statement continues when a line ends with an operator or the next line starts with `.`. | runs |
| 1.1 | [a-byte-order-mark-is-a-space.kav](a-byte-order-mark-is-a-space.kav) | A byte order mark at the start of a file counts as a space. | runs |
| 1.1 | [no-semicolons.kav](no-semicolons.kav) | Statements end at the end of a line; there are no semicolons. | compile error |
| 1.2 | [block-comments-nest.kav](block-comments-nest.kav) | `/* … */` comments run over lines, nest, and sit between tokens. | runs |
| 1.2 | [block-comments-must-close.kav](block-comments-must-close.kav) | A `/*` comment never closed is an error. | compile error |
| 1.3 | [main-is-entry-point.kav](main-is-entry-point.kav) | A program starts at fn main(). | runs |
| 1.3 | [top-level-statements.kav](top-level-statements.kav) | An entry file may contain top-level statements; they become the body of main. | runs |
| 1.4 | [declarations-can-come-later.kav](declarations-can-come-later.kav) | Top-level declarations can be used before they appear in the file. | runs |
| 1.4 | [inner-scope-reuses-name.kav](inner-scope-reuses-name.kav) | An inner scope may reuse a name from an outer scope. | runs |
| 1.4 | [hiding-let-that-is-never-used-warns.kav](hiding-let-that-is-never-used-warns.kav) | A never-used variable that hides an outer `let` gets a warning that says so. | warning |
| 1.4 | [let-cannot-be-reassigned.kav](let-cannot-be-reassigned.kav) | A `const` binding cannot be reassigned. | compile error |
| 1.4 | [let-mut-is-not-kavach.kav](let-mut-is-not-kavach.kav) | `let mut` is a compile error that says to write `let`. | compile error |
| 1.7 | [triple-quotes-are-not-kavach.kav](triple-quotes-are-not-kavach.kav) | `"""…"""` is a compile error that says to write text over lines in backticks, with `\{`, `` \` `` and `\\`. | compile error |
| 1.7 | [a-template-on-its-backticks-line-stays-there.kav](a-template-on-its-backticks-line-stays-there.kav) | A template whose text starts on its backtick's line can't go on to the next line: a compile error that says to start the text on the next line. | compile error |
| 1.7 | [quoted-text-stays-on-one-line.kav](quoted-text-stays-on-one-line.kav) | Text in quotes stays on one line: a line break before its closing quote is a compile error. | compile error |
| 1.7 | [quoted-text-is-the-characters-written.kav](quoted-text-is-the-characters-written.kav) | `"\d{3}"` is the 5 characters between its quotes. | runs |
| 1.7 | [a-template-over-lines-drops-common-indentation.kav](a-template-over-lines-drops-common-indentation.kav) | A template over lines loses the common indentation; deeper lines keep the rest of theirs. | runs |
| 1.7 | [a-template-over-lines-keeps-empty-lines.kav](a-template-over-lines-keeps-empty-lines.kav) | Empty lines stay, and a line of only spaces doesn't count for the common indentation. | runs |
| 1.7 | [a-template-over-lines-may-be-indented-with-tabs.kav](a-template-over-lines-may-be-indented-with-tabs.kav) | The indentation removed from a template over lines may be tabs or spaces, the same on every line. | runs |
| 1.7 | [a-template-over-lines-is-indented-the-same-way.kav](a-template-over-lines-is-indented-the-same-way.kav) | A line whose indentation uses other characters than the other lines' (a tab among spaces) is a compile error at that line. | compile error |
| 1.7 | [a-template-line-of-only-a-value.kav](a-template-line-of-only-a-value.kav) | A line of a template over lines may hold only a `{…}`. | runs |
| 1.7 | [json-over-lines-in-a-template.kav](json-over-lines-in-a-template.kav) | JSON over lines is written with `\{` for a brace, and decodes through `json`. | runs |
| 1.7 | [a-template-over-lines-reads-escapes.kav](a-template-over-lines-reads-escapes.kav) | A template over lines reads `` \` ``, `\\` and `\{`. | runs |
| 1.7 | [quotes-in-a-template-over-lines.kav](quotes-in-a-template-over-lines.kav) | `"` and `'` in a template over lines need no escape. | runs |
| 1.7 | [a-template-over-lines-is-an-argument-and-a-result.kav](a-template-over-lines-is-an-argument-and-a-result.kav) | A template over lines can be given to a function and returned from one. | runs |
| 1.7 | [f-strings-are-not-kavach.kav](f-strings-are-not-kavach.kav) | `f"…"` is a compile error that says a template is written in backticks. | compile error |
| 1.4 | [locals-only-after-let.kav](locals-only-after-let.kav) | A local variable can be used only after its `const`. | compile error |
| 1.4 | [no-duplicate-name-in-scope.kav](no-duplicate-name-in-scope.kav) | A name must not be declared twice in the same scope. | compile error |
| 1.4 | [no-overloading.kav](no-overloading.kav) | Two functions can't share a name: Kavach has no overloading. | compile error |
| 1.4 | [unknown-name.kav](unknown-name.kav) | Using a name that was never declared is a compile error. | compile error |
| 1.4 | [var-can-change.kav](var-can-change.kav) | A `let` binding can be changed. | runs |
| 1.5 | [types-use-pascal-case.kav](types-use-pascal-case.kav) | Type names must be PascalCase. | compile error |
| 1.5 | [unicode-names.kav](unicode-names.kav) | Names may use letters from any Unicode script. | runs |
| 1.5 | [variables-use-snake-case.kav](variables-use-snake-case.kav) | Variable names must be snake_case. | compile error |
| 1.5 | [capital-names-in-a-const-are-variants.kav](capital-names-in-a-const-are-variants.kav) | A capitalized name in a pattern is a variant: `const COUNT = 10` is an error saying to write `count`. | compile error |
| 1.7 | [decimal-literal-from-context.kav](decimal-literal-from-context.kav) | A number literal takes its type from context, so a Decimal literal is exact. | runs |
| 1.7 | [integer-literals.kav](integer-literals.kav) | Integer literals may use `_` separators, hex (0x), octal (0o) and binary (0b). | runs |
| 1.7 | [multi-line-string.kav](multi-line-string.kav) | Text over lines leaves out the line break after its opening backtick, and the one before a closing backtick on its own line. | runs |
| 1.7 | [a-quoted-string-is-plain.kav](a-quoted-string-is-plain.kav) | A string in quotes has no escapes and fills nothing in. | runs |
| 1.7 | [a-quoted-string-that-looks-like-a-template-warns.kav](a-quoted-string-that-looks-like-a-template-warns.kav) | `"Hello, {name}"` with `name` in scope, or `"a\nb"`, warns to use backticks; a path or a pattern doesn't. | warning |
| 1.7 | [other-languages-fill-ins-warn.kav](other-languages-fill-ins-warn.kav) | `"$name"` and `"\(name)"` in quotes, and `` `${name}` `` in a template, warn with the Kavach form. | warning |
| 1.7 | [r-strings-are-not-kavach.kav](r-strings-are-not-kavach.kav) | `r"…"` is a compile error that says to drop the `r`. | compile error |
| 1.7 | [a-template-spans-lines.kav](a-template-spans-lines.kav) | A template whose text starts on the next line spans lines, and fills in `{…}` there. | runs |
| 1.7 | [string-escapes.kav](string-escapes.kav) | Templates read the escapes \` \\ \{ and \u{…}; a `"` needs none. | runs |
| 1.7 | [string-interpolation.kav](string-interpolation.kav) | Any expression inside {} in a template is inserted; \{ is a literal brace. | runs |
| 1.7 | [interpolation-closes-on-its-line.kav](interpolation-closes-on-its-line.kav) | In a one-line template, a `{` must close on its line: `` `{` `` is one error at the `{`. | compile error |
| 1.7 | [interpolation-of-only-text-warns.kav](interpolation-of-only-text-warns.kav) | A `{…}` holding only text warns: `` t == `{" or t == "}` `` is a single template. | warning |
| 1.7 | [negative-literals-reach-the-minimum.kav](negative-literals-reach-the-minimum.kav) | A minus before a whole-number literal belongs to it: `-128` is an `Int8`. | runs |
| 1.8 | [a-value-between-angles-is-read-as-a-type-argument.kav](a-value-between-angles-is-read-as-a-type-argument.kav) | `x < y > (z)` is a call with a type argument; with `y` a value, the one error says how to compare. | compile error |
| 1.8 | [assignment-is-a-statement.kav](assignment-is-a-statement.kav) | Assignment is a statement, not an expression. | compile error |
| 1.8 | [integer-division-truncates.kav](integer-division-truncates.kav) | Int / Int is an Int, truncated. | runs |
| 1.8 | [the-smallest-number-divided-by-itself-is-one.kav](the-smallest-number-divided-by-itself-is-one.kav) | Division by a signed type's smallest value truncates too: it divided by itself is 1, anything else 0. | runs |
| 1.8 | [a-remainder-of-an-unsigned-number-is-exact.kav](a-remainder-of-an-unsigned-number-is-exact.kav) | `%` keeps its meaning for every value of an unsigned type, those in the top half of its range too. | runs |
| 1.8, 3.10 | [a-remainder-works-out-its-divisor.kav](a-remainder-works-out-its-divisor.kav) | `a % b` works out `b` even when `a` is smaller than it: a conversion in `b` that doesn't fit panics. | panic |
| 1.8 | [remainders-of-a-loop-counter.kav](remainders-of-a-loop-counter.kav) | `i % n` of a counted loop's counter is its remainder in every round, from any start, with `continue`, `break` and nested loops. | runs |
| 1.8 | [operator-precedence.kav](operator-precedence.kav) | Operators follow the precedence table: * before +, not before and, ?? lowest. | runs |
| 1.8 | [equality-compares-contents.kav](equality-compares-contents.kav) | `==` compares contents at every depth; maps and sets ignore order, lists keep it. | runs |
| 1.8 | [functions-cant-be-compared.kav](functions-cant-be-compared.kav) | `==` and `!=` on two functions, named or lambdas, are a compile error. | compile error |
| 1.8 | [values-holding-functions-cant-be-compared.kav](values-holding-functions-cant-be-compared.kav) | `==` and `!=` on values that hold a function (records, unions, lists, dicts, tuples, optionals) are a compile error. | compile error |
| 1.8 | [a-generic-compare-cant-take-a-function.kav](a-generic-compare-cant-take-a-function.kav) | A generic function that compares its `T` with `==` or `!=` can't be given a type that holds a function: the call is the compile error, naming the field, and so is a call through another generic function that passes `T` on. | compile error |
| 1.8 | [a-generic-types-compare-cant-take-a-function.kav](a-generic-types-compare-cant-take-a-function.kav) | A generic type whose method compares its `T` with `==` or `!=` can't be given a type that holds a function: the value made, the static function called or the type written is the compile error, and so is a generic function that passes `T` on. | compile error |
| 1.8 | [a-function-may-be-compared-with-none.kav](a-function-may-be-compared-with-none.kav) | An optional function may be compared with `none`: that asks whether a value is there, not which function it is. | runs |
| 1.8 | [comparisons-chain.kav](comparisons-chain.kav) | `a < b < c` is `a < b and b < c`, each operand once, stopping at the first false pair. | runs |
| 1.8, 2.16 | [a-chain-needs-values-with-an-order.kav](a-chain-needs-values-with-an-order.kav) | Each pair of a chain is checked as it is alone: a type with no order, or whose `<` gives no `Bool`, can't be in one. | compile error |
| 1.8, 2.16 | [a-chain-on-a-comparable-type-calls-its-compare.kav](a-chain-on-a-comparable-type-calls-its-compare.kav) | A chain of comparisons on a type with `Comparable` calls its `compare` for each pair, as `a op1 b and b op2 c` does. | runs |
| 1.8, 14.2 | [values-with-an-order.kav](values-with-an-order.kav) | Numbers, text, characters, `Bool` and tuples have an order: text by code point, `false` before `true`, tuples item by item; `sort_by` takes such a key. | runs |
| 1.8 | [records-have-no-order.kav](records-have-no-order.kav) | A record has no order: `<` on two records is a compile error. | compile error |
| 1.8 | [power.kav](power.kav) | `a ** b` is a power: right to left, tighter than a minus on its left. | runs |
| 1.8, 5.6 | [power-overflow-panics.kav](power-overflow-panics.kav) | A whole-number power that doesn't fit its type panics. | panic |
| 1.8 | [power-negative-exponent-panics.kav](power-negative-exponent-panics.kav) | A whole number to a negative power panics. | panic |
| 1.8 | [compound-assignment-for-bits.kav](compound-assignment-for-bits.kav) | `&= \|= ^= <<= >>=` change a variable as `x = x op v` would. | runs |
| 1.8 | [default-groups-to-the-right.kav](default-groups-to-the-right.kav) | `a ?? b ?? c` is `a ?? (b ?? c)`: the first value present wins, and `b` may be an optional too. | runs |
| 1.8 | [compound-assignment-checks-its-operator.kav](compound-assignment-checks-its-operator.kav) | `x op= v` is checked as `x op v` is. | compile error |
| 1.8, 2.2, 2.7 | [a-short-form-is-refused-where-its-long-form-is.kav](a-short-form-is-refused-where-its-long-form-is.kav) | `x op= v` is refused wherever `x = x op v` is: on an optional, `@=` on numbers, and a division by a written zero. | compile error |
| 1.8 | [shifts-move-bits.kav](shifts-move-bits.kav) | `<<` and `>>` shift bits; `>>` keeps the sign. | runs |
| 1.8, 5.6 | [shift-overflow-panics.kav](shift-overflow-panics.kav) | `a << n` panics when the result doesn't fit. | panic |
| 1.8, 5.6 | [shift-by-width-panics.kav](shift-by-width-panics.kav) | Shifting by a negative amount or by the width or more panics. | panic |
| 1.8 | [a-known-loop-that-always-panics-is-an-error.kav](a-known-loop-that-always-panics-is-an-error.kav) | In a `for` over known numbers that can't leave early, a statement that always runs is checked for the loop's values: an index past the end. | compile error |
| 1.8 | [a-known-loop-that-divides-by-zero-is-an-error.kav](a-known-loop-that-divides-by-zero-is-an-error.kav) | A `for` over known numbers whose first round divides by 0 is a compile error. | compile error |
| 1.8, 7.7 | [a-known-loop-that-breaks-a-require-is-an-error.kav](a-known-loop-that-breaks-a-require-is-an-error.kav) | A `for` over known numbers that passes a function a value its `require` refuses is a compile error, naming the first such value. | compile error |
| 1.8 | [a-known-loop-that-adds-past-its-type-is-an-error.kav](a-known-loop-that-adds-past-its-type-is-an-error.kav) | `t += c` in a `for` over known numbers that carries `t` past its type is a compile error, naming the round that does. | compile error |
| 1.8 | [a-known-loop-that-takes-past-its-type-is-an-error.kav](a-known-loop-that-takes-past-its-type-is-an-error.kav) | `t -= c` in a `for` over known numbers that carries `t` below its type is a compile error, naming the round that does. | compile error |
| 1.8 | [a-known-value-through-a-conversion-is-checked.kav](a-known-value-through-a-conversion-is-checked.kav) | A known whole number converted to a whole-number type it fits stays known: `Int8(i) * 2` in a `for` over known numbers is a compile error at the first round that overflows. | compile error |
| 1.8 | [a-known-overflow-in-an-operator-method-is-an-error.kav](a-known-overflow-in-an-operator-method-is-an-error.kav) | A whole number's method that is an operator (`add`, `neg`, `abs`, `pow`), given known values that always make it panic, is a compile error, as the operator is. | compile error |
| 1.8 | [a-loop-that-may-not-reach-a-round-is-not-assumed.kav](a-loop-that-may-not-reach-a-round-is-not-assumed.kav) | A `for` that can leave early, a statement in an `if`, an inner loop that may not run, or a range that fits gets no compile error. | runs |
| 1.8 | [a-let-that-always-overflows-is-an-error.kav](a-let-that-always-overflows-is-an-error.kav) | A `let` set to known values, with nothing between that may change it, is checked as a `const` is. | compile error |
| 1.8 | [a-let-a-branch-or-loop-may-change-is-not-assumed.kav](a-let-a-branch-or-loop-may-change-is-not-assumed.kav) | A `let` a branch, a loop or a lambda may set, an `if` tests, or an `inout` call may change, is not assumed known. | runs |
| 1.8 | [arithmetic-that-always-panics-is-an-error.kav](arithmetic-that-always-panics-is-an-error.kav) | `+ - *` of known values whose result doesn't fit the type is a compile error. | compile error |
| 1.8 | [minus-power-and-shift-of-known-values-are-errors.kav](minus-power-and-shift-of-known-values-are-errors.kav) | A unary `-`, `**` or a shift of known values that always panics is a compile error. | compile error |
| 1.8 | [an-optional-compares-with-its-value-type.kav](an-optional-compares-with-its-value-type.kav) | `found == 5` with `found: Int?` is true only when it holds 5. | runs |
| 1.8, 2.7 | [unwrap-of-a-known-none-is-an-error.kav](unwrap-of-a-known-none-is-an-error.kav) | `.unwrap()` on a value the compiler knows is `none` always panics, so it is a compile error. | compile error |
| 1.8 | [unwrap-of-a-none-that-may-change-is-not-assumed.kav](unwrap-of-a-none-that-may-change-is-not-assumed.kav) | An optional set to `none` is known no more after a branch or a loop that may set it, nor where an `if` tests it, so `.unwrap()` there gets no compile error. | runs |
| 1.8 | [division-by-a-known-zero-is-an-error.kav](division-by-a-known-zero-is-an-error.kav) | A whole-number division or remainder by a known `0` is a compile error. | compile error |
| 1.8 | [index-past-a-known-end-is-an-error.kav](index-past-a-known-end-is-an-error.kav) | An index outside a list whose length is known is a compile error. | compile error |
| 1.8 | [uneven-whole-literal-division-warns.kav](uneven-whole-literal-division-warns.kav) | `/` between two whole-number literals that don't divide evenly gives a warning. | warning |
| 1.8, 2.1 | [a-fraction-lost-before-it-is-used-warns.kav](a-fraction-lost-before-it-is-used-warns.kav) | Converting a division of whole numbers to a float or a `Decimal`, and multiplying by a division that a `Decimal` with places rounds, give a warning that shows what to write; no result changes. | warning |
| 1.8, 2.1 | [a-fraction-kept-until-it-is-used-gives-no-warning.kav](a-fraction-kept-until-it-is-used-gives-no-warning.kav) | A whole part that is meant, a plain `Decimal`, a known rate that fits its places and a division done last give no warning about a lost fraction. | runs |
| 1.8 | [uneven-written-division-beside-a-decimal-is-an-error.kav](uneven-written-division-beside-a-decimal-is-an-error.kav) | Two written whole numbers that don't divide evenly are an error beside a `Decimal`, where one is expected, and in generic code: the message shows the exact number, or a division that says what it divides. | compile error |
| 1.8, 2.1 | [a-written-division-with-one-meaning-is-allowed.kav](a-written-division-with-one-meaning-is-allowed.kav) | A division of written numbers that comes out even, or with a point in it, is a `Decimal` beside one; a whole-number one stays whole; and generic code may divide a `T`. | runs |
| 1.8 | [logic-is-written-in-words.kav](logic-is-written-in-words.kav) | `!ready` is a compile error that says to write `not`. | compile error |
| 1.8 | [lists-bytes-and-rings-have-an-order.kav](lists-bytes-and-rings-have-an-order.kav) | Lists, rings and `Bytes` compare item by item, the shorter first when one runs out; lists of lists sort. | runs |
| 1.9 | [blocks-are-expressions.kav](blocks-are-expressions.kav) | A block has the value of its last expression. | runs |
| 1.11 | [values-print-like-literals.kav](values-print-like-literals.kav) | print shows values the way they are written in code. | runs |
| 1.12 | [destructuring-lists.kav](destructuring-lists.kav) | Lists come apart by position: missing items are `none` or their default; `...rest`; `_`. | runs |
| 1.12 | [destructuring-a-const-list-gives-plain-types.kav](destructuring-a-const-list-gives-plain-types.kav) | A `const` set to a list literal is taken apart as the literal is: the names have the items' own types. | runs |
| 1.12 | [destructuring-records.kav](destructuring-records.kav) | Records come apart by field name, renamed or with a default for a `T?` field. | runs |
| 1.12 | [destructuring-maps.kav](destructuring-maps.kav) | Dicts come apart by key, in braces as a dict is written; a bare name is a text key. | runs |
| 1.12 | [destructuring-nests.kav](destructuring-nests.kav) | Patterns nest; inside a part that may be missing, names are `none` unless they have defaults. | runs |
| 1.12 | [destructuring-needs-the-field.kav](destructuring-needs-the-field.kav) | A record pattern names only fields the record has. | compile error |
| 1.12, 8.7 | [destructuring-keeps-secrets.kav](destructuring-keeps-secrets.kav) | A name taken from a `secret` field is a secret. | compile error |
| 1.12 | [destructuring-by-a-record-pattern.kav](destructuring-by-a-record-pattern.kav) | A record pattern with its type's name takes a record apart in `const` and `let`, also inside a tuple or another record pattern. | runs |
| 1.12 | [destructuring-refuses-a-pattern-that-may-not-match.kav](destructuring-refuses-a-pattern-that-may-not-match.kav) | A pattern that may not match (a variant, a literal, a range, `none`, `ok(…)`, `err(…)`, a record pattern on an optional) can't go in `const` or `let`. | compile error |
| 1.12 | [list-patterns-are-not-for-match.kav](list-patterns-are-not-for-match.kav) | List and record patterns go in `const` and `let`, not `match`. | compile error |
| 1.13 | [module-constants-are-read-by-functions.kav](module-constants-are-read-by-functions.kav) | A top-level `const` is a module constant every function of the file reads, worked out before `main`. | runs |
| 1.13 | [module-constants-use-no-capability.kav](module-constants-use-no-capability.kav) | A module constant can't use a capability. | compile error |
| 1.13 | [module-constant-panics-before-main.kav](module-constant-panics-before-main.kav) | A module constant that panics stops the program before `main`. | panic |
| 1.13, 1.3 | [script-constants-may-use-capabilities.kav](script-constants-may-use-capabilities.kav) | A script's `const` that uses a capability is one of its statements; plain constants stay module constants. | runs |
| 1.13 | [functions-read-no-script-statement.kav](functions-read-no-script-statement.kav) | A function can't read a script's `const` that uses a capability. | compile error |
| 1.13, 1.4, 10.1 | [unused-pub-constants-are-warned.kav](unused-pub-constants-are-warned.kav) | A module constant nothing reads gets a warning, a `pub` one too when nothing in its package reads it. | warning |
| 1.3 | [statements-outside-main-are-an-error.kav](statements-outside-main-are-an-error.kav) | In a file with `fn main`, a statement outside `main` is a compile error, as it would never run; a top-level `const` is still a module constant. | compile error |
| 1.3 | [main-takes-no-parameters.kav](main-takes-no-parameters.kav) | `main` takes no parameters: a program reads its arguments with `cli.args()`. | compile error |
| 1.11 | [text-in-collections-shows-as-written.kav](text-in-collections-shows-as-written.kav) | Text inside a collection shows as written, combining marks too; only quotes, backslashes, line breaks, tabs, and control and invisible characters are escaped. | runs |
| 1.7 | [a-carriage-return-escape.kav](a-carriage-return-escape.kav) | `\r` in a template is a carriage return, one character, as protocols ending lines with `\r\n` need. | runs |
| 1.8, 2.16, 14.2 | [a-comparable-type-sorts.kav](a-comparable-type-sorts.kav) | A program's own type with `Comparable` has an order: `sort`, `min` and `max` use its `compare`, as `<` does. | runs |
| 1.8, 14.2 | [a-comparable-key-sorts-by-its-compare.kav](a-comparable-key-sorts-by-its-compare.kav) | A `Comparable` key orders `sort_by`, `min_by` and `max_by` by its `compare`; equal keys keep their order. | runs |
| 1.8, 2.16 | [a-generic-comparable-type-sorts.kav](a-generic-comparable-type-sorts.kav) | A generic type with `Comparable` sorts by its `compare`, made for its type arguments. | runs |
| 1.8, 14.2 | [a-type-without-an-order-cannot-be-sorted.kav](a-type-without-an-order-cannot-be-sorted.kav) | A list of a type `<` doesn't compare can't be sorted. | compile error |
| 1.8 | [sets-and-maps-have-no-order.kav](sets-and-maps-have-no-order.kav) | A set or a map has no order, so comparing two with `<` is a compile error. | compile error |
| 1.11 | [collections-print-like-literals.kav](collections-print-like-literals.kav) | Collections print as they are written: text items quoted, nested items in their own form, an empty list `[]`, an empty map `[:]`. | runs |
| 1.11 | [decimals-print-every-digit-they-keep.kav](decimals-print-every-digit-they-keep.kav) | A `Decimal` prints all its digits, keeping its scale, alone, in text and inside collections and records. | runs |
| 1.12 | [const-tuple-names-cannot-change.kav](const-tuple-names-cannot-change.kav) | Names taken from a tuple with `const` never change; with `let` they are variables. | compile error |
| 1.4 | [a-hiding-let-warns-in-every-scope.kav](a-hiding-let-warns-in-every-scope.kav) | A never-used variable that hides an outer `let` of the same name gets the hiding warning in any inner scope: `if`, `while`, a plain block and a lambda; one that is used gets none. | warning |
| 1.4 | [a-hiding-name-is-made-from-the-outer-one.kav](a-hiding-name-is-made-from-the-outer-one.kav) | A local can be used only after its `const` or `let`, so the value that makes a hiding name reads the outer one; changing the outer name inside a scope, without `let`, changes it for good. | runs |
| 1.4, 1.12 | [a-hiding-pattern-name-warns.kav](a-hiding-pattern-name-warns.kav) | The hiding warning covers every kind of never-used variable: a name a pattern takes, and a `const`, that hide an outer `let` get it too. | warning |
| 1.4, 1.5 | [a-long-name-given-twice-is-refused.kav](a-long-name-given-twice-is-refused.kav) | A name declared twice in one scope is refused however long it is. | compile error |
| 1.4 | [a-name-cannot-read-itself.kav](a-name-cannot-read-itself.kav) | A local can be used only after its `const` or `let`, so its own value can't read it. | compile error |
| 1.4 | [a-name-ends-with-its-block.kav](a-name-ends-with-its-block.kav) | A name declared in a block can't be used after the block: it is not declared there. | compile error |
| 1.4, 1.9 | [every-inner-scope-may-reuse-a-name.kav](every-inner-scope-may-reuse-a-name.kav) | Every inner scope (a plain block, `if`, `else`, `while`, `for`, a `match` arm, a lambda) may reuse an outer name; the outer name keeps its value after it. | runs |
| 1.4, 4.2 | [if-let-names-never-change.kav](if-let-names-never-change.kav) | The name `if let` binds never changes: assigning to it is a compile error. | compile error |
| 1.4, 1.5 | [long-names-are-compared-in-full.kav](long-names-are-compared-in-full.kav) | Two names that differ only in their last character are two names, however long, for `const`, `let`, fields and functions. | runs |
| 1.4, 1.12 | [no-duplicate-name-across-pattern-and-let.kav](no-duplicate-name-across-pattern-and-let.kav) | A name a pattern took can't be declared again by a `let` in the same scope. | compile error |
| 1.4, 1.12 | [no-duplicate-name-in-one-pattern.kav](no-duplicate-name-in-one-pattern.kav) | One pattern must not take the same name twice: it would declare it twice in one scope. | compile error |
| 1.4, 1.12 | [underscore-names-are-unused-on-purpose.kav](underscore-names-are-unused-on-purpose.kav) | A name starting with `_` (or `_` alone) is unused on purpose: it gets no warning in any binding place, while a plain unused name beside it does. | warning |
| 1.4, 1.12 | [unused-pattern-names-warn.kav](unused-pattern-names-warn.kav) | A name a pattern takes (from a list, a record, a map, a tuple, a nested pattern, or `...rest`) that is never used gets a warning, while the names used beside it get none. | warning |
| 1.4 | [unused-variables-warn.kav](unused-variables-warn.kav) | A `const`, a `let`, a `for` variable or a `catch` name that is never used gets a warning, and the program still runs. | warning |
| 1.4 | [unused-parameters-warn.kav](unused-parameters-warn.kav) | A function or method parameter that the function never reads gets a warning, and the program still runs. | warning |
| 1.4 | [underscore-parameters-are-unused-on-purpose.kav](underscore-parameters-are-unused-on-purpose.kav) | A parameter named `_` or starting with `_` gets no warning, while a plain unused one beside it does. | warning |
| 1.4, 2.8 | [interface-methods-keep-unused-parameters.kav](interface-methods-keep-unused-parameters.kav) | A method that implements an interface gets no warning for a parameter it never reads; another method of the same type does. | warning |
| 1.4, 2.16 | [operator-methods-keep-unused-parameters.kav](operator-methods-keep-unused-parameters.kav) | A method that implements an operator interface gets no warning for a parameter it never reads. | warning |
| 1.4, 3.4 | [a-function-used-as-a-value-keeps-unused-parameters.kav](a-function-used-as-a-value-keeps-unused-parameters.kav) | A function used as a value gets no warning for a parameter it never reads; a function only called does. | warning |
| 1.4, 3.3 | [a-parameter-read-in-a-lambda-is-used.kav](a-parameter-read-in-a-lambda-is-used.kav) | A parameter read only inside a lambda in the body is used. | warning |
| 1.4, 7.1, 7.2 | [a-parameter-read-in-a-contract-is-used.kav](a-parameter-read-in-a-contract-is-used.kav) | A parameter read only in a `require` or an `ensure` is used. | warning |
| 1.4, 10.15 | [a-literal-check-function-keeps-unused-parameters.kav](a-literal-check-function-keeps-unused-parameters.kav) | A function a `literal` names as its `check` or `param` gets no warning for a parameter it never reads. | warning |
| 1.4, 8.3 | [agent-handlers-keep-unused-parameters.kav](agent-handlers-keep-unused-parameters.kav) | An agent's `on` handler gets no warning for a parameter it never reads; a plain function does. | warning |
| 1.4, 15.1 | [gpu-functions-keep-unused-parameters.kav](gpu-functions-keep-unused-parameters.kav) | A `gpu fn` gets no warning for a parameter it never reads. | warning |
| 1.4, 1.6 | [var-is-not-kavach.kav](var-is-not-kavach.kav) | `var` is not Kavach: writing it is a compile error that says to write `let`. | compile error |
| 1.5 | [functions-use-snake-case.kav](functions-use-snake-case.kav) | Function names must be snake_case. | compile error |
| 1.5 | [mixed-script-names-warn.kav](mixed-script-names-warn.kav) | A name that mixes letters from different scripts (a Latin `a` beside a Cyrillic `а`) gets a warning; a name written fully in one script gets none. | warning |
| 1.5 | [names-do-not-start-with-a-digit.kav](names-do-not-start-with-a-digit.kav) | A name is made of letters, digits and `_`, and must not start with a digit. | compile error |
| 1.5, 1.4 | [names-have-no-length-limit.kav](names-have-no-length-limit.kav) | A name has no length limit: 1,000-character names work for module constants, types, fields, functions, parameters, `const`, `let`, lambda parameters, patterns and `for` variables, in any script. | runs |
| 1.5, 1.6 | [names-may-begin-with-a-keyword.kav](names-may-begin-with-a-keyword.kav) | A name that starts with a keyword, or holds one, is an ordinary name for `const` and `let`. | runs |
| 1.5, 1.12 | [pattern-names-use-snake-case.kav](pattern-names-use-snake-case.kav) | A name a pattern takes is a variable, so it must be snake_case too. | compile error |
| 1.5 | [short-names-with-digits-and-underscores.kav](short-names-with-digits-and-underscores.kav) | One-letter names, names with digits after the first character, and names with `_` anywhere are names for `const` and `let`. | runs |
| 1.6 | [a-keyword-is-not-a-name.kav](a-keyword-is-not-a-name.kav) | A keyword can't be used as a name. | compile error |
| 1.6, 1.4 | [contextual-keywords-are-names-elsewhere.kav](contextual-keywords-are-names-elsewhere.kav) | Contextual keywords are ordinary names outside their place: `const` and `let` may use them and change them. | runs |
| 1.6 | [a-keyword-cant-name-a-function.kav](a-keyword-cant-name-a-function.kav) | A keyword used as a function's name is one error, at the name. | compile error |
| 1.6 | [a-keyword-cant-name-a-parameter.kav](a-keyword-cant-name-a-parameter.kav) | A keyword used as a parameter's name is one error, at the name. | compile error |
| 1.6 | [test-is-a-name-outside-a-test-block.kav](test-is-a-name-outside-a-test-block.kav) | `test` is a keyword only where a test block starts: elsewhere it names a function, a constant, a parameter or a field. | runs |
| 1.6, 11.8 | [a-test-block-beside-a-function-named-test.kav](a-test-block-beside-a-function-named-test.kav) | A test block still starts with `test` when a function is named `test` too. | tests pass |
| 1.8 | [long-expressions-compile.kav](long-expressions-compile.kav) | An expression has no length limit: a chain of 300 `+` terms compiles and runs. | runs |
| 1.12 | [a-name-with-a-default-is-never-none.kav](a-name-with-a-default-is-never-none.kav) | A pattern name with a default has the plain type `T`, so a `let` made that way can't be set to `none`. | compile error |
| 1.12 | [a-short-list-literal-leaves-names-optional.kav](a-short-list-literal-leaves-names-optional.kav) | A list literal with fewer items than the pattern has names leaves the names without an item `none`. | runs |
| 1.12, 1.4 | [destructured-const-field-cannot-change.kav](destructured-const-field-cannot-change.kav) | A record a `const` takes from a field is a constant: setting one of its fields is a compile error. | compile error |
| 1.12, 1.4 | [destructured-const-item-cannot-change.kav](destructured-const-item-cannot-change.kav) | A list a `const` takes from a field is a constant: setting an item of it, or of a list inside it, is a compile error. | compile error |
| 1.12, 1.4 | [destructured-const-names-cannot-be-reassigned.kav](destructured-const-names-cannot-be-reassigned.kav) | Names a `const` takes from a list are constants: assigning to one is a compile error. | compile error |
| 1.12, 1.4 | [destructured-const-names-cannot-use-compound-assignment.kav](destructured-const-names-cannot-use-compound-assignment.kav) | Names a `const` takes from a record are constants: `+=` on one is a compile error. | compile error |
| 1.12, 1.4 | [destructured-const-rest-cannot-push.kav](destructured-const-rest-cannot-push.kav) | A `...rest` list a `const` takes is a constant: calling `push` on it is a compile error. | compile error |
| 1.12, 6.1 | [destructured-let-names-can-change.kav](destructured-let-names-can-change.kav) | With `let`, every name a pattern takes is a variable: a name with a default, a `...rest`, a map name and a nested record can all change, and the value taken apart stays as it was. | runs |
| 1.12, 6.1, 3.3 | [destructured-names-are-copies.kav](destructured-names-are-copies.kav) | A name a `let` pattern takes is a value of its own: changing it later doesn't change a copy put in another variable, a list or a lambda before. | runs |
| 1.12 | [pattern-names-without-a-default-are-optional.kav](pattern-names-without-a-default-are-optional.kav) | A name a list pattern takes without a default is `T?`, so it can't be used as a plain `T`. | compile error |
| 1.12 | [rest-comes-last.kav](rest-comes-last.kav) | `...rest` may only be the last name of a list pattern. | compile error |
| 1.13, 1.4 | [a-local-may-hide-a-module-constant.kav](a-local-may-hide-a-module-constant.kav) | A function's body is an inner scope, so a local may reuse a module constant's name; other functions still read the constant. | runs |
| 1.13 | [a-module-constant-that-can-fail-needs-catch.kav](a-module-constant-that-can-fail-needs-catch.kav) | A module constant's value can't use anything that can fail without `catch`: it is worked out before `main`. | compile error |
| 1.13, 1.3 | [a-top-level-let-is-a-script-statement.kav](a-top-level-let-is-a-script-statement.kav) | In a script, a top-level `let`, and a `const` that names several values at once, are statements of `main`, run in their place; a plain `const` stays a module constant. | runs |
| 1.13 | [functions-read-no-top-level-let.kav](functions-read-no-top-level-let.kav) | A top-level `let` is a statement of `main`, not a module constant, so a function can't read it. | compile error |
| 1.13 | [functions-read-no-top-level-tuple-const.kav](functions-read-no-top-level-tuple-const.kav) | A top-level `const` that names several values at once is a statement of `main`, not a module constant, so a function can't read its names. | compile error |
| 1.13 | [module-constants-are-read-everywhere.kav](module-constants-are-read-everywhere.kav) | A module constant can be read by other constants, by lambdas (in a constant, in a function, in `main`), by a value a `catch` gives, and inside nested scopes. | runs |
| 1.13, 2.6, 2.7, 2.15 | [a-module-constant-has-its-written-type.kav](a-module-constant-has-its-written-type.kav) | A module constant has the type written for it: a value of `Int?`, an inline union or an interface, made from a plain one, is read as that type. | runs |
| 1.13 | [module-constants-are-worked-out-in-order.kav](module-constants-are-worked-out-in-order.kav) | Module constants are worked out before `main`, in the order they are written, so a panic in the first one written comes first. | panic |
| 1.13 | [a-constants-lambda-names-a-constant-below-it.kav](a-constants-lambda-names-a-constant-below-it.kav) | A lambda in a module constant may name a constant written below it, and has the types it would have above it. | runs |
| 1.13, 1.4 | [module-constants-cannot-be-assigned.kav](module-constants-cannot-be-assigned.kav) | A module constant's value never changes: assigning to it in a function is a compile error. | compile error |
| 1.13, 1.4 | [module-constants-cannot-push.kav](module-constants-cannot-push.kav) | A module constant's value never changes: calling a changing method such as `push` on it is a compile error. | compile error |
| 1.13, 1.5 | [module-constants-use-snake-case.kav](module-constants-use-snake-case.kav) | A module constant's name is snake_case, as any value's: `maxCount` is an error. | compile error |
| 1.13, 1.5 | [constants-named-like-variants-get-one-error.kav](constants-named-like-variants-get-one-error.kav) | `const SAVE = …` at the top level gets one error, at its name, saying to write `save`; its reads get none. | compile error |
| 1.11 | [a-type-shows-as-its-display-gives.kav](a-type-shows-as-its-display-gives.kav) | A type implementing `Display` prints as its `display()` gives: with `print`, in interpolation, with `String(v)`, and inside collections and other records. | runs |
| 1.11 | [a-record-with-no-fields-prints-its-name.kav](a-record-with-no-fields-prints-its-name.kav) | A record with no fields prints its name alone, as a variant with no fields does, inside a list too. | runs |
| 1.4 | [underscore-throws-a-value-away.kav](underscore-throws-a-value-away.kav) | `_` alone is not a name: it throws a value away, may be written any number of times, and reading it is a compile error. | compile error |
| 1.13 | [an-unread-module-constant-is-left-out.kav](an-unread-module-constant-is-left-out.kav) | A module constant nothing reads is left out: it isn't worked out before `main`, so its panic never happens. | warning |
| 1.13, 10.15 | [module-constants-from-tagged-literal-values.kav](module-constants-from-tagged-literal-values.kav) | A module constant from a tagged literal whose checker gives the value is made from constants at each read: no checking or reading of its text. | runs |
| 1.13 | [module-constants-cannot-hold-shared.kav](module-constants-cannot-hold-shared.kav) | A module constant can't hold a `Shared`: the error says to create it in `main` and pass it on. | compile error |
| 1.13 | [module-constants-cannot-hold-state-inside.kav](module-constants-cannot-hold-state-inside.kav) | A module constant can't hold a `Shared`, a task, a channel or a `Drop` value anywhere inside it: a record's field, a list, an optional. | compile error |
| 1.13 | [module-constants-cannot-hide-state-in-a-function.kav](module-constants-cannot-hide-state-in-a-function.kav) | A module constant can't hold a function, or a value behind an interface, that keeps a `Shared`, a task, a channel or a `Drop` value: the type doesn't show it, so the compiler follows how the value is made. | compile error |
| 1.13 | [module-constants-may-hold-functions.kav](module-constants-may-hold-functions.kav) | A module constant may hold a function that keeps no state, also one that makes a `Shared` each time it is called, or that is made with the help of one. | runs |
| 1.13 | [a-module-constant-is-made-in-the-type-written.kav](a-module-constant-is-made-in-the-type-written.kav) | A module constant's value is put into the type written for it, an optional, a union or an interface, as a local constant's is. | runs |
| 1.14 | [tuple-assignment-sets-several-places.kav](tuple-assignment-sets-several-places.kav) | `(p, q) = (v, w)` sets several places at once: names, items, fields and dict entries. | runs |
| 1.14 | [tuple-assignment-sets-tuple-fields.kav](tuple-assignment-sets-tuple-fields.kav) | A tuple field of a `let` tuple is a place a tuple assignment can set. | runs |
| 1.14 | [tuple-assignment-sets-own-type-items.kav](tuple-assignment-sets-own-type-items.kav) | An item of a program's own type is a place a tuple assignment can set, through `IndexSet`. | runs |
| 1.14 | [tuple-assignment-takes-any-tuple-value.kav](tuple-assignment-takes-any-tuple-value.kav) | The right side may be any value whose type is a tuple, and tuples nest on both sides. | runs |
| 1.14 | [tuple-assignment-works-out-the-right-side-first.kav](tuple-assignment-works-out-the-right-side-first.kav) | Every value on the right is worked out before any place on the left is set. | runs |
| 1.14 | [tuple-assignment-sets-places-in-order.kav](tuple-assignment-sets-places-in-order.kav) | The places are set left to right, each worked out when it is set. | runs |
| 1.14 | [tuple-assignment-needs-one-value-per-place.kav](tuple-assignment-needs-one-value-per-place.kav) | The right side has one value for each place; another number is a compile error. | compile error |
| 1.14 | [tuple-assignment-values-must-fit.kav](tuple-assignment-values-must-fit.kav) | Each value must fit its place, as for `=`. | compile error |
| 1.14 | [tuple-assignment-keeps-known-values-known.kav](tuple-assignment-keeps-known-values-known.kav) | A `let` set by a tuple assignment of known values stays known, so a later overflow is a compile error. | compile error |
| 1.14 | [tuple-assignment-places-must-change.kav](tuple-assignment-places-must-change.kav) | Each place is one `=` could set alone: a `const` among them is a compile error. | compile error |
| 1.14 | [tuple-assignment-is-only-equals.kav](tuple-assignment-is-only-equals.kav) | Only `=` sets several places at once: `(a, b) += (1, 1)` is a compile error. | compile error |
| 1.14 | [tuple-assignment-needs-parentheses.kav](tuple-assignment-needs-parentheses.kav) | Python's `a, b = b, a`, without parentheses, is a compile error that shows the form with them. | compile error |
| 1.10 | [print-joins-values-with-spaces.kav](print-joins-values-with-spaces.kav) | `print(a, b, …)` writes its values on one line, a space between them. | runs |
| 1.10 | [print-takes-sep-and-end.kav](print-takes-sep-and-end.kav) | `sep:` is the text between the values and `end:` the text after the last one, in either order, after the values. | runs |
| 1.10, 3.10 | [print-works-out-every-value-before-writing.kav](print-works-out-every-value-before-writing.kav) | `print` works out all its values before it writes any of the line: a value that panics leaves nothing of its line written. | runs |
| 1.10 | [print-with-no-values-writes-an-empty-line.kav](print-with-no-values-writes-an-empty-line.kav) | `print()` writes an empty line. | runs |
| 1.10 | [print-writes-text-among-values-as-it-is.kav](print-writes-text-among-values-as-it-is.kav) | Among several values, text is written as it is, while text inside a collection is quoted. | runs |
| 1.8 | [a-small-overflow-has-two-ways-out.kav](a-small-overflow-has-two-ways-out.kav) | Arithmetic keeps its operands' type; for a wider result, widen the operands first, or wrap on purpose. | runs |
| 1.7 | [infinity-is-a-float.kav](infinity-is-a-float.kav) | `infinity` is a `Float`, the same value as `math.inf`; `-infinity` is minus infinity, and they print as `inf` and `-inf`. | runs |
| 1.7 | [infinity-is-a-float32-where-one-is-expected.kav](infinity-is-a-float32-where-one-is-expected.kav) | Where a `Float32` is expected, `infinity` is a `Float32`. | runs |
| 1.7 | [a-whole-number-has-no-infinity.kav](a-whole-number-has-no-infinity.kav) | Whole numbers have no infinity: `infinity` given as an `Int` is a compile error. | compile error |
| 1.8 | [a-range-needs-an-end.kav](a-range-needs-an-end.kav) | A range always has an end: `0..` is a compile error that says to write `0..infinity`. | compile error |
| 1.8 | [a-range-that-never-ends-is-not-a-list.kav](a-range-that-never-ends-is-not-a-list.kav) | A range that never ends is counted only by a `for`, or cut by a slice with an end: any other use, which would build an endless list, is a compile error. | compile error |
| 1.8 | [a-slice-of-a-range-that-never-ends-is-a-list.kav](a-slice-of-a-range-that-never-ends-is-a-list.kav) | A slice with an end cuts a range that never ends: `(a..infinity)[k:n:step]` is the list of its numbers at positions `k` up to `n`, as if it were the list `[a, a + 1, …]`. | runs |
| 1.8 | [a-slice-of-a-range-that-never-ends-needs-an-end.kav](a-slice-of-a-range-that-never-ends-needs-an-end.kav) | A slice of a range that never ends needs an end: `(a..infinity)[k:]` would be an endless list, so it is a compile error. | compile error |
| 1.8 | [a-slice-of-a-range-that-never-ends-counts-from-its-start.kav](a-slice-of-a-range-that-never-ends-counts-from-its-start.kav) | A slice of a range that never ends counts from its start: `#k`, a written negative number and a negative step are compile errors. | compile error |
| 1.8 | [a-slice-of-a-range-that-never-ends-needs-a-step-of-1-or-more.kav](a-slice-of-a-range-that-never-ends-needs-a-step-of-1-or-more.kav) | A step below 1, worked out while the program runs, in a slice of a range that never ends panics. | panic |
| 1.8 | [a-range-to-infinity-has-no-last-number.kav](a-range-to-infinity-has-no-last-number.kav) | `a..=infinity` is a compile error: it has no last number to include. | compile error |
| 1.1 | [code-may-be-indented-with-tabs.kav](code-may-be-indented-with-tabs.kav) | Indentation may be written with tabs. | runs |
| 1.7 | [a-quote-char-is-written-with-a-backslash.kav](a-quote-char-is-written-with-a-backslash.kav) | The `Char` that is a single quote is written `'\''`. | runs |
| 1.7 | [an-unknown-template-escape-is-an-error.kav](an-unknown-template-escape-is-an-error.kav) | An escape a template doesn't know, such as `\q`, is a syntax error. | compile error |
| 1.7 | [an-untyped-const-keeps-its-literals-type.kav](an-untyped-const-keeps-its-literals-type.kav) | A `const` with no written type keeps its number literal's own type; a later use doesn't decide it. | compile error |
| 1.7 | [an-untyped-let-keeps-its-literals-type.kav](an-untyped-let-keeps-its-literals-type.kav) | A `let` with no written type keeps its number literal's own type; a later use doesn't decide it. | compile error |
| 1.7 | [a-name-bound-to-a-written-number-keeps-its-type.kav](a-name-bound-to-a-written-number-keeps-its-type.kav) | A name that gets a written number from a loop, a pattern, a lambda's argument or an empty value keeps the number's own type; a later line doesn't decide it. | compile error |
| 1.7 | [a-later-line-never-changes-an-earlier-result.kav](a-later-line-never-changes-an-earlier-result.kav) | A number's type is settled where it is written, so a line added later never changes what an earlier one gives. | runs |
| 1.8 | [a-minus-on-an-unsigned-number-is-an-error.kav](a-minus-on-an-unsigned-number-is-an-error.kav) | A unary minus on an unsigned number type is a compile error. | compile error |
| 1.8 | [a-minus-before-a-literal-belongs-to-it.kav](a-minus-before-a-literal-belongs-to-it.kav) | A minus before a number literal belongs to it: `-7.abs()` is 7. | runs |
| 1.8 | [x-in-xs-outside-a-for-is-not-kavach.kav](x-in-xs-outside-a-for-is-not-kavach.kav) | `x in xs` outside a `for` is a compile error that says to write `xs.contains(x)`. | compile error |
| 1.8 | [a-shift-amount-is-an-int.kav](a-shift-amount-is-an-int.kav) | A shift's amount is an `Int`, whatever the type shifted. | runs |
| 1.8 | [a-shift-amount-of-another-type-is-an-error.kav](a-shift-amount-of-another-type-is-an-error.kav) | A shift amount of another number type is a compile error. | compile error |
| 1.8 | [power-is-not-for-a-number-that-becomes-a-decimal.kav](power-is-not-for-a-number-that-becomes-a-decimal.kav) | `**` is not for a `Decimal`, also when its numbers become one only from where they go, or in generic code. | compile error |
| 1.8 | [bit-operators-are-not-for-a-number-that-becomes-a-decimal.kav](bit-operators-are-not-for-a-number-that-becomes-a-decimal.kav) | Bit operators are for whole numbers, also when their numbers become a `Decimal`, a `BigInt` or a `T` only from where they go. | compile error |
| 1.8 | [a-range-counts-whole-numbers-whatever-they-are-used-for.kav](a-range-counts-whole-numbers-whatever-they-are-used-for.kav) | A range counts whole numbers: one whose numbers are used as a `Decimal` or a `T` is an error that says to convert them. | compile error |
| 1.8 | [uneven-division-of-bigint-literals-warns.kav](uneven-division-of-bigint-literals-warns.kav) | `/` between two whole-number literals that don't divide evenly warns where they are `BigInt`s too. | warning |
| 1.8 | [abs-of-the-smallest-int-literal-is-an-error.kav](abs-of-the-smallest-int-literal-is-an-error.kav) | `abs` and `neg` of a literal that is its type's smallest value always panic, so they are compile errors. | compile error |
| 1.8, 5.3 | [catch-is-the-loosest-operator.kav](catch-is-the-loosest-operator.kav) | `catch` is the loosest operator: `count(text) + 1 catch 0` is `(count(text) + 1) catch 0`, so when `count` fails, the whole is the handler's value. | runs |
| 1.8, 2.1 | [two-float-constants-compare-without-a-warning.kav](two-float-constants-compare-without-a-warning.kav) | `==` between two float constants gives no warning: constants are exact. | runs |
| 1.12 | [a-dict-pattern-in-brackets-is-an-error.kav](a-dict-pattern-in-brackets-is-an-error.kav) | A dict pattern is written with braces: a dict's keys in brackets are a compile error. | compile error |
| 1.12 | [a-list-pattern-on-a-dict-is-an-error.kav](a-list-pattern-on-a-dict-is-an-error.kav) | A list pattern in brackets on a dict is a compile error that says to write braces, its one message with `...rest` or a nested pattern too. | compile error |
| 1.3 | [a-scripts-try-acts-like-main-returning-an-error.kav](a-scripts-try-acts-like-main-returning-an-error.kav) | In a script, a top-level `try` that fails ends the program as `main ! Error` does: the error is printed and the exit code is 1. | runs |
| 1.10 | [debug-writes-its-file-and-line.kav](debug-writes-its-file-and-line.kav) | `debug` writes its values after `file.kav:LINE: ` to standard error. | runs |
| 1.11 | [shared-values-and-tasks-print-as-their-kind.kav](shared-values-and-tasks-print-as-their-kind.kav) | A `Shared`, a `Weak`, a `Task` and a channel's two ends print as `<Shared>`, `<Weak>`, `<Task>`, `<Sender>` and `<Receiver>`. | runs |
| 1.11, 14.33 | [a-tensor-prints-its-shape-and-items.kav](a-tensor-prints-its-shape-and-items.kav) | A `Tensor` prints as a record of its shape and its items. | runs |
| 1.11 | [a-quote-char-in-a-collection-is-escaped.kav](a-quote-char-in-a-collection-is-escaped.kav) | A `Char` in a collection or record is quoted with the escapes of a `String`, but `\'` for its own quote and a plain `"`. | runs |
| 1.1 | [a-comma-may-follow-the-last-item.kav](a-comma-may-follow-the-last-item.kav) | A comma may follow the last argument, parameter, item or pattern between brackets, the one value of ok(…), err(…) and on cores(…) included. | runs |
| 1.1 | [a-question-dot-continues-a-line.kav](a-question-dot-continues-a-line.kav) | A statement continues when the next line starts with `?.`. | runs |
| 1.1 | [a-comment-never-ends-a-continued-line.kav](a-comment-never-ends-a-continued-line.kav) | A comment after an operator, or on a line of its own inside a method chain, doesn't end the statement. | runs |
| 1.1 | [a-line-that-starts-with-two-dots-does-not-continue.kav](a-line-that-starts-with-two-dots-does-not-continue.kav) | A line that starts with `..` doesn't continue the line before it. | compile error |
| 1.1 | [a-list-of-names-in-braces-may-run-over-lines.kav](a-list-of-names-in-braces-may-run-over-lines.kav) | The names of a pattern in braces may each be on a line of its own, with or without a comma after the last. | runs |
| 1.5 | [a-name-with-no-capitals-fits-both-styles.kav](a-name-with-no-capitals-fits-both-styles.kav) | A name in a script with no capital letters may name a type, a variant, a function or a variable. | runs |
| 1.11 | [text-views-and-json-inside-a-collection.kav](text-views-and-json-inside-a-collection.kav) | Inside a collection, a `StrView` prints quoted, as a `String` does, and a `Json` as compact JSON with no quotes of its own. | runs |
| 1.11 | [a-display-type-needs-its-display.kav](a-display-type-needs-its-display.kav) | A type that says it implements `Display` must have the method `fn display(self) -> String`. | compile error |
| 1.13 | [a-module-constant-reads-only-constants-above-it.kav](a-module-constant-reads-only-constants-above-it.kav) | A module constant's value can't name a constant written below it, or itself. | compile error |
| 1.13 | [a-module-constant-cant-hold-a-stream.kav](a-module-constant-cant-hold-a-stream.kav) | A module constant can't hold a stream, which is read once, or a record that holds one. | compile error |
| 1.14 | [a-tuple-assignment-sets-each-variable-once.kav](a-tuple-assignment-sets-each-variable-once.kav) | A tuple assignment can't name one variable for two places. | compile error |
| 1.15 | [a-program-cant-define-a-builtin-function.kav](a-program-cant-define-a-builtin-function.kav) | A program can't define a function with a built-in function's name, so `panic(…)` stops the program in every file. | compile error |
| 1.15 | [a-builtin-type-cant-be-declared-again.kav](a-builtin-type-cant-be-declared-again.kav) | A program can't declare a basic built-in type, such as `Bytes`, again. | compile error |
| 1.15 | [a-type-parameter-cant-have-a-builtin-types-name.kav](a-type-parameter-cant-have-a-builtin-types-name.kav) | A type parameter can't have a built-in type's name. | compile error |
| 1.15 | [a-function-value-cant-have-a-builtin-functions-name.kav](a-function-value-cant-have-a-builtin-functions-name.kav) | A parameter that holds a function can't have a built-in function's name, as the call would mean something else. | compile error |
| 1.15 | [a-value-may-have-a-builtin-functions-name.kav](a-value-may-have-a-builtin-functions-name.kav) | A variable, a constant or a parameter that can't be called may have a built-in function's name. | runs |
| 1.15 | [methods-and-fields-may-have-a-builtin-functions-name.kav](methods-and-fields-may-have-a-builtin-functions-name.kav) | A method and a field may have a built-in function's name: they are reached through their value. | runs |
| 1.15 | [a-variable-cant-have-a-types-name.kav](a-variable-cant-have-a-types-name.kav) | A variable can't have the name of a type. | compile error |
| 1.15, 7.2 | [a-parameter-beside-an-ensure-cant-be-named-result.kav](a-parameter-beside-an-ensure-cant-be-named-result.kav) | In a function with an `ensure`, `result` is what it returns, so no parameter can be named `result`. | compile error |
| 1.6, 9.10 | [a-variable-named-select-before-a-block-needs-parentheses.kav](a-variable-named-select-before-a-block-needs-parentheses.kav) | `if select { … }` reads `select {` as a wait on channels: a variable `select` there is written `(select)`. | compile error |
| 1.6, 2.2 | [a-dict-value-may-be-named-on.kav](a-dict-value-may-be-named-on.kav) | `on` is an ordinary name as a dict's value: only `on cores` and the like are keywords. | runs |
| 1.15, 9.1 | [a-files-own-task-wins-over-the-builtin-one.kav](a-files-own-task-wins-over-the-builtin-one.kav) | A file's own `Task` is what the name means there, and `spawn` still gives Kavach's. | runs |
| 1.15 | [a-built-in-channel-isnt-made-beside-an-own-one.kav](a-built-in-channel-isnt-made-beside-an-own-one.kav) | Making a built-in channel or `Shared` in a file that declares its own gives one error that says which type the name means. | compile error |
| 1.15 | [an-error-tells-a-files-own-type-from-the-builtin-one.kav](an-error-tells-a-files-own-type-from-the-builtin-one.kav) | Where a file's own `Task` meets the one `spawn` gives, the error shows which is built in. | compile error |
| 1.6, 13.6 | [a-function-may-be-named-switch.kav](a-function-may-be-named-switch.kav) | A program's own function may be named `switch`, and called at the start of a line. | runs |
| 1.2 | [a-comment-does-not-start-with-a-hash.kav](a-comment-does-not-start-with-a-hash.kav) | A comment starts with `//`: `# note` is a compile error that shows the comment to write. | compile error |
| 1.4 | [a-new-variable-needs-let.kav](a-new-variable-needs-let.kav) | Setting a name nothing declares is one compile error that says to write `let`; the later uses of the name give no error of their own. | compile error |
| 1.7 | [a-quote-inside-quotes-needs-backticks.kav](a-quote-inside-quotes-needs-backticks.kav) | Text that holds a `"` is written in backticks: a `\"` in quotes is a compile error that shows the text in backticks. | compile error |
| 1.12, 2.3 | [list-dict-and-record-patterns-nest-in-a-tuple.kav](list-dict-and-record-patterns-nest-in-a-tuple.kav) | A list, dict or record pattern takes a part of a tuple apart, and a tuple pattern an item, a dict value or a field; inside a part that may be missing, names are `none` unless the part has a default. | runs |
| 1.12 | [a-name-of-any-type-has-a-default-in-a-missing-part.kav](a-name-of-any-type-has-a-default-in-a-missing-part.kav) | A name with a default inside a part that may be missing takes it, whatever its type: a `Decimal`, a record, a function. | runs |
| 1.12 | [a-named-record-pattern-is-not-for-a-list.kav](a-named-record-pattern-is-not-for-a-list.kav) | A record pattern with its type's name can't go in a list or dict pattern, whose parts may be missing, and neither can a pattern that may not match. | compile error |
| 1.7 | [a-char-reads-a-templates-escapes.kav](a-char-reads-a-templates-escapes.kav) | A `Char` reads the escapes a template does, `\`` and `\{` too, and `\'`. | runs |
| 1.8 | [dividing-by-a-constant-that-comes-to-zero-is-an-error.kav](dividing-by-a-constant-that-comes-to-zero-is-an-error.kav) | Dividing a whole number by a constant that comes to 0 is a compile error: `18 / 32768` is 0. | compile error |
