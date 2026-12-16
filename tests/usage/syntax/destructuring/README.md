# destructuring

`const` and `let` take a value apart: tuples and lists by position, records and dicts by name or key, with defaults, `...rest` and `_`. `const (code, message) = pair`.

Spec: [1.12 Destructuring](../../../../docs/spec/01-basics/12-destructuring.md). Usage cases written from the spec; the rules themselves are checked in [tests/conformance/01-basics](../../../conformance/01-basics/).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-tuple-result](basic-tuple-result.kav) | basic | positive | A tuple a function gives is taken apart into two names at once. |
| [forms-dict-with-default](forms-dict-with-default.kav) | forms | positive | A dict is taken apart by key: a present key gives its value, and a missing key with a default gives the default. |
| [forms-list-rest-and-default](forms-list-rest-and-default.kav) | forms | positive | A list pattern can give its first name a default and gather the rest. |
| [forms-record-rename](forms-record-rename.kav) | forms | positive | A record is taken apart by field name, and `field: name` gives a field another name. |
| [forms-record-type-pattern](forms-record-type-pattern.kav) | forms | positive | A record pattern with its type's name takes the fields by place. |
| [layout-patterns-over-lines](layout-patterns-over-lines.kav) | layout | positive | a list pattern and a record pattern over several lines (1.1) |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 13 rows | tuple, list and dict literals, a const list, a call giving a tuple or a list, a method, a field, a record held or made in place, a parameter, a list item, `enumerate` |
| [types.matrix.toml](types.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml × `const` and `let` × a tuple, a record, a record by its type's name, a list and a dict with defaults |
| [nest.cases.toml](nest.cases.toml) | nest | positive, 8 rows | list in list, tuple in tuple, record in record, dict in dict, list in record, record type in tuple and in a for, a missing nested part |
| [places-for-pattern](places-for-pattern.kav) | places | positive | A for loop takes each tuple of a list apart into names. |
| [places-let-in-loop](places-let-in-loop.kav) | places | positive | A let pattern inside a loop gives names that may change in that round. |
| [mix-nested-record](mix-nested-record.kav) | mix | positive | A pattern nests: a record inside another record is taken apart in one const. |
| [mix-in-other-constructs.cases.toml](mix-in-other-constructs.cases.toml) | mix | positive, 13 rows | patterns in a `for` over a dict, a lambda, a catch handler, a task's tuple, a recursive function, a generic function, a method, a `while`, a `match` arm, a function with an `example`; a module constant's tuple |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 9 rows | empty list with and without defaults, `...rest` empty and alone, items after the pattern, several `_`, a key in Chinese characters, a missing key, a `none` field with a default |
| [misuse-renamed-field-missing](misuse-renamed-field-missing.kav) | misuse | negative | Taking a field the record doesn't have is refused, even with a new name for it. |
| [misuse-dict-pattern-in-brackets](misuse-dict-pattern-in-brackets.kav) | misuse | negative | A dict pattern is written in braces, as a dict is: one in brackets is refused with the braces form |
| [recipes-key-value-lines](recipes-key-value-lines.kav) | recipes | positive | Each `key=value` line is split, and a list pattern with defaults takes the two parts. |
| [stages-list-from-a-call-may-be-short](stages-list-from-a-call-may-be-short.kav) | stages | negative | A list literal with an item for every name gives plain Ints, but a list worked out while running may be shorter, so its names are optional and can't be subtracted. |
| [stages-const-list-gives-plain-types](stages-const-list-gives-plain-types.kav) | stages | positive | A const set to a list literal is taken apart as the literal is: no name can be missing, so the names are plain Ints that add without a default (Known-bug) |
| n/a | chain | | destructuring is part of a `const`, `let` or `for` statement and gives no value (1.12); the value it takes apart may come from a chain, as the `inputs` row `a-method-result` shows |
| [mix-combo-forms-by-binding.matrix.toml](mix-combo-forms-by-binding.matrix.toml) | mix | positive; matrix, full, 26 combinations | every form of 1.12 (tuple, `_`, record by name, renamed, with a default, by its type's name by place and by name, anonymous record, list rest and defaults, dict by bare names and by whole-number keys, nested) × `const` and `let` |
| [mix-combo-places.cases.toml](mix-combo-places.cases.toml) | mix | positive, 8 rows | nested patterns in a `for`, `match` arms, a `select` arm, after a `catch` name, an `if let` block, a lambda, a task's result, a `match` arm's `let` |
| [mix-combo-features.cases.toml](mix-combo-features.cases.toml) | mix | positive, 6 rows | tasks' tuples, `try` in error functions, a record parameter with contracts, a generic function with a closure, an anonymous record a function gives, a tuple a lambda copied |
| [mix-combo-function-values.cases.toml](mix-combo-function-values.cases.toml) | mix | positive, 13 rows | named functions, lambdas, closures and generic functions in lists (one, first and rest), tuples (type written and worked out), records (by type, renamed), anonymous records, a dict of handlers with a default, union payloads, three levels deep, then called |
| [nest-combo-levels.cases.toml](nest-combo-levels.cases.toml) | nest | positive, 9 rows | two, three and five levels: tuples in a list and a dict, a record's list of tuples, a tuple of a record of a dict, a `for` over a dict of tuples, tuple-record-list-dict-tuple, tuple-record-list-union-optional, optional-variant-tuple-record-literal in `match`, records in a list rest |
| [nest-tuple-patterns-in-other-patterns.cases.toml](nest-tuple-patterns-in-other-patterns.cases.toml) | nest | positive, 5 rows | a tuple pattern in a list literal's, a short list's, a dict's with a default, beside a rest, a record's in a `let` |
| [types-combo-nested.matrix.toml](types-combo-nested.matrix.toml) | types | positive; matrix, pairwise | every type of values.toml two levels down: a tuple in a list, a record in a tuple, a list in a dict, an anonymous record in a tuple, a record in a record × `const` and `let` |
| [types-combo-limits.cases.toml](types-combo-limits.cases.toml) | types | positive, 16 rows from values.toml | each whole-number and sized type's smallest and largest value through a tuple holding a list |
| [types-combo-kinds.cases.toml](types-combo-kinds.cases.toml) | types | positive, 8 rows | distinct types in a tuple, a list rest and a record; a frozen record and an unfrozen copy of its part; generic functions and records; a list of optionals |
| [edges-combo-nested.cases.toml](edges-combo-nested.cases.toml) | edges | positive, 9 rows | a missing part's own default, an empty inner list, a missing inner dict, an empty rest in a tuple, `_` at every level, Unicode keys, a rest alone, whole-number keys, six names |
| [layout-combo-patterns.matrix.toml](layout-combo-patterns.matrix.toml) | layout | positive; matrix, full, 36 combinations | six pattern forms × on one line, one part a line, tabs, CR LF, block comments, line comments (1.1, 1.2) |
| [layout-last-comma.cases.toml](layout-last-comma.cases.toml) | layout | positive, 4 rows | a pattern in braces over lines, with and without a last comma |
| [misuse-combo-may-not-match.cases.toml](misuse-combo-may-not-match.cases.toml) | misuse | negative, 9 rows | a variant, a text, number, `Bool` or `Char` literal, a range, `none`, or a record pattern on an optional, nested in a list, dict, tuple or record pattern: `check` (1.12 gives no code) |
| [misuse-combo-names.cases.toml](misuse-combo-names.cases.toml) | misuse | negative, 8 rows | a nested missing field, a pattern's name changed after `const`, `for` and `match`, a nested optional used as a number, `_` read, a field's name beside a place, a frozen part changed |
| [misuse-combo-unused-name-in-a-nested-pattern](misuse-combo-unused-name-in-a-nested-pattern.kav) | misuse | warning | a name a nested pattern takes and never reads |
| [misuse-combo-function-values.cases.toml](misuse-combo-function-values.cases.toml) | misuse | negative, 7 rows | an `inout` function in a list or tuple (`wrong-place`), a taken-out function called with too many, wrong-typed or named arguments, two compared with `==`, a function that can fail in a type that says it can't |
| [misuse-rest-before-another-name](misuse-rest-before-another-name.kav) | misuse | negative | `[...rest, last]` |
| [fails-combo-panic-for-a-missing-part](fails-combo-panic-for-a-missing-part.kav) | fails | failure | taking a value apart never fails while running: a missing list item or dict key gives `none` or the default (1.12), and a pattern that may not match is refused while compiling; a `none` it gives may still be read with `?? panic(…)` |
| [recipes-route-table-of-handlers](recipes-route-table-of-handlers.kav) | recipes | positive | a dict pattern takes handlers out of a route table, with a default for a missing route |
| [recipes-order-lines-report](recipes-order-lines-report.kav) | recipes | positive | text lines taken apart by list patterns into records, then by a `for` with the record's type name |
