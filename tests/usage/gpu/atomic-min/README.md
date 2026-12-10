# std.gpu.atomic_min

`gpu.atomic_min(xs[j], v)` sets `xs[j]` to `xs[j].min(v)` and gives the old value. It works only in a `gpu kernel fn`, on an item of an `inout` list of `Int32`s or `UInt32`s, safely while other runs change it too. Spec [15.7](../../../../docs/spec/15-gpu/07-lists-kept-on-the-gpu.md#157-lists-kept-on-the-gpu).

Experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): it is covered in every category, as a stable item is, and its cases are rewritten when it changes ([format.md](../../format.md)).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-the-smallest-value](basic-the-smallest-value.kav) | basic | positive | Many runs keep the smallest of their values in one item. |
| [forms-old-value-used-or-dropped](forms-old-value-used-or-dropped.kav) | forms | positive | old value used or dropped |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| [inputs-a-value-worked-out](inputs-a-value-worked-out.kav) | inputs | positive | a value worked out |
| [types-32-bit-and-64-bit-items](types-32-bit-and-64-bit-items.kav) | types | positive | 32 bit and 64 bit items |
| [nest-in-a-condition](nest-in-a-condition.kav) | nest | positive | in a condition |
| n/a | chain | | it gives the item's old value, a plain number: nothing is called on it but arithmetic and comparisons, as nest shows |
| [places-in-a-branch-of-the-kernel](places-in-a-branch-of-the-kernel.kav) | places | positive | in a branch of the kernel |
| [mix-one-item-for-each-group](mix-one-item-for-each-group.kav) | mix | positive | one item for each group |
| [edges-the-smallest-int32-and-a-tie](edges-the-smallest-int32-and-a-tie.kav) | edges | positive | the smallest int32 and a tie |
| [misuse-a-list-of-float32](misuse-a-list-of-float32.kav) | misuse | negative | a list of float32 |
| n/a | fails | | a minimum never overflows: it keeps one of the values given (15.7) |
| [recipes-a-histogram-of-scores](../kernel/recipes-a-histogram-of-scores.kav) | recipes | positive | a histogram of scores |
| n/a | stages | | its item and value are known only while running, so every stage gives the same result; a written count below 0 for `gpu.run` is in kernel's stages case |
