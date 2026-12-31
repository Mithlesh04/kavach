# 4. Control flow

Conformance tests for spec chapter [4. Control flow](../../../docs/spec/04-control-flow.md). Format: [../README.md](../README.md).

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 4.1 | [conditions-must-be-bool.kav](conditions-must-be-bool.kav) | Conditions must be Bool; there is no truthiness. | compile error |
| 4.1 | [if-is-an-expression.kav](if-is-an-expression.kav) | `if` is an expression; `else if` chains are allowed. | runs |
| 4.1 | [an-if-whose-value-is-used-needs-else.kav](an-if-whose-value-is-used-needs-else.kav) | An `if` whose value is used needs an `else`, also as the last line of a function with `->`, even when it ends in a `return`. | compile error |
| 4.1 | [a-branch-that-ends-without-its-value-is-refused.kav](a-branch-that-ends-without-its-value-is-refused.kav) | Every path to the end of a function with `->` gives its value or leaves: a branch that ends with a `const`, an assignment or a loop that can end gives none. | compile error |
| 4.1 | [a-loop-that-can-end-gives-no-value.kav](a-loop-that-can-end-gives-no-value.kav) | A function with `->` can't end with a loop that can end: a `while` with a test, a `for`, or a `while true` that a `break` leaves. | compile error |
| 4.1 | [an-endless-loop-may-end-a-function.kav](an-endless-loop-may-end-a-function.kav) | Nothing is needed after `while true` or `for i in 0..infinity` with no `break` out of it, as the code never comes there. | runs |
| 4.1 | [condition-with-equals-is-an-error.kav](condition-with-equals-is-an-error.kav) | A condition written with `=` is a compile error that says to write `==`. | compile error |
| 4.2 | [if-let.kav](if-let.kav) | `if let` runs a block only when an optional has a value. | runs |
| 4.3 | [match-must-cover-every-case.kav](match-must-cover-every-case.kav) | A match must cover every possible case. | compile error |
| 4.3 | [match-tuples.kav](match-tuples.kav) | Match patterns can take tuples apart. | runs |
| 4.3 | [a-pattern-may-end-with-a-comma.kav](a-pattern-may-end-with-a-comma.kav) | A pattern's brackets may go over several lines, and a comma after the last part is allowed in all of them, `ok` and `err` too. | runs |
| 4.3 | [match-values-and-ranges.kav](match-values-and-ranges.kav) | Match patterns include exact values, ranges, guards and `_`. | runs |
| 4.3 | [match-variants.kav](match-variants.kav) | Match patterns bind variant fields, rename them, ignore them, and take guards; first match wins. | runs |
| 4.3 | [a-match-arm-may-leave.kav](a-match-arm-may-leave.kav) | A `match` arm may leave instead of giving a value: `return`, `break` or `continue`; the `match` has the value of the arm taken. | runs |
| 4.3 | [a-long-match-on-text-gives-the-equal-arm.kav](a-long-match-on-text-gives-the-equal-arm.kav) | A `match` on text with many arms gives the value of the arm whose text is equal, top to bottom; `_` takes the rest. | runs |
| 2.6, 4.3 | [match-cases-are-written-with-their-type.kav](match-cases-are-written-with-their-type.kav) | A `match` case names its variant with its union's name; a bare case is a compile error. | compile error |
| 4.4 | [for-over-lists.kav](for-over-lists.kav) | `for` walks a list in order; enumerate() adds an index starting at 0. | runs |
| 4.4 | [for-over-a-map-a-call-gives.kav](for-over-a-map-a-call-gives.kav) | `for (key, value)` walks a map in insertion order, also when a call gives the map. | runs |
| 4.4 | [for-over-ranges.kav](for-over-ranges.kav) | `..` excludes the end; `..=` includes it. | runs |
| 4.4 | [for-underscore-discards.kav](for-underscore-discards.kav) | `for _ in …` discards the value and repeats the body. | runs |
| 4.4 | [for-takes-items-apart-by-a-record-pattern.kav](for-takes-items-apart-by-a-record-pattern.kav) | A `for` loop's name may be a record pattern with its type's name, alone or inside a tuple. | runs |
| 4.4 | [for-refuses-a-pattern-that-may-not-match.kav](for-refuses-a-pattern-that-may-not-match.kav) | A `for` loop's name can't be a pattern that may not match, as a variant or a literal. | compile error |
| 4.4 | [for-counts-with-no-end.kav](for-counts-with-no-end.kav) | `for i in a..infinity` counts on from `a`, with no end, until the loop is left. | runs |
| 4.4, 5.6 | [counting-past-the-largest-int-panics.kav](counting-past-the-largest-int-panics.kav) | A `for` over a range that never ends counts in `Int`: counting past the largest `Int` panics, as `i + 1` would. | panic |
| 4.4, 4.9 | [an-endless-for-runs-on-one-core.kav](an-endless-for-runs-on-one-core.kav) | A `for` over a range that never ends runs on one core: `on cores` before it is a compile error. | compile error |
| 4.9 | [big-loops-give-plain-results.kav](big-loops-give-plain-results.kav) | An `on cores` loop's results don't depend on how it is run: it stores exactly what the plain loop stores (decision 0126). | runs |
| 4.4 | [big-loops-keep-their-panic-round.kav](big-loops-keep-their-panic-round.kav) | A loop panics at its first failing round, however it is run: a loop on all cores runs again serially to panic there. | panic |
| 4.4 | [big-sums-give-plain-results.kav](big-sums-give-plain-results.kav) | A sum's result doesn't depend on how the loop is run. | runs |
| 4.4 | [big-sums-keep-their-panic-round.kav](big-sums-keep-their-panic-round.kav) | A sum panics at its first failing round, however it is run: each chunk's prefix bounds catch a spike its total alone would hide. | panic |
| 4.4 | [big-modular-sums-give-plain-results.kav](big-modular-sums-give-plain-results.kav) | A modular sum's result doesn't depend on how the loop is run: `acc = (acc + v) % m` with a never-negative `v` is the flat sum `% m`. | runs |
| 4.4 | [modular-sums-anywhere-give-plain-results.kav](modular-sums-anywhere-give-plain-results.kav) | A sum taken by a remainder each round gives the plain loop's result after another such loop, inside an outer loop, by a parameter, and in tasks at once. | runs |
| 4.4 | [loop-one-past-the-end-warns.kav](loop-one-past-the-end-warns.kav) | A `for` over `0..=xs.len()` that reads `xs[i]` gets a warning; one that changes `xs` or leaves first gets none. | warning |
| 4.4 | [nested-loops-run-in-order.kav](nested-loops-run-in-order.kav) | Nested loops run every round in order, whatever the optimizer does: sums keep their order and effects happen one `j` at a time. | runs |
| 4.4, 5.6 | [nested-loops-panic-in-order.kav](nested-loops-panic-in-order.kav) | When a row is too short, the nested loops still panic at the same round, after the output of the rounds before it. | panic |
| 4.5 | [while-loop.kav](while-loop.kav) | `while` repeats while its condition is true. | runs |
| 4.4, 4.5 | [a-loops-test-may-make-and-change-records.kav](a-loops-test-may-make-and-change-records.kav) | A `while`'s test and the ends of a `for`'s range may make records, change one or fail, and compiled code gives the same answers. | runs |
| 4.6 | [break-and-continue.kav](break-and-continue.kav) | `continue` skips to the next iteration; `break` leaves the loop. | runs |
| 4.6 | [break-leaves-innermost-loop.kav](break-leaves-innermost-loop.kav) | `break` leaves only the innermost loop. | runs |
| 4.6 | [labeled-loops.kav](labeled-loops.kav) | A loop may have a label; `break name` leaves that loop and `continue name` goes on with its next round, from inside inner loops; a plain `break` still leaves the innermost. | runs |
| 4.6 | [labels-name-loops-around.kav](labels-name-loops-around.kav) | `break name` must name a loop around it, in the same function: a name no loop around it has is a compile error that lists the ones it has. | compile error |
| 4.7 | [match-arm-that-never-matches-warns.kav](match-arm-that-never-matches-warns.kav) | A `match` arm after one that matches everything, or after one with the same pattern, never matches: a warning. | warning |
| 4.7 | [else-if-that-is-never-true-warns.kav](else-if-that-is-never-true-warns.kav) | An `else if` whose condition can only be true when an earlier one is never runs: a warning. | warning |
| 4.7 | [a-fraction-reaches-the-else-if-between-two-whole-numbers.kav](a-fraction-reaches-the-else-if-between-two-whole-numbers.kav) | `x > 5` after `x >= 6` can be true for a number with a fraction, so it gets no never-runs warning. | runs |
| 4.7 | [while-that-never-ends-warns.kav](while-that-never-ends-warns.kav) | A `while` whose condition reads only variables the loop never changes, with nothing inside that leaves it, never ends: a warning; `while true` gets none. | warning |
| 4.8 | [a-block-given-to-a-call-is-a-plain-block.kav](a-block-given-to-a-call-is-a-plain-block.kav) | A block given to a call is a plain block: its value is the expression's; `try`, `return` and `break` act as without the call. | runs |
| 4.8 | [only-some-calls-take-a-block.kav](only-some-calls-take-a-block.kav) | Only the standard library functions that say so take a block, and they must have one. | compile error |
| 4.8 | [a-block-after-another-call-is-refused.kav](a-block-after-another-call-is-refused.kav) | A block after a call that doesn't take one is a compile error that names the rule. | compile error |
| 1.4, 4.5, 4.6 | [a-let-in-a-loop-body-starts-anew-each-round.kav](a-let-in-a-loop-body-starts-anew-each-round.kav) | A `let` declared in a loop's body is made again each round from its first value, whether the last round ended normally, with `continue` or with `break`; outside variables keep their changes. | runs |
| 1.4, 4.5 | [a-name-made-in-a-loop-ends-with-the-loop.kav](a-name-made-in-a-loop-ends-with-the-loop.kav) | A name declared inside a loop's body belongs to that body: using it after the loop is an unknown name. | compile error |
| 1.4, 4.2, 4.3, 4.4 | [unused-loop-and-pattern-names-warn.kav](unused-loop-and-pattern-names-warn.kav) | A `for` variable, an `if let` name or a name a `match` pattern takes that is never used gets a warning; one starting with `_` gets none. | warning |
| 4.2 | [an-if-let-name-cannot-change.kav](an-if-let-name-cannot-change.kav) | The name `if let` binds never changes (decision 0034): assigning to it is a compile error. | compile error |
| 4.2, 1.4 | [an-if-let-name-hides-only-inside-its-block.kav](an-if-let-name-hides-only-inside-its-block.kav) | An `if let` name may reuse an outside name: it hides that name only inside its block, and the outside one is unchanged after it. | runs |
| 4.3, 1.4 | [match-bindings-hide-only-inside-their-arm.kav](match-bindings-hide-only-inside-their-arm.kav) | A match arm's binding may reuse an outside name: it hides it in that arm's guard and value only; a guard may read outside names too. | runs |
| 4.8 | [a-block-given-to-a-call-changes-lists-and-fields-around-it.kav](a-block-given-to-a-call-changes-lists-and-fields-around-it.kav) | A block given to a call is a plain block, not a lambda: pushing to an outside list, setting a field or a map key changes the variable around it. | runs |
| 4.8, 1.4 | [a-name-made-in-a-block-given-to-a-call-ends-with-it.kav](a-name-made-in-a-block-given-to-a-call-ends-with-it.kav) | A block given to a call is a block: a name declared in it can't be used after it. | compile error |
| 4.3 | [match-covers-nested-variants.kav](match-covers-nested-variants.kav) | Arms that differ in one field cover a variant when, between them, they cover that field's type: no catch-all arm is needed. | runs |
| 4.3 | [match-on-an-optional-may-list-its-variants.kav](match-on-an-optional-may-list-its-variants.kav) | A `match` on an optional may list `none` and the variants of the value inside, which match a present value. | runs |
| 4.3 | [a-record-pattern-covers-its-type.kav](a-record-pattern-covers-its-type.kav) | A record pattern matches every value of its type unless its guard fails; an arm without a guard covers the type. | runs |
| 4.3 | [a-record-pattern-tests-the-patterns-in-its-fields.kav](a-record-pattern-tests-the-patterns-in-its-fields.kav) | A record pattern doesn't match when a pattern inside one of its fields doesn't: `Point(x: 0, y)` matches only a point whose `x` is 0. | runs |
| 4.3 | [a-record-pattern-works-inside-a-variant.kav](a-record-pattern-works-inside-a-variant.kav) | A record pattern works inside a variant's field; with names only, it covers that field as a name does. | runs |
| 4.3 | [a-record-pattern-matches-a-present-optional.kav](a-record-pattern-matches-a-present-optional.kav) | A record pattern on an optional matches a present value; with a `none` arm, the arms cover the optional. | runs |
| 4.3 | [a-record-pattern-names-only-its-fields.kav](a-record-pattern-names-only-its-fields.kav) | A record pattern can name only the fields its record has. | compile error |
| 4.3, 10.2 | [a-record-pattern-names-another-modules-type/](a-record-pattern-names-another-modules-type/src/main.kav) | Another module's record is matched with its module's name, as a variant of its union is: `orders.Order(id, amount)`. | runs |
| 4.3, 10.2 | [a-variant-pattern-names-another-modules-union/](a-variant-pattern-names-another-modules-union/src/main.kav) | Another module's variant is matched with its module's and union's names, `netcode.Event.Joined(slot)`, and such arms cover the union. | runs |
| 4.3, 10.1 | [a-record-pattern-names-no-private-field/](a-record-pattern-names-no-private-field/src/main.kav) | A record pattern can't name a field that is private to another module. | compile error |
| 4.9 | [on-cores-gives-the-one-core-result.kav](on-cores-gives-the-one-core-result.kav) | An `on cores` loop gives the result of the same loop on one core: each round writes its own slot, and whole numbers added with `+=` add up the same in any order. | runs |
| 4.9 | [on-cores-refuses-print.kav](on-cores-refuses-print.kav) | An `on cores` loop can't print or do other I/O: its order would change from run to run. | compile error |
| 4.9 | [on-cores-refuses-a-float-sum.kav](on-cores-refuses-a-float-sum.kav) | An `on cores` loop can't add floats into a shared `let`: the adding order would change the last bits. | compile error |
| 4.9 | [on-cores-refuses-a-shared-change.kav](on-cores-refuses-a-shared-change.kav) | A round of an `on cores` loop may change only its own slot: pushing to a shared list, or setting a shared variable, is a compile error. | compile error |
| 4.9 | [on-threads-rounds-may-print.kav](on-threads-rounds-may-print.kav) | An `on threads` loop's rounds may print and do other I/O, which `on cores` refuses; each round still writes only its own slot. | runs |
| 4.9 | [on-threads-rounds-run-at-once.kav](on-threads-rounds-run-at-once.kav) | `on threads(n)` rounds run at the same time as tasks: a round can wait for a later one, while slots and sums are applied in round order. | runs |
| 4.9 | [on-threads-runs-at-most-n-rounds.kav](on-threads-runs-at-most-n-rounds.kav) | At most `n` rounds run at once: with `threads(1)` each ends before the next begins. | runs |
| 4.9 | [on-threads-leaving-early-runs-in-order.kav](on-threads-leaving-early-runs-in-order.kav) | A body that can leave early runs its rounds one after another. | runs |
| 4.9 | [on-threads-leaves-unwritten-slots-alone.kav](on-threads-leaves-unwritten-slots-alone.kav) | A round that doesn't write its slot leaves it as it was, even past the list's end, as on one core. | runs |
| 4.9, 10.11 | [run-threads-caps-on-threads-rounds/](run-threads-caps-on-threads-rounds/src/main.kav) | `[run] threads = 1` caps the rounds running in the whole program: each ends before the next begins, whatever `threads(n)` asks. | runs |
| 4.9 | [on-cores-writes-the-enumerate-index-slot.kav](on-cores-writes-the-enumerate-index-slot.kav) | In `on cores for (i, x) in xs.enumerate()`, a round may write its own slot `out[i]` and gives the one-core result. | runs |
| 4.9 | [on-cores-writes-each-rounds-own-row.kav](on-cores-writes-each-rounds-own-row.kav) | An `on cores` round may write its own row of a grid kept in one list, `grid[i * w + j]` in `for j in 0..w` with a `w` that can't change, the parts in any order, and gives the one-core result. | runs |
| 4.9 | [on-cores-refuses-a-list-written-two-ways.kav](on-cores-refuses-a-list-written-two-ways.kav) | In an `on cores` loop a list written both as each round's slot and as its row is a compile error. | compile error |
| 4.9 | [on-cores-refuses-a-row-whose-width-can-change.kav](on-cores-refuses-a-row-whose-width-can-change.kav) | A row written in an `on cores` round needs a width that can't change; a `let` width is a compile error. | compile error |
| 4.9 | [on-before-a-value-gives-the-same-value.kav](on-before-a-value-gives-the-same-value.kav) | `on cores(n)`, `on cores` and `on cpu` go before a value, which is worked out there and is the same value; `on` stays a name elsewhere. | runs |
| 4.9 | [on-cores-before-a-value-count-of-zero-is-an-error.kav](on-cores-before-a-value-count-of-zero-is-an-error.kav) | `on cores(0)` before a value is a compile error. | compile error |
| 4.9 | [on-cores-before-a-value-count-under-one-panics.kav](on-cores-before-a-value-count-under-one-panics.kav) | A count under 1 worked out while running, before a value, panics. | panic |
| 4.9 | [on-cores-keeps-a-sum-modulo-a-number.kav](on-cores-keeps-a-sum-modulo-a-number.kav) | An `on cores` loop may keep a whole-number sum modulo a number written in the code, and gives the one-core result. | runs |
| 4.9 | [on-cores-count-under-one-panics.kav](on-cores-count-under-one-panics.kav) | A count worked out while running that is under 1 panics before the loop runs; more cores than there are uses them all. | panic |
| 4.9 | [on-cores-count-of-zero-is-an-error.kav](on-cores-count-of-zero-is-an-error.kav) | A count written as 0 or a negative number is a compile error: a loop runs on at least one core or thread. | compile error |
| 4.9 | [on-cores-count-from-a-const-zero-is-an-error.kav](on-cores-count-from-a-const-zero-is-an-error.kav) | A `const` set to 0 as the count is a compile error, as a written 0 is. | compile error |
| 4.3 | [a-name-arm-after-none-holds-the-value.kav](a-name-arm-after-none-holds-the-value.kav) | In a `match` on a `T?`, a name arm after a `none` arm binds a `T`. | runs |
| 4.3 | [a-field-pattern-takes-names-or-places-not-both.kav](a-field-pattern-takes-names-or-places-not-both.kav) | A pattern taking one field by a bare field name and another by its place is a compile error. | compile error |
| 4.9 | [on-threads-count-of-zero-is-an-error.kav](on-threads-count-of-zero-is-an-error.kav) | `on threads(0)` is a compile error. | compile error |
| 4.2 | [if-let-takes-a-value-apart.kav](if-let-takes-a-value-apart.kav) | `if let` takes a present value apart with a pattern that fits every value: a tuple's, a record's or a list's. | runs |
| 4.2 | [if-let-refuses-a-pattern-that-may-not-match.kav](if-let-refuses-a-pattern-that-may-not-match.kav) | A pattern that may not match, such as a variant's, can't go in `if let`. | compile error |
| 4.3 | [a-pattern-on-an-optional-matches-a-present-value.kav](a-pattern-on-an-optional-matches-a-present-value.kav) | In a `match` on an optional, a tuple, record, range or value pattern matches a present value that fits it. | runs |
| 4.3 | [a-tuple-pattern-leaves-none-uncovered.kav](a-tuple-pattern-leaves-none-uncovered.kav) | A tuple pattern doesn't cover an optional's `none`, also inside another tuple. | compile error |
| 4.3 | [a-range-of-characters-is-a-pattern.kav](a-range-of-characters-is-a-pattern.kav) | A range of characters is a pattern, and counts by code point. | runs |
| 4.7 | [an-arm-inside-an-earlier-range-never-matches.kav](an-arm-inside-an-earlier-range-never-matches.kav) | An arm whose value or range lies inside an earlier arm's range gets a warning. | warning |
| 4.4 | [a-loops-names-go-in-brackets.kav](a-loops-names-go-in-brackets.kav) | A `for` loop with several names has them in brackets: `for i, x in …` is a compile error that shows the loop to write. | compile error |
| 4.3, 3.3 | [a-guards-call-may-take-a-lambda.kav](a-guards-call-may-take-a-lambda.kav) | A lambda may stand inside the brackets of a guard; outside them, `=>` ends the guard. | runs |
| 4.3 | [a-match-covers-tuples-between-its-arms.kav](a-match-covers-tuples-between-its-arms.kav) | Arms cover a tuple, a record or a variant when, between them, they cover every mix of its parts' cases. | runs |
| 4.3 | [a-match-names-the-tuple-it-misses.kav](a-match-names-the-tuple-it-misses.kav) | A `match` on a tuple, a record or an optional inside one that misses one mix of its parts' cases is a compile error that names it. | compile error |
| 4.3 | [a-match-arm-may-run-an-assignment.kav](a-match-arm-may-run-an-assignment.kav) | An arm of a `match` used as a statement may run an assignment, with any assignment operator, on a variable, a field or an item. | runs |
| 4.3 | [a-match-used-for-its-value-has-no-assignment.kav](a-match-used-for-its-value-has-no-assignment.kav) | An arm that runs an assignment gives no value, so a `match` whose value is used can't have one. | compile error |
| 4.2 | [else-if-may-take-let.kav](else-if-may-take-let.kav) | `else if` may be followed by `let`, and the tests are tried in order. | runs |
| 4.4, 1.12 | [a-for-may-take-lists-and-records-apart.kav](a-for-may-take-lists-and-records-apart.kav) | The name of a `for` may be a list pattern or a `{ … }` pattern, as in `const`. | runs |
| 4.4, 1.12 | [a-for-pattern-must-match-every-item.kav](a-for-pattern-must-match-every-item.kav) | A pattern that may not match can't go in a `for`, also inside a list or `{ … }` pattern. | compile error |
| 4.7 | [an-arm-with-an-earlier-nested-pattern-never-matches.kav](an-arm-with-an-earlier-nested-pattern-never-matches.kav) | A `match` arm whose tuple, record or variant pattern is the same as an earlier arm's never matches: a warning. | warning |
| 4.7 | [an-else-if-that-repeats-a-condition-warns.kav](an-else-if-that-repeats-a-condition-warns.kav) | An `else if` that repeats an earlier condition of its chain, of any type, or compares a variable with a number an earlier one covers, is never true: a warning. One that calls a function may give another answer. | warning |
| 4.3, 4.7 | [a-range-pattern-takes-every-number-type.kav](a-range-pattern-takes-every-number-type.kav) | A range is a pattern for every number type: it takes a fraction of a `Decimal` or a float that lies in it, and `9..10` after `0..=9` is no arm that never matches. | runs |
| 4.5 | [a-loops-test-may-grow-what-it-measures.kav](a-loops-test-may-grow-what-it-measures.kav) | A `while`'s test may read a text's or a list's length and then change it: the next round reads the new length. | runs |
| 4.1 | [a-test-may-change-what-it-compared.kav](a-test-may-change-what-it-compared.kav) | After `n < 5 and bump(n) > 0`, where `bump` changes `n`, `n` may be 5 or more: compiled code gives the same answers. | runs |
| 4.4, 4.5 | [a-loops-test-may-add-to-a-total.kav](a-loops-test-may-add-to-a-total.kav) | A total added to in an inner `while`'s test, or in the ends of an inner `for`'s range, may pass the count of the outer loop's rounds. | runs |
| 4.6, 2.22 | [a-break-in-an-inner-loops-test-leaves-the-outer-loop.kav](a-break-in-an-inner-loops-test-leaves-the-outer-loop.kav) | A `break` in an inner `while`'s test or an inner `for`'s range leaves the loop around it, also one over a stream's `flat_map`. | runs |
| 4.9 | [on-cores-works-out-its-range-once.kav](on-cores-works-out-its-range-once.kav) | An `on cores` loop works out the start of its range once, whether its rounds are spread over the cores or not. | runs |
| 4.1, 4.6 | [a-loop-left-from-an-inner-loops-test-gives-no-value.kav](a-loop-left-from-an-inner-loops-test-gives-no-value.kav) | A function with `->` can't end with a `while true` or an endless `for` that a `break` in the test, range or list of a loop inside it leaves. | compile error |
| 4.3–4.5, 13.6 | [other-languages-loops-and-arms.kav](other-languages-loops-and-arms.kav) | `for { … }`, `repeat`, `else =>` and fields in braces are each one error that shows Kavach's form. | compile error |
| 2.6, 4.3 | [a-type-alone-is-no-pattern.kav](a-type-alone-is-no-pattern.kav) | A type's name alone is no pattern: a union's member is `_: String` or `s: String`. | compile error |
| 4.3 | [a-pattern-ends-at-the-variant.kav](a-pattern-ends-at-the-variant.kav) | A pattern ends at the variant: its fields go in parentheses. | compile error |
| 4.3 | [a-loop-in-an-arm-goes-in-braces.kav](a-loop-in-an-arm-goes-in-braces.kav) | A loop written straight after an arm's `=>` is one compile error that says to put it in braces. | compile error |
| 4.4 | [a-loops-copy-says-to-change-the-item.kav](a-loops-copy-says-to-change-the-item.kav) | Setting a field of a name a `for` takes is a compile error that shows how to change the item where it is kept. | compile error |
| 4.1 | [there-is-no-elif.kav](there-is-no-elif.kav) | `elif` is a compile error that names `else if`, and the branches after it are read as usual. | compile error |
| 4.5 | [there-is-no-while-let.kav](there-is-no-while-let.kav) | `while let` is a compile error that shows the loop with `if let`. | compile error |
| 4.2 | [if-let-is-not-if-const.kav](if-let-is-not-if-const.kav) | `if const x = …` is one compile error that names `if let`. | compile error |
| 4.9 | [a-panic-in-a-round-on-threads-ends-the-loop.kav](a-panic-in-a-round-on-threads-ends-the-loop.kav) | A panic in a round of an `on threads` loop panics in the loop, as on one core. | panic |
| 4.5, 5.1 | [leaving-from-inside-an-argument.kav](leaving-from-inside-an-argument.kav) | `return`, `break`, `continue` and `fail` may stand as an argument, a field or an item: they leave, and what comes after them never runs. | runs |
| 4.3 | [an-arm-may-have-several-patterns.kav](an-arm-may-have-several-patterns.kav) | An arm with `\|` between its patterns runs when any of them matches, with the names of the one that did. | runs |
| 4.3 | [an-arm-with-several-patterns-holds-each-value-once.kav](an-arm-with-several-patterns-holds-each-value-once.kav) | A name bound by several patterns holds its value once: a list grows in it, and a `drop` runs once. | runs |
| 4.3 | [patterns-of-one-arm-bind-the-same-names.kav](patterns-of-one-arm-bind-the-same-names.kav) | All of an arm's patterns bind the same names, each of one type. | compile error |
| 4.3 | [a-name-is-no-part-of-an-arm-with-several-patterns.kav](a-name-is-no-part-of-an-arm-with-several-patterns.kav) | A name or `_` goes in an arm of its own, and each of an arm's patterns counts for what a `match` covers. | compile error |
| 4.3 | [patterns-inside-a-pattern-have-no-bar.kav](patterns-inside-a-pattern-have-no-bar.kav) | `\|` goes between whole patterns, not inside one. | compile error |
| 4.7 | [one-of-several-patterns-that-never-matches-warns.kav](one-of-several-patterns-that-never-matches-warns.kav) | One of several patterns that can never match is a warning that points at it. | warning |
