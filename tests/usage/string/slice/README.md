# string.slice

`s[start:end:step]`: the characters `start..end`, every `step`th, as a new `String`; positions past the end are clamped. Spec [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md).

Conformance: [text-slices-count-characters-and-clamp](../../../conformance/02-types/text-slices-count-characters-and-clamp.kav), [text-slice-clamps-both-ends](../../../conformance/14-standard-library/text-slice-clamps-both-ends.kav), [methods-that-sliced-are-gone](../../../conformance/02-types/methods-that-sliced-are-gone.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-three](basic-first-three.kav) | basic | positive | s[start:end] gives the characters from start up to, not including, end. |
| n/a | forms | | Each part may be left out, counted with `#` or given a step: the edges table has every form |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-computed-ends](inputs-computed-ends.kav) | inputs | positive | The ends of a slice are worked out from variables and from index_of. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-join](nest-in-a-join.kav) | nest | positive | A slice is joined with + to make initials. |
| [chain-then-upper](chain-then-upper.kav) | chain | positive | upper works on a slice of text. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-positions.cases.toml](mix-positions.cases.toml) | mix | positive, 8 rows | in a loop over words, a match on a Char, if let with index_of, a dict key, filter, a tuple, sort_by, a while loop |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 8 rows | one row per case; each row says what it shows |
| [misuse-float-end](misuse-float-end.kav) | misuse | negative | The parts of a slice are Ints, not floats. |
| [fails-step-worked-out-zero](fails-step-worked-out-zero.kav) | fails | failure | A step worked out to 0 panics when the slice runs. |
| [recipes-mask-a-card](recipes-mask-a-card.kav) | recipes | positive | Show only the last four digits of a card number. |
| [recipes-read-a-date](recipes-read-a-date.kav) | recipes | positive | Read a date written as YYYY-MM-DD by cutting out its parts, failing on a bad one. |
| [recipes-group-a-licence-key](recipes-group-a-licence-key.kav) | recipes | positive | Show a licence key in groups of four characters separated by dashes. |
| [stages-written-step-zero](stages-written-step-zero.kav) | stages | negative | A step of 0 written in the code is refused while compiling; worked out while running, it panics (fails-step-worked-out-zero). |
