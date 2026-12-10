# union.parse

`Union.parse(text)` gives the enum variant whose name is `text`, or `none`. It reads names, never values. See spec [2.6](../../../../docs/spec/02-types/06-unions.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-to-a-variant](basic-text-to-a-variant.kav) | basic | positive | A name read |
| n/a | forms | | There is one way to write it: `Type.parse(text)` |
| n/a | layout | | Made by the tool from other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 5 rows | A literal, part of a line, joined text, a call, text that is no name |
| [conformance: enum-helpers-need-an-enum](../../../conformance/02-types/enum-helpers-need-an-enum.kav) | types | conformance | Refused on a union with fields |
| [nest-in-a-list](nest-in-a-list.kav) | nest | positive | Inside a list literal |
| [chain-read-through](chain-read-through.kav) | chain | positive | `?.name()` and `??` after it |
| n/a | places | | A call; where calls may go is covered by `all` and `match` |
| [mix-split-and-match-with-guards.cases.toml](mix-split-and-match-with-guards.cases.toml) | mix | positive, 7 rows | After `split`, matched with a guard and a `none` arm, beside a `catch` |
| [mix-while-until-an-answer](mix-while-until-an-answer.kav) | mix | positive | In a `while` loop until it isn't `none` |
| [mix-named-argument-default](mix-named-argument-default.kav) | mix | positive | Of a parameter's default or a named argument, with `??` |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | A value, other case, spaces, empty text |
| [conformance: enums-list-name-and-parse](../../../conformance/02-types/enums-list-name-and-parse.kav) | edges | conformance | A name no variant has gives `none` |
| [misuse-number-given](misuse-number-given.kav) | misuse | negative | A number given |
| n/a | fails | | It gives `none`, never fails |
| [recipes-read-statuses](recipes-read-statuses.kav) | recipes | positive | Statuses read from the lines of an export |
| [recipes-console-commands](recipes-console-commands.kav) | recipes | positive | Typed commands read as variants |
| [recipes-opening-hours](recipes-opening-hours.kav) | recipes | positive | Opening hours for a day name from a form |
| [stages-written-text-is-worked-out-while-running](stages-written-text-is-worked-out-while-running.kav) | stages | warning, failure | `.unwrap()` of a parse of written text panics while running, not refused |
