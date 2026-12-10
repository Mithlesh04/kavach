# string.lines

`s.lines() -> [String]`: the lines of `s`, without their line endings; `"".lines()` is `[]`, and a line break at the end starts no line. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [text-lines-drop-crlf-endings](../../../conformance/14-standard-library/text-lines-drop-crlf-endings.kav), [text-methods-on-empty-text](../../../conformance/14-standard-library/text-methods-on-empty-text.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-two-lines](basic-two-lines.kav) | basic | positive | lines gives the lines of a text without their line breaks. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-text-over-lines](inputs-text-over-lines.kav) | inputs | positive | lines reads a constant written as text over lines. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | The number of lines is filled into a template. |
| [chain-sum-a-column](chain-sum-a-column.kav) | chain | positive | Each line's second word is read as a number and the numbers are added. |
| [places-in-a-for-loop](places-in-a-for-loop.kav) | places | positive | lines runs in the header of a for loop, numbering each line. |
| [mix-match-dicts-and-records.cases.toml](mix-match-dicts-and-records.cases.toml) | mix | positive, 6 rows | lines in match arms on text, into a dict with if let, read into records with catch, in a count lambda, with a labelled break, and in an example line |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-separator-argument](misuse-separator-argument.kav) | misuse | negative | lines takes no separator; split takes one. |
| n/a | fails | | It never fails: every text gives a result (14.2) |
| [recipes-widest-line](recipes-widest-line.kav) | recipes | positive | Find how wide a box must be to hold the longest line of a banner. |
| [recipes-count-log-levels](recipes-count-log-levels.kav) | recipes | positive | Count the log lines of each level, skipping blank lines. |
| [recipes-number-the-lines](recipes-number-the-lines.kav) | recipes | positive | Print a text with right-aligned line numbers in front of its lines, as a code viewer does. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
