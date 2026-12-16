# match

`match value { pattern => result … }` tries patterns top to bottom and must cover every case: literals, ranges, variants, records, tuples, `none`, `_` and guards.

Spec: [4.3 match](../../../../docs/spec/04-control-flow.md#43-match). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/04-control-flow](../../../conformance/04-control-flow/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-status](basic-status.kav) | basic | positive | match picks the arm for a union's variant and gives that arm's value. |
| [forms-arms-with-commas](forms-arms-with-commas.kav) | forms | positive | Arms may end with commas, and a match on text compares exact values. |
| [forms-variant-fields](forms-variant-fields.kav) | forms | positive | A variant pattern can name a field differently and ignore another with `_`. |
| [forms-field-name-beside-underscore](forms-field-name-beside-underscore.kav) | forms | positive | `_` is not a name, so it may stand beside a field's name. |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 9 rows | literal, range and guard patterns, matching and not |
| [forms-assignment-arms.cases.toml](forms-assignment-arms.cases.toml) | forms | positive, 15 rows | each assignment operator in an arm, on numbers, text and lists |
| [forms-one-letter-text-patterns.cases.toml](forms-one-letter-text-patterns.cases.toml) | forms | positive, 6 rows | text of one letter as a `Char`'s pattern, in ranges, with a guard |
| [places-lambda](places-lambda.kav) | places | positive | A match on one line is the body of a lambda. |
| [places-loop-body](places-loop-body.kav) | places | positive | Inside a loop, a match's value is passed straight to push. |
| [places-assignment-arm-at-the-end-of-a-function](places-assignment-arm-at-the-end-of-a-function.kav) | places | positive | A function that gives nothing may end with a match whose arms run assignments, as its value isn't used. |
| [mix-fizzbuzz](mix-fizzbuzz.kav) | mix | positive | A match on a tuple of two remainders, inside a loop, writes FizzBuzz. |
| [mix-with-other-features.cases.toml](mix-with-other-features.cases.toml) | mix | positive, 12 rows | an optional dict entry in a `for`, `ok`/`err` arms of a call, guards in a spawned task, an arm that returns, arms that `break` and `continue`, tuples in a lambda, a record pattern, the `Error` catch-all in a `catch`, `Char`s of text, a frozen list, a module constant in a guard, `example` lines |
| [mix-assignment-arms.cases.toml](mix-assignment-arms.cases.toml) | mix | positive, 5 rows | with guards and ranges, `ok` and `err`, `break` and `continue`, `try`, an optional |
| [misuse-bool-not-covered](misuse-bool-not-covered.kav) | misuse | negative | A match on a Bool must cover both true and false. |
| [misuse-ranges-not-covered](misuse-ranges-not-covered.kav) | misuse | negative | Ranges that miss some Int values don't cover the Int, so the match needs a `_` arm. |
| [misuse-field-name-beside-a-place](misuse-field-name-beside-a-place.kav) | misuse | negative | A variant pattern takes its fields by name or by place, not both: a field's name beside an item taken by place is refused |
| [recipes-http-status](recipes-http-status.kav) | recipes | positive | An HTTP status code is turned into its text with literal, range and catch-all arms. |
| [recipes-a-vending-machine](recipes-a-vending-machine.kav) | recipes | positive | Each event of a vending machine changes one part of its state, in an arm with one assignment. |
| [stages-arm-keeps-a-known-let-unchecked](stages-arm-keeps-a-known-let-unchecked.kav) | stages | positive | Once a match tests a let, the let is no longer a known value, so a division by it in another arm is not refused while compiling, and the run takes the 0 arm. |
| [union/match: stages-known-value-must-still-cover](../../union/match/stages-known-value-must-still-cover.kav) | stages | negative | a match must cover every variant even when the compiler knows the value; written under union/match, linked, not copied |
| [layout.cases.toml](layout.cases.toml) | layout | positive, 6 rows | arms separated by commas on one line, a last comma, line ends, both, both mixed, block arms |
| [layout-arms-run-together](layout-arms-run-together.kav) | layout | negative | two arms on one line with no comma between them |
| [layout-guards.matrix.toml](layout-guards.matrix.toml) | layout | positive, matrix | a `T?` of every type of values.toml, with a guard, × 8 layouts (arms on lines, on one line, with commas, a guard broken after `and` or in parentheses, block arms, comments, the subject over lines), pairwise |
| [layout-assignment-arms.cases.toml](layout-assignment-arms.cases.toml) | layout | positive, 6 rows | assignment arms on one line, with commas, beside other arms, over lines, with comments |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 12 rows | the value from a literal, a `const`, a changed `let`, an expression, a call, a method, a field, an item, a tuple written out, a union from a call, an optional, a `Char` of text |
| [inputs-assignment-arms.cases.toml](inputs-assignment-arms.cases.toml) | inputs | positive, 6 rows | what an arm sets: from its pattern, a dict entry, a deep place, an `inout` parameter, two places, an optional |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | a match giving every type of values.toml from a literal arm, a range arm, a guarded arm |
| [types-subject.matrix.toml](types-subject.matrix.toml) | types | positive; matrix, pairwise | a match on every whole-number, text, `Char` and `Bool` type of values.toml by a literal pattern, in a function and in a loop |
| [types-patterns-on-an-optional.cases.toml](types-patterns-on-an-optional.cases.toml) | types | positive, 5 rows | a tuple's and a record's pattern, ranges of numbers and of characters on an optional |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 9 rows | in an arm, as the value matched, in a guard, an `if` branch and condition, a `for`, a template, a list literal, arithmetic |
| [chain.cases.toml](chain.cases.toml) | chain | positive, 5 rows | `(match …)` then `upper`, `repeat`, `abs`, `sort` and `join`, `map` and `last` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 13 rows | only `_`, only a name, every guard false, the first matching arm wins, empty and Unicode text, a Unicode `Char`, the largest `Int`, the smallest `Int8`, both `Bool`s, nested tuples, a range's bounds, `none` then a name |
| n/a | fails | | a match covers every case when compiled (4.3), so no value goes unmatched while running; its misses are the `misuse` cases |
| [nest-combo-patterns.cases.toml](nest-combo-patterns.cases.toml) | nest | positive, 5 rows | a tuple of a variant and a `Bool`, a record inside a variant with literals, a guard and a range, a name arm after `none` taken apart, `ok` and `err` holding tuples and variants, a record holding a tuple and a variant |
| [nest-assignment-arms.cases.toml](nest-assignment-arms.cases.toml) | nest | positive, 4 rows | in an arm's block, an `if`, a lambda's block; a `match` as the value assigned |
| [nest-one-letter-text-patterns.cases.toml](nest-one-letter-text-patterns.cases.toml) | nest | positive, 4 rows | text of one letter inside a tuple's, a variant's and a record's pattern, on a `Char?` |
| [edges-combo-limits.cases.toml](edges-combo-limits.cases.toml) | edges | positive, 14 rows | each whole-number type's smallest and largest value as literal patterns inside a tuple |
| [edges-character-ranges.cases.toml](edges-character-ranges.cases.toml) | edges | positive, 6 rows | both ends, the end left out, one character, capitals, Greek letters, past 16 bits |
| [misuse-combo-patterns.cases.toml](misuse-combo-patterns.cases.toml) | misuse | negative, 5 rows | nested patterns that miss a variant, a `Bool` pair or numbers of a range (`not-covered`), a variant inside another without its union (`variant`), a field's name beside a place inside a variant (`arguments`) |
| [misuse-combo-arm-repeats-a-nested-pattern](misuse-combo-arm-repeats-a-nested-pattern.kav) | misuse | warning | an arm whose tuple pattern repeats an earlier arm's never runs (4.7) |
| [misuse-a-tuple-pattern-leaves-none](misuse-a-tuple-pattern-leaves-none.kav) | misuse | negative | a `match` on an optional tuple with no `none` arm |
| [edges-every-mix-covered.cases.toml](edges-every-mix-covered.cases.toml) | edges | positive, 5 rows | records, tuples and variants covered by every mix of their parts, with no `_` |
| [misuse-assignment-arms.cases.toml](misuse-assignment-arms.cases.toml) | misuse | negative, 6 rows | in a `match` whose value is used, a constant, the arm's own name, another type, a name not declared |
| [misuse-a-mix-not-covered.cases.toml](misuse-a-mix-not-covered.cases.toml) | misuse | negative, 3 rows | one mix of a record's, a tuple's or two optionals' parts left out |
| [misuse-text-patterns-on-a-char.cases.toml](misuse-text-patterns-on-a-char.cases.toml) | misuse | negative, 3 rows | text of two letters or none as a `Char`'s pattern |
