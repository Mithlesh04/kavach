# bytes.get

`b.get(i) -> UInt8?`: byte `i`, or `none`, a negative `i` too. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-get-and-slice-at-the-edges](../../../conformance/02-types/bytes-get-and-slice-at-the-edges.kav).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-second-byte](basic-second-byte.kav) | basic | positive | get gives byte i as a UInt8?. |
| n/a | forms | | One form: `b.get(i)` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-variable-index](inputs-variable-index.kav) | inputs | positive | get takes its index from a variable, with a default for a missing byte. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-if-let](nest-in-if-let.kav) | nest | positive | get is the value an if let takes apart. |
| [chain-after-bytes](chain-after-bytes.kav) | chain | positive | get reads a byte of what bytes gives. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-loops-and-optionals.cases.toml](mix-with-loops-and-optionals.cases.toml) | mix | positive, 7 rows | get in loops past the end, a while condition, a match with none and a guard, a dict keyed by text, a lambda, and a tuple of optionals |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 3 rows | one row per case; each row says what it shows |
| [misuse-arithmetic-on-optional](misuse-arithmetic-on-optional.kav) | misuse | negative | get gives a UInt8?, so a default is needed before arithmetic. |
| n/a | fails | | It never fails: an index outside the bytes gives `none` |
| [recipes-read-a-version-byte](recipes-read-a-version-byte.kav) | recipes | positive | Read a file's version byte, which an old file doesn't have. |
| [recipes-optional-flags-byte](recipes-optional-flags-byte.kav) | recipes | positive | Read a packet's flags byte, which older senders leave out, and name the flags that are set. |
| [recipes-count-line-endings](recipes-count-line-endings.kav) | recipes | positive | Count a file's Windows and Unix line ends, peeking at the byte after each carriage return. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
