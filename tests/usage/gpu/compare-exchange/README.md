# std.gpu.compare_exchange

`gpu.compare_exchange(xs[j], expected, new)` sets `new` when `xs[j]` is `expected`, and gives `(old, swapped)`. It works only in a `gpu kernel fn`, on an item of an `inout` list of `Int32`s or `UInt32`s, safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-only-one-run-claims](basic-only-one-run-claims.kav) | basic | positive | Only one of many runs finds the item still 0 and claims it, so one run is counted. |
| [forms-destructured-or-read-by-place](forms-destructured-or-read-by-place.kav) | forms | positive | destructured or read by place |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-expected-and-new-worked-out](inputs-expected-and-new-worked-out.kav) | inputs | positive | expected and new worked out |
| [types-uint32-and-uint64](types-uint32-and-uint64.kav) | types | positive | uint32 and uint64 |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | in a condition |
| n/a | chain | | it gives a tuple `(old, swapped)`, read by its parts, as forms and nest show |
| [places-in-a-while-loop](places-in-a-while-loop.kav) | places | positive | in a while loop |
| [mix-records-and-a-match](mix-records-and-a-match.kav) | mix | positive | records and a match |
| [edges-expected-or-not](edges-expected-or-not.kav) | edges | positive | expected or not |
| [misuse-a-list-not-inout](misuse-a-list-not-inout.kav) | misuse | negative | a list not inout |
| n/a | fails | | it fails only when the item isn't `expected`, which is its `false`, never an error or a panic (15.7) |
| [recipes-first-finisher-takes-the-prize](recipes-first-finisher-takes-the-prize.kav) | recipes | positive | first finisher takes the prize |
| n/a | stages | | its item and value are known only while running, so every stage gives the same result; a written count below 0 for `gpu.run` is in kernel's stages case |
