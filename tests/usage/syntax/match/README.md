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
| [places-lambda](places-lambda.kav) | places | positive | A match on one line is the body of a lambda. |
| [places-loop-body](places-loop-body.kav) | places | positive | Inside a loop, a match's value is passed straight to push. |
| [mix-fizzbuzz](mix-fizzbuzz.kav) | mix | positive | A match on a tuple of two remainders, inside a loop, writes FizzBuzz. |
| [misuse-bool-not-covered](misuse-bool-not-covered.kav) | misuse | negative | A match on a Bool must cover both true and false. |
| [misuse-ranges-not-covered](misuse-ranges-not-covered.kav) | misuse | negative | Ranges that miss some Int values don't cover the Int, so the match needs a `_` arm. |
| [misuse-field-name-beside-a-place](misuse-field-name-beside-a-place.kav) | misuse | negative | A variant pattern takes its fields by name or by place, not both: a field's name beside an item taken by place is refused (Known-bug) |
| [recipes-http-status](recipes-http-status.kav) | recipes | positive | An HTTP status code is turned into its text with literal, range and catch-all arms. |
| [stages-arm-keeps-a-known-let-unchecked](stages-arm-keeps-a-known-let-unchecked.kav) | stages | positive | Once a match tests a let, the let is no longer a known value, so a division by it in another arm is not refused while compiling, and the run takes the 0 arm. |
| [union/match: stages-known-value-must-still-cover](../../union/match/stages-known-value-must-still-cover.kav) | stages | negative | a match must cover every variant even when the compiler knows the value; written under union/match, linked, not copied |
