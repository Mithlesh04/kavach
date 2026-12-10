# char.is_digit

`c.is_digit() -> Bool`: whether `c` is one of `0` to `9`, the digits `Int(text)` reads; other scripts' digits are not. Spec [14.2](../../../../docs/spec/14-standard-library/02-built-in-methods.md).

Conformance: [a-char-says-what-kind-it-is](../../../conformance/14-standard-library/a-char-says-what-kind-it-is.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zero](basic-zero.kav) | basic | positive | is_digit is true for a digit from 0 to 9. |
| n/a | forms | | One way to write it: a method call |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-parameter](inputs-parameter.kav) | inputs | positive | is_digit checks each character of a parameter, to accept a postal code. |
| n/a | types | | It takes a Char and gives a Bool |
| [nest-in-a-count](nest-in-a-count.kav) | nest | positive | is_digit is the test inside a count. |
| [chain-after-index](chain-after-index.kav) | chain | positive | is_digit is called on the last character of a text. |
| n/a | places | | It works the same wherever it is written; the recipes case puts it in a function |
| [mix-text-loops-and-optionals.cases.toml](mix-text-loops-and-optionals.cases.toml) | mix | positive, 7 rows | is_digit with continue in a words loop, a match guard, find_index with if let, find with ??, a dict keyed by text, fail and catch, a named argument |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 5 rows | one row per case; each row says what it shows |
| [misuse-on-text](misuse-on-text.kav) | misuse | negative | is_digit is a method of Char, not of text. |
| n/a | fails | | It never fails: every Char gives a Bool (14.2) |
| [recipes-phone-digits](recipes-phone-digits.kav) | recipes | positive | Read only the digits of a phone number typed with a plus, spaces and a dash. |
| [recipes-luhn-check](recipes-luhn-check.kav) | recipes | positive | Check card numbers typed with spaces by the Luhn checksum, reading only their digits. |
| [recipes-split-number-and-unit](recipes-split-number-and-unit.kav) | recipes | positive | Split quantities such as 12kg into their number and unit, reading digits from the start. |
| n/a | stages | | The spec gives no check while compiling for it: a call on literals runs as one on values worked out (14.2) |
