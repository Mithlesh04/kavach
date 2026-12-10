# bytes.xxhash64

`b.xxhash64() -> UInt64`: the XXH64 hash with seed 0; a check against accidents, not for passwords. Spec [2.13](../../../../docs/spec/02-types/13-bytes.md).

Conformance: [bytes-xxhash64-hashes](../../../conformance/02-types/bytes-xxhash64-hashes.kav) has the reference values used here.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-check-value](basic-check-value.kav) | basic | positive | xxhash64 gives the XXH64 hash of the bytes, a UInt64. |
| n/a | forms | | One form: `b.xxhash64()` |
| n/a | layout | | Made by the tool from the other cases; no line break changes what it means |
| [inputs-slice-parameter](inputs-slice-parameter.kav) | inputs | positive | xxhash64 of a slice given to a function hashes just those bytes. |
| n/a | types | | It takes and gives fixed types; a `Bytes<len: n>` goes where `Bytes` does, as declare-fixed.cases.toml shows |
| [nest-in-a-template](nest-in-a-template.kav) | nest | positive | xxhash64 is filled into a template. |
| [chain-pick-a-bucket](chain-pick-a-bucket.kav) | chain | positive | % works on the UInt64 xxhash64 gives, to pick one of 1000 buckets. |
| n/a | places | | A method call works the same wherever it is written; the inputs and recipes cases put it in functions and loops |
| [mix-with-words-and-records.cases.toml](mix-with-words-and-records.cases.toml) | mix | positive, 5 rows | xxhash64 as a dict key, compared, in a lambda, bucketed by a match, and in a record field |
| [edges.cases.toml](edges.cases.toml) | edges | positive, 2 rows | one row per case; each row says what it shows |
| [misuse-stored-as-int](misuse-stored-as-int.kav) | misuse | negative | xxhash64 gives a UInt64, which is not an Int. |
| n/a | fails | | It never fails: every `Bytes` has a hash |
| [recipes-detect-a-change](recipes-detect-a-change.kav) | recipes | positive | Tell whether data changed since its hash was saved. |
| [recipes-page-cache](recipes-page-cache.kav) | recipes | positive | Cache rendered pages under the hash of their path, rendering each page only once. |
| [recipes-changed-files](recipes-changed-files.kav) | recipes | positive | Compare two snapshots of a folder by the hash of each file, listing what was added, changed or removed. |
| n/a | stages | | The spec gives it no check while compiling: the same values give the same result at every stage |
