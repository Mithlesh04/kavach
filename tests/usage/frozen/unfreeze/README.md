# unfreeze

`f.unfreeze()` gives a copy of a frozen value that can change, all the way down. A value sealed with `freeze(key: k)` opens only with `unfreeze(key: k)`, which can fail when the key isn't equal. See spec [2.20](../../../../docs/spec/02-types/20-frozen-values.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-copy-that-can-change](basic-copy-that-can-change.kav) | basic | positive | A copy changed, the frozen value kept |
| n/a | forms | | `unfreeze()` is in basic-copy-that-can-change, `unfreeze(key: …)` in edges-equal-key-opens |
| n/a | layout | | Made by the tool from the other cases |
| [inputs.cases.toml](inputs.cases.toml) | inputs | positive, 4 rows | A field of an item, a method's result, a filtered item, a slice |
| [types.cases.toml](types.cases.toml) | types | positive, one row per built-in type | A frozen list of each type, copied and pushed to |
| [nest-in-a-call](nest-in-a-call.kav) | nest | positive | Given to a function that keeps its parameter |
| [chain-freeze-again](chain-freeze-again.kav) | chain | positive | Frozen again |
| [places-a-functions-result](places-a-functions-result.kav) | places | positive | The last line of a function |
| [mix-change-each-item-in-a-loop](mix-change-each-item-in-a-loop.kav) | mix | positive | Each item of the copy changed in a `for` loop |
| [edges-equal-key-opens](edges-equal-key-opens.kav) | edges | positive | An equal key opens a sealed value |
| [misuse-key-on-an-unsealed-value](misuse-key-on-an-unsealed-value.kav) | misuse | negative | A key for a value with none |
| [conformance: only-a-frozen-value-unfreezes](../../../conformance/02-types/only-a-frozen-value-unfreezes.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [conformance: a-sealed-value-needs-its-key](../../../conformance/02-types/a-sealed-value-needs-its-key.kav) | misuse | conformance | Already a conformance test, linked, not copied |
| [misuse-a-key-left-out](misuse-a-key-left-out.kav) | misuse | negative | a sealed value with no key given |
| [fails-wrong-key-falls-back](fails-wrong-key-falls-back.kav) | fails | positive | A wrong key fails; `catch` gives a fallback (the message is not fixed by the spec) |
| [conformance: a-wrong-key-is-an-error](../../../conformance/02-types/a-wrong-key-is-an-error.kav) | fails | conformance | Already a conformance test, linked, not copied |
| [recipes-apply-a-discount](recipes-apply-a-discount.kav) | recipes | positive | A frozen catalog copied and discounted |
| [recipes-todays-menu-from-a-fixed-one](recipes-todays-menu-from-a-fixed-one.kav) | recipes | positive | a copy of a frozen menu changed for today |
| [recipes-restock-from-a-snapshot](recipes-restock-from-a-snapshot.kav) | recipes | positive | deliveries added to an unfrozen copy of a stock snapshot |
| [conformance: unfreeze-gives-a-copy-that-can-change](../../../conformance/02-types/unfreeze-gives-a-copy-that-can-change.kav) | basic | conformance | Already a conformance test, linked, not copied |
| [conformance: a-key-seals-a-frozen-value](../../../conformance/02-types/a-key-seals-a-frozen-value.kav) | edges | conformance | Already a conformance test, linked, not copied |
| [conformance: a-key-of-the-wrong-type-is-a-compile-error](../../../conformance/02-types/a-key-of-the-wrong-type-is-a-compile-error.kav) | stages | conformance | A key of the wrong type is refused while compiling; a wrong key value fails while running, in fails-wrong-key-falls-back |
