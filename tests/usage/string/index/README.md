# string.index

`s[i]` and `s[#k]`: character `i`, or `k` from the end, as a `Char`; out of range panics. Spec [2.19](../../../../docs/spec/02-types/19-indexing-and-slicing.md).

Conformance: [text-is-indexed-by-characters](../../../conformance/02-types/text-is-indexed-by-characters.kav), [a-character-out-of-range-panics](../../../conformance/02-types/a-character-out-of-range-panics.kav), [text-never-changes-in-place](../../../conformance/02-types/text-never-changes-in-place.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-first-character](basic-first-character.kav) | basic | positive | s[i] gives the character at position i as a Char. |
| n/a | forms | | `s[i]` and `s[#k]` are both in inputs-computed-and-from-end |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-computed-and-from-end](inputs-computed-and-from-end.kav) | inputs | positive | The index is worked out from len, or counted from the end with #. |
| n/a | types | | It takes and gives fixed types, with no generics |
| [nest-in-a-conversion](nest-in-a-conversion.kav) | nest | positive | The Char that an index gives is turned into its code point. |
| [chain-after-upper](chain-after-upper.kav) | chain | positive | An index reads the first character of what upper gives. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-match-loops-and-records.cases.toml](mix-match-loops-and-records.cases.toml) | mix | positive, 6 rows | s[i] and s[#k] in match arms on chars, with a guard and continue, in a map lambda, as a dict key, in a while loop, and as a record's Char field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-compare-with-text](misuse-compare-with-text.kav) | misuse | negative | An index gives a Char, so it is compared with a Char, not text. |
| [fails-negative-worked-out](fails-negative-worked-out.kav) | fails | failure | A negative index worked out at run time panics: a plain number counts from the start. |
| [fails-past-the-end](fails-past-the-end.kav) | fails | failure | An index worked out past the end panics, naming the index and the length. |
| [recipes-initials](recipes-initials.kav) | recipes | positive | Make initials from a full name by reading the first character of each word. |
| [recipes-check-isbn-10](recipes-check-isbn-10.kav) | recipes | positive | Keep the ISBN-10 codes whose check digit is right, reading each character by position. |
| [recipes-crossword-clues](recipes-crossword-clues.kav) | recipes | positive | Note each word's first and last letter for a crossword, kept in a record. |
| [stages-written-negative-index](stages-written-negative-index.kav) | stages | negative | A negative index written in the code is refused while compiling and names the # form; worked out while running, it panics (fails-negative-worked-out). |
