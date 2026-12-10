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
| n/a | fails | | taking a value apart never fails while running: a missing list item or dict key gives `none` or the default (1.12), and a pattern that may not match is refused while compiling |
