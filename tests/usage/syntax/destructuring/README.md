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
| [places-for-pattern](places-for-pattern.kav) | places | positive | A for loop takes each tuple of a list apart into names. |
| [places-let-in-loop](places-let-in-loop.kav) | places | positive | A let pattern inside a loop gives names that may change in that round. |
| [mix-nested-record](mix-nested-record.kav) | mix | positive | A pattern nests: a record inside another record is taken apart in one const. |
| [misuse-renamed-field-missing](misuse-renamed-field-missing.kav) | misuse | negative | Taking a field the record doesn't have is refused, even with a new name for it. |
| [misuse-dict-pattern-in-brackets](misuse-dict-pattern-in-brackets.kav) | misuse | negative | A dict pattern is written in braces, as a dict is: one in brackets is refused with the braces form (Known-bug) |
| [recipes-key-value-lines](recipes-key-value-lines.kav) | recipes | positive | Each `key=value` line is split, and a list pattern with defaults takes the two parts. |
| [stages-list-from-a-call-may-be-short](stages-list-from-a-call-may-be-short.kav) | stages | negative | A list literal with an item for every name gives plain Ints, but a list worked out while running may be shorter, so its names are optional and can't be subtracted. |
| [stages-const-list-gives-plain-types](stages-const-list-gives-plain-types.kav) | stages | positive | A const set to a list literal is taken apart as the literal is: no name can be missing, so the names are plain Ints that add without a default (Known-bug) |
