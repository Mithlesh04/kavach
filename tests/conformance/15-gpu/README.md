# tests/conformance/15-gpu/

Conformance tests for spec chapter [15. GPU](../../../docs/spec/15-gpu/README.md). Format: [../README.md](../README.md). These lists are short, so they run on the CPU; `tools/cli/tests/textures.rs` samples textures, `tools/cli/tests/gpu.rs` runs `map`s, `filter`, `sum`, `min` and `max` on the GPU (`KAVACH_GPU=on` and `check`), `tools/cli/tests/gpu_choice.rs` chooses among GPUs listed by `KAVACH_FAKE_GPUS` and real ones (15.6), `tools/cli/tests/gpu_split.rs` splits a `map` across two of them, and `tools/cli/tests/gpu_passes.rs` runs a `map` in several passes of the GPU, `tools/cli/tests/gpu_slices.rs` slices lists in GPU memory there (15.4), `tools/cli/tests/gpu_vec.rs` runs a matrix's `inverse() ?? fallback` there (15.1), `tools/cli/tests/gpu_kept.rs` keeps lists there and runs kernels on them (15.7), `tools/cli/tests/gpu_features.rs` runs subgroups and 64-bit atomics there and panics where there are none (15.8), `tools/cli/tests/gpu_groups.rs` runs unsafe kernels in groups there (15.9), and `tools/cli/tests/gpu_tables.rs` runs sums per key and `filter` of records and tables there (15.5).

| Section | Test | Rule | Result |
|---|---|---|---|
| 15.1, 15.2 | [gpu-fn-maps-a-list.kav](gpu-fn-maps-a-list.kav) | A `gpu fn`, or a lambda calling one, maps a list; literals in it are 32-bit. | runs |
| 15.1 | [gpu-fn-takes-32-bit-types.kav](gpu-fn-takes-32-bit-types.kav) | A `gpu fn` takes and gives only `Float32`, `Int32`, `UInt32` and `Bool`, and records and tuples of them. | compile error |
| 15.1 | [gpu-fn-takes-and-gives-records.kav](gpu-fn-takes-and-gives-records.kav) | A `gpu fn` takes and gives records and tuples of the four types, reading their fields and making new ones. | runs |
| 15.1 | [gpu-fn-calls-only-gpu-fns.kav](gpu-fn-calls-only-gpu-fns.kav) | A `gpu fn` calls only other `gpu fn`s, conversions and `abs`, `min`, `max`, `clamp`. | compile error |
| 15.1, 14.15 | [gpu-fn-draws-from-a-key.kav](gpu-fn-draws-from-a-key.kav) | A `gpu fn` may call `fold` with a `UInt32`, and `uniform` and `normal` of `Float32`, on a `random.Key`, and gets the CPU's bits. | runs |
| 15.1, 14.15 | [gpu-fn-folds-a-key-with-a-uint32.kav](gpu-fn-folds-a-key-with-a-uint32.kav) | In a `gpu fn`, `key.fold(i)` takes a `UInt32`: an `Int32` is a compile error that says to convert it. | compile error |
| 15.1 | [gpu-fn-has-no-recursion.kav](gpu-fn-has-no-recursion.kav) | A `gpu fn` can't reach itself through calls. | compile error |
| 15.2 | [gpu-overflow-panics.kav](gpu-overflow-panics.kav) | Whole-number overflow in a `gpu fn` panics as on the CPU. | panic |
| 15.2 | [gpu-maps-records-and-tuples.kav](gpu-maps-records-and-tuples.kav) | A lambda calling `gpu fn`s maps a list of records or tuples of the four types, reading their fields. | runs |
| 15.1, 14.5 | [gpu-fn-uses-math.kav](gpu-fn-uses-math.kav) | A `gpu fn` may use `math.sqrt`, `floor`, `ceil`, `round` and `pow` on `Float32`. | runs |
| 15.1 | [gpu-fn-has-no-inout.kav](gpu-fn-has-no-inout.kav) | A `gpu fn` gives its result back; it can't take `inout` parameters. | compile error |
| 15.1 | [gpu-fn-uses-no-capabilities.kav](gpu-fn-uses-no-capabilities.kav) | A `gpu fn` can't use capabilities: reading a file in one is a compile error that says so. | compile error |
| 15.2 | [gpu-sum-min-max-of-whole-numbers.kav](gpu-sum-min-max-of-whole-numbers.kav) | `sum`, `min` and `max` of `Int32` or `UInt32` give the CPU's answers, and a sum that overflows panics as the CPU adds it. | panic |
| 15.2 | [gpu-sums-in-a-loop-run-in-order.kav](gpu-sums-in-a-loop-run-in-order.kav) | A loop's sums the loop doesn't wait for are added in order, each with its checks, before any code after the loop. | panic |
| 15.2 | [gpu-filter-keeps-the-order.kav](gpu-filter-keeps-the-order.kav) | `filter` of a list a GPU `map` made keeps the items the CPU keeps, in their order. | runs |
| 15.2 | [gpu-chained-maps-run-as-one.kav](gpu-chained-maps-run-as-one.kav) | `map`s chained in one expression give the results of each `map` in turn, on the GPU as on the CPU, with each lambda's captured values. | runs |
| 15.2, 2.2 | [gpu-range-map-makes-no-list.kav](gpu-range-map-makes-no-list.kav) | `(a..b).map(f)` on the GPU gives the CPU's list: each item is the range's start plus its place, and no list of the range's numbers is made first. | runs |
| 15.2 | [gpu-map-reads-a-captured-records-field.kav](gpu-map-reads-a-captured-records-field.kav) | A GPU `map` reading a field of a captured record captures that field as a number of its own, with no warning. | runs |
| 15.3 | [gpu-vertex-and-fragment-fns-run-on-the-cpu.kav](gpu-vertex-and-fragment-fns-run-on-the-cpu.kav) | A gpu vertex fn and a gpu fragment fn are ordinary functions on the CPU too. | runs |
| 15.3 | [gpu-vertex-fn-gives-a-position.kav](gpu-vertex-fn-gives-a-position.kav) | A gpu vertex fn gives a record with the field `position`, four `Float32`s. | compile error |
| 15.3 | [gpu-fragment-fn-takes-what-the-vertex-fn-gives.kav](gpu-fragment-fn-takes-what-the-vertex-fn-gives.kav) | `gpu.pipeline`'s fragment fn takes what its vertex fn gives. | compile error |
| 15.3 | [frame-draw-gives-what-the-vertex-fn-takes.kav](frame-draw-gives-what-the-vertex-fn-takes.kav) | `frame.draw` gives the instances and shared value its pipeline's vertex fn takes: a second parameter is the instance. | compile error |
| 15.3 | [gpu-pipeline-takes-gpu-fns.kav](gpu-pipeline-takes-gpu-fns.kav) | `gpu.pipeline` takes a gpu vertex fn and a gpu fragment fn, by name. | compile error |
| 15.3 | [gpu-pipeline-depth-is-true-or-false.kav](gpu-pipeline-depth-is-true-or-false.kav) | `depth:` of `gpu.pipeline` is written `true` or `false`: it is part of the pipeline, compiled before it draws. | compile error |
| 15.3 | [gpu-fragment-fn-takes-textures-after-its-input.kav](gpu-fragment-fn-takes-textures-after-its-input.kav) | After what the vertex fn gives, a gpu fragment fn takes only `Texture`s. | compile error |
| 15.3 | [frame-draw-gives-the-textures-its-fragment-fn-reads.kav](frame-draw-gives-the-textures-its-fragment-fn-reads.kav) | `frame.draw` gives the textures its pipeline's fragment fn takes, as `textures:`. | compile error |
| 15.3 | [gpu-fn-reads-a-texture-only-by-sample.kav](gpu-fn-reads-a-texture-only-by-sample.kav) | `sample` and `sample_dir` are the calls on a `Texture` a gpu fn can make. | compile error |
| 15.3, 14.28 | [gpu-fn-uses-std-vec.kav](gpu-fn-uses-std-vec.kav) | A gpu fn may use std.vec's types of Float32, their operators and methods; a vertex fn's position and a fragment fn's color may be a Vec4. | runs |
| 15.1, 14.28 | [gpu-fn-inverse-or-a-fallback.kav](gpu-fn-inverse-or-a-fallback.kav) | A `gpu fn` uses `m.inverse() ?? fallback` on a `Mat3` or `Mat4`: the inverse when the determinant isn't 0, else the fallback. | runs |
| 15.1 | [gpu-fn-inverse-needs-a-fallback.kav](gpu-fn-inverse-needs-a-fallback.kav) | A `gpu fn` has no optional values: `m.inverse()` without `?? fallback` is a compile error. | compile error |
| 14.24, 8.1 | [gpu-screen-needs-window.kav](gpu-screen-needs-window.kav) | Drawing changes the program's own windows, so a `pub` function that calls `gpu.screen` must say `uses Window`. | compile error |
| 14.24 | [gpu-texture-pixels-are-four-per-pixel.kav](gpu-texture-pixels-are-four-per-pixel.kav) | `gpu.texture`'s pixels are four for each pixel: another length than `width * height * 4` is a panic. | panic |
| 15.1 | [gpu-fn-calls-no-plain-fn.kav](gpu-fn-calls-no-plain-fn.kav) | A `gpu fn` calls only other `gpu fn`s: calling a plain `fn` of the same types is a compile error. | compile error |
| 15.1, 2.1 | [gpu-fn-converts-and-clamps.kav](gpu-fn-converts-and-clamps.kav) | A `gpu fn` may convert between `Float32`, `Int32` and `UInt32`, and use `abs`, `min`, `max` and `clamp`. | runs |
| 15.1 | [gpu-fn-gives-only-32-bit-types.kav](gpu-fn-gives-only-32-bit-types.kav) | A `gpu fn` gives only `Float32`, `Int32`, `UInt32` and `Bool`, or records and tuples of them. | compile error |
| 15.1 | [gpu-fn-has-no-error-type.kav](gpu-fn-has-no-error-type.kav) | A `gpu fn` can't fail: `!` in its signature is a compile error. | compile error |
| 15.1 | [gpu-fn-has-no-match.kav](gpu-fn-has-no-match.kav) | A `gpu fn`'s body uses only the statements 15.1 lists (`if` and `else`, `while`, `for` over a range, `return`, …): `match` is not one. | compile error |
| 15.1 | [gpu-fn-locals-are-32-bit.kav](gpu-fn-locals-are-32-bit.kav) | A `gpu fn`'s `const` and `let` hold only the 32-bit types and `Bool`. | compile error |
| 15.1 | [gpu-fn-makes-no-lists.kav](gpu-fn-makes-no-lists.kav) | A `gpu fn` uses no lists, in its body as in its signature. | compile error |
| 15.1 | [gpu-fn-power-is-float32-only.kav](gpu-fn-power-is-float32-only.kav) | In a `gpu fn`, `**` works on `Float32` only; on whole numbers it is a compile error. | compile error |
| 15.1 | [gpu-fn-record-fields-are-32-bit.kav](gpu-fn-record-fields-are-32-bit.kav) | The records a `gpu fn` takes have fields only of `Float32`, `Int32`, `UInt32` and `Bool`. | compile error |
| 15.1 | [gpu-fn-records-have-at-most-16-fields.kav](gpu-fn-records-have-at-most-16-fields.kav) | A record a `gpu fn` takes or gives has 1 to 16 fields. | compile error |
| 15.1 | [gpu-fn-takes-a-record-of-12-fields.kav](gpu-fn-takes-a-record-of-12-fields.kav) | A `gpu fn` takes and gives records of up to 16 fields: a `map` of records of 12 fields, and a vertex fn that hands its instance of 12 fields to one. | runs |
| 15.1, 15.2 | [gpu-fn-maps-records-of-one-field.kav](gpu-fn-maps-records-of-one-field.kav) | A `gpu fn` takes and gives records of one field: a `map` of them gives the CPU's items. | runs |
| 15.1, 14.5 | [gpu-fn-uses-angles-exp-and-ln.kav](gpu-fn-uses-angles-exp-and-ln.kav) | A `gpu fn` may use `math.sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp` and `ln` on `Float32`; they give a `Float32`. | runs |
| 15.1, 14.5 | [gpu-fn-uses-math-abs-min-max-and-clamp.kav](gpu-fn-uses-math-abs-min-max-and-clamp.kav) | A `gpu fn` may call `math.abs`, `math.min`, `math.max` and `math.clamp`, as it may the methods. | runs |
| 15.1, 14.5 | [gpu-fn-uses-log2-and-exp2.kav](gpu-fn-uses-log2-and-exp2.kav) | A `gpu fn` may use `math.log2` and `math.exp2` on `Float32`. | runs |
| 15.1, 14.5 | [gpu-fn-has-no-log1p.kav](gpu-fn-has-no-log1p.kav) | `math.log1p`, like `log`, `expm1`, `erf` and `gamma`, is for the CPU only: a `gpu fn` can't call it. | compile error |
| 15.1, 14.5 | [gpu-fn-uses-hyperbolic-functions.kav](gpu-fn-uses-hyperbolic-functions.kav) | A `gpu fn` may use `math.sinh`, `cosh`, `tanh`, `asinh`, `acosh` and `atanh` on `Float32`. | runs |
| 15.1, 14.5 | [gpu-fn-uses-trunc-sign-fma-and-degrees.kav](gpu-fn-uses-trunc-sign-fma-and-degrees.kav) | A `gpu fn` may use `math.trunc`, `sign`, `fma`, `to_radians` and `to_degrees` on `Float32`. | runs |
| 15.1, 14.5 | [gpu-fn-has-no-round-to-places.kav](gpu-fn-has-no-round-to-places.kav) | `math.round(x, places)` is for the CPU only: a `gpu fn` can't call it, though it may call `math.round(x)`. | compile error |
| 15.1, 14.5 | [gpu-fn-has-no-round-half-to-even.kav](gpu-fn-has-no-round-half-to-even.kav) | `math.round(x, even: true)` is for the CPU only: a `gpu fn` can't call it. | compile error |
| 15.1 | [gpu-fn-uses-no-maps.kav](gpu-fn-uses-no-maps.kav) | A `gpu fn` uses no maps. | compile error |
| 15.1 | [gpu-fn-uses-no-text.kav](gpu-fn-uses-no-text.kav) | A `gpu fn` uses no text. | compile error |
| 15.1 | [gpu-fn-uses-while-if-and-return.kav](gpu-fn-uses-while-if-and-return.kav) | A `gpu fn` may use `let`, assignment, `if` and `else`, `while`, `for` over a range and `return`. | runs |
| 15.1, 15.2 | [gpu-results-match-direct-calls.kav](gpu-results-match-direct-calls.kav) | A `map` gives what calling its `gpu fn` on each item directly gives: the code and the results are the same wherever it runs. | runs |
| 15.2 | [gpu-chained-map-panic-gives-its-message.kav](gpu-chained-map-panic-gives-its-message.kav) | A panic in the second of two chained `map`s stops the work with that map's message, as on the CPU. | panic |
| 15.2, 5.6 | [gpu-division-by-zero-panics.kav](gpu-division-by-zero-panics.kav) | Whole-number division by zero in a `gpu fn` that a `map` runs panics, as it does on the CPU. | panic |
| 15.2, 2.2 | [gpu-mapped-list-changes-by-copy.kav](gpu-mapped-list-changes-by-copy.kav) | A list a GPU `map` made is an ordinary list: changing a second holder of it copies it first. | runs |
| 15.2 | [gpu-maps-in-a-loop-are-read-after-it.kav](gpu-maps-in-a-loop-are-read-after-it.kav) | A loop of `map`s feeding each result to the next gives, at the first read after the loop, every item as the CPU works it out. | runs |
| 15.3, 14.24 | [frame-draw-vertices-are-what-the-vertex-fn-takes.kav](frame-draw-vertices-are-what-the-vertex-fn-takes.kav) | `frame.draw`'s vertices are a list of the record its pipeline's vertex fn takes first. | compile error |
| 15.3 | [gpu-fragment-fn-gives-a-color.kav](gpu-fragment-fn-gives-a-color.kav) | A `gpu fragment fn` gives a color: four `Float32`s, or a `Vec4<Float32>`. | compile error |
| 15.3 | [gpu-only-fragment-fns-take-textures.kav](gpu-only-fragment-fns-take-textures.kav) | Only a `gpu fragment fn` takes textures: a `gpu vertex fn` taking a `Texture` is a compile error. | compile error |
| 15.3, 1.6 | [gpu-vertex-and-fragment-are-names-elsewhere.kav](gpu-vertex-and-fragment-are-names-elsewhere.kav) | `vertex` and `fragment` are words only between `gpu` and `fn`; anywhere else they are ordinary names. | runs |
| 15.3 | [gpu-vertex-fields-are-numbers.kav](gpu-vertex-fields-are-numbers.kav) | A vertex's fields are `Float32`s, `Int32`s or `UInt32`s: a `Bool` field is a compile error. | compile error |
| 15.3, 15.1 | [gpu-vertex-fn-follows-gpu-fn-rules.kav](gpu-vertex-fn-follows-gpu-fn-rules.kav) | A `gpu vertex fn` follows the rules of a `gpu fn`: it can't print. | compile error |
| 15.3 | [gpu-vertex-fn-gives-float32-fields.kav](gpu-vertex-fn-gives-float32-fields.kav) | Besides `position`, the fields a `gpu vertex fn` gives to the fragment fn are `Float32`s. | compile error |
| 15.3, 5.6 | [gpu-vertex-fn-panics-on-the-cpu.kav](gpu-vertex-fn-panics-on-the-cpu.kav) | A `gpu vertex fn` called on the CPU panics on whole-number overflow, as any other function does. | panic |
| 15.3 | [gpu-vertex-fn-takes-at-most-three-records.kav](gpu-vertex-fn-takes-at-most-three-records.kav) | A `gpu vertex fn` takes one, two or three records: the vertex, the instance and the shared value. | compile error |
| 15.3 | [gpu-vertex-fn-takes-records.kav](gpu-vertex-fn-takes-records.kav) | What a `gpu vertex fn` takes are records, not bare numbers. | compile error |
| 15.6, 8.1 | [gpu-choosing-needs-uses-gpu.kav](gpu-choosing-needs-uses-gpu.kav) | Choosing a GPU needs `uses Gpu`: a `pub` function with `on gpu(n)` must say so. | compile error |
| 15.6, 14.24, 8.1 | [gpu-devices-needs-uses-gpu.kav](gpu-devices-needs-uses-gpu.kav) | Listing the GPUs with `gpu.devices()` needs `uses Gpu`. | compile error |
| 15.6 | [gpu-map-needs-no-capability.kav](gpu-map-needs-no-capability.kav) | A `gpu fn` and its `map` need no capability when the code chooses no GPU. | runs |
| 15.6, 4.9 | [gpu-numbers-start-at-zero.kav](gpu-numbers-start-at-zero.kav) | GPUs are numbered from 0: a negative number written in `on gpu(n)` is a compile error. | compile error |
| 15.6 | [gpu-n-fn-takes-a-number.kav](gpu-n-fn-takes-a-number.kav) | `gpu(n) fn` takes a device's number written in the code. | compile error |
| 15.3 | [gpu-fragment-fn-reads-the-shared-value.kav](gpu-fragment-fn-reads-the-shared-value.kav) | A `gpu fragment fn` may take the draw's shared value after its input; a vertex fn that doesn't read it need not take it. | runs |
| 15.3, 14.5 | [gpu-fwidth-only-in-a-fragment-fn.kav](gpu-fwidth-only-in-a-fragment-fn.kav) | `math.fwidth` works only in a `gpu fragment fn`. | compile error |
| 15.3 | [gpu-a-vertex-and-instance-have-16-fields.kav](gpu-a-vertex-and-instance-have-16-fields.kav) | A vertex and an instance have at most 16 fields between them. | compile error |
| 15.3 | [gpu-an-instance-of-14-fields-draws.kav](gpu-an-instance-of-14-fields-draws.kav) | A vertex's, an instance's or a shared value's fields are 1 to 16: an instance of 14 fields beside a vertex of 2 draws. | runs |
| 15.6 | [gpu-map-on-takes-a-device.kav](gpu-map-on-takes-a-device.kav) | `on:` on a `map` takes a `GpuDevice` from `gpu.devices()`, not a number. | compile error |
| 15.6 | [gpu-one-map-runs-on-one-gpu.kav](gpu-one-map-runs-on-one-gpu.kav) | A lambda given to `map` can't call `gpu(n) fn`s of two numbers. | compile error |
| 15.6, 14.24 | [gpu-on-gives-the-same-values.kav](gpu-on-gives-the-same-values.kav) | A `map` gives the same values on every device `gpu.on` or `on:` chooses. | runs |
| 15.6 | [gpu-missing-device-stops-at-start.kav](gpu-missing-device-stops-at-start.kav) | A `gpu(n) fn` naming a GPU the machine doesn't have stops the program at its start. | exit 1 |
| 15.6 | [gpu-choosing-a-missing-device-panics.kav](gpu-choosing-a-missing-device-panics.kav) | A GPU number worked out while running that names no device is a panic. | panic |
| 15.6, 15.5 | [gpu-split-map-keeps-the-order.kav](gpu-split-map-keeps-the-order.kav) | A `map` split across GPUs gives each item what its `gpu fn` gives it, in the list's order, and the sum of the results is the same exact sum. | runs |
| 15.4, 2.19 | [gpu-slice-gives-the-cpus-items.kav](gpu-slice-gives-the-cpus-items.kav) | A slice of a list a GPU `map` left in GPU memory gives the CPU's items: the same `#k`, clamping and step, and a `map` or `sum` can follow it. | runs |
| 15.4, 2.19 | [gpu-slice-step-of-zero-panics.kav](gpu-slice-step-of-zero-panics.kav) | A slice of a list in GPU memory works out its step on the CPU first, so a step of 0 panics as on the CPU. | panic |
| 15.4, 2.19, 6.1 | [gpu-map-reads-a-slice-in-place.kav](gpu-map-reads-a-slice-in-place.kav) | A `map` of a slice of a list in GPU memory reads the slice's items where they are and gives the CPU's results; a slice kept while its list changes keeps its own items. | runs |
| 15.4 | [gpu-fn-has-no-slices.kav](gpu-fn-has-no-slices.kav) | A slice in a `gpu fn` is a compile error that says why. | compile error |
| 15.7, 2.19 | [gpu-kept-list-sets-items-in-place.kav](gpu-kept-list-sets-items-in-place.kav) | Setting items of a list a GPU `map` left in GPU memory, by index and by slice, gives the CPU's items, and the next `map` reads the items set. | runs |
| 15.7 | [gpu-kept-list-changes-length-after-sets.kav](gpu-kept-list-changes-length-after-sets.kav) | A change of length of a list kept in GPU memory, after some of its items were set, keeps every item set. | runs |
| 15.7, 14.24 | [gpu-a-drawn-list-is-drawn-with-items-set.kav](gpu-a-drawn-list-is-drawn-with-items-set.kav) | A list a draw used stays in GPU memory, and the next draw draws the items set on it since. | runs |
| 15.7, 14.24 | [gpu-a-draw-sees-the-list-as-it-was.kav](gpu-a-draw-sees-the-list-as-it-was.kav) | A draw sees a list as it was when `frame.draw` was called: setting its items before the frame is shown doesn't change that draw. | runs |
| 15.7 | [gpu-kernel-moves-dots.kav](gpu-kernel-moves-dots.kav) | `gpu.run(f, n, …)` runs a `gpu kernel fn` for each number from 0 to `n - 1`, setting items of its `inout` lists; called directly, a kernel runs one number. | runs |
| 15.7, 3.9 | [gpu-kernel-inout-list-given-once.kav](gpu-kernel-inout-list-given-once.kav) | A list given to `gpu.run` for an `inout` list can't be given twice in the call. | compile error |
| 15.7 | [gpu-kernel-takes-at-most-6-lists.kav](gpu-kernel-takes-at-most-6-lists.kav) | A `gpu kernel fn` takes at most 6 lists. | compile error |
| 15.7, 15.3 | [gpu-kernel-is-a-word-only-before-fn.kav](gpu-kernel-is-a-word-only-before-fn.kav) | `kernel` is a word only between `gpu` and `fn`; elsewhere it is an ordinary name. | runs |
| 15.7, 7.4 | [gpu-run-count-past-int32-panics.kav](gpu-run-count-past-int32-panics.kav) | `gpu.run`'s count is 0 to 2,147,483,647; more is a panic, as a contract's. | panic |
| 15.7, 15.2 | [gpu-kernel-index-out-of-range-panics.kav](gpu-kernel-index-out-of-range-panics.kav) | An index out of range in a kernel panics with the CPU's message and line. | panic |
| 15.3 | [gpu-texture-edges-repeat-and-mirror.kav](gpu-texture-edges-repeat-and-mirror.kav) | `edges: Edges.Repeat` reads the texture again past an edge, `Edges.Mirror` reads it mirrored; `sample` on the CPU blends across the edge as the GPU does. | runs |
| 15.3 | [gpu-repeat-and-mirror-draw-past-the-edge.kav](gpu-repeat-and-mirror-draw-past-the-edge.kav) | Drawn on the GPU, repeating and mirroring textures show as `sample` on the CPU reads them. | runs |
| 15.3 | [gpu-pipeline-draws-lines-and-points.kav](gpu-pipeline-draws-lines-and-points.kav) | `shape: Shape.Lines` draws a line one pixel wide of each two vertices, `Shape.Points` a point of one pixel of each vertex. | runs |
| 15.3 | [gpu-blend-adds-and-multiplies.kav](gpu-blend-adds-and-multiplies.kav) | `blend: Blend.Add` adds the colour, by its opacity, to what is there; `Blend.Multiply` multiplies what is there by it. | runs |
| 15.3 | [gpu-pipeline-shape-is-written-by-name.kav](gpu-pipeline-shape-is-written-by-name.kav) | `shape:` of `gpu.pipeline` is written `Shape.Triangles`, `Shape.Lines` or `Shape.Points`. | compile error |
| 15.3 | [gpu-pipeline-blend-is-written-by-name.kav](gpu-pipeline-blend-is-written-by-name.kav) | `blend:` of `gpu.pipeline` is written `Blend.Over`, `Blend.Add` or `Blend.Multiply`. | compile error |
| 15.7 | [gpu-calls-run-in-program-order.kav](gpu-calls-run-in-program-order.kav) | GPU calls (maps, `gpu.run`s, draws, writes of items) happen in the order the program makes them: each sees what the calls before it wrote. | runs |
| 15.7, 14.24 | [gpu-a-draw-sees-what-a-run-wrote.kav](gpu-a-draw-sees-what-a-run-wrote.kav) | A draw after a `gpu.run` sees the items the run set, where they are. | runs |
| 15.7 | [gpu-atomics-count-into-cells.kav](gpu-atomics-count-into-cells.kav) | `gpu.atomic_add(xs[j], v)` in a kernel adds to an item of an `inout` list of `Int32`s or `UInt32`s safely while other numbers add to it too: a histogram equals the CPU's. | runs |
| 15.7 | [gpu-atomics-min-max-and-compare-exchange.kav](gpu-atomics-min-max-and-compare-exchange.kav) | `gpu.atomic_min` and `atomic_max` keep the smaller or larger value; `gpu.compare_exchange` sets the new value only when the item is the one expected, and gives `(old, swapped)`. | runs |
| 15.7 | [gpu-atomic-add-overflow-panics.kav](gpu-atomic-add-overflow-panics.kav) | `gpu.atomic_add` is checked as `+` is: an overflow panics. | panic |
| 15.7 | [gpu-atomics-only-in-a-kernel.kav](gpu-atomics-only-in-a-kernel.kav) | Atomics work only in a `gpu kernel fn`; anywhere else they are a compile error. | compile error |
| 15.7 | [gpu-kernel-stores-into-a-texture.kav](gpu-kernel-stores-into-a-texture.kav) | A `gpu kernel fn` sets pixels of a texture it takes `inout` with `t.store(x, y, colour)`, linear colours kept in sRGB, and a draw after it shows them. | runs |
| 15.7 | [gpu-kernel-store-outside-panics.kav](gpu-kernel-store-outside-panics.kav) | A kernel's `t.store` of a pixel outside the texture is a panic (a contract), with the CPU's message and line. | panic |
| 15.7 | [gpu-store-only-in-a-kernel.kav](gpu-store-only-in-a-kernel.kav) | `t.store(x, y, colour)` works only in a `gpu kernel fn`; anywhere else it is a compile error. | compile error |
| 15.7 | [gpu-kernel-takes-a-texture-inout.kav](gpu-kernel-takes-a-texture-inout.kav) | A `gpu kernel fn` takes a `Texture` only `inout`, to store into it. | compile error |
| 15.7 | [gpu-kernel-reads-no-texture.kav](gpu-kernel-reads-no-texture.kav) | A `gpu kernel fn` only stores into its textures: `sample` on one is a compile error. | compile error |
| 15.3 | [gpu-fragment-fn-picks-from-a-list-of-textures.kav](gpu-fragment-fn-picks-from-a-list-of-textures.kav) | A `gpu fragment fn` takes a list of textures last and picks one by index for each pixel; an index out of range gives the colour 0 in a draw. | runs |
| 15.3 | [gpu-texture-list-is-read-by-sample.kav](gpu-texture-list-is-read-by-sample.kav) | A fragment fn reads its list of textures only as `xs[i].sample(u, v)` and `xs.len()`. | compile error |
| 15.3, 15.7 | [gpu-draw-reads-shared-lists-by-index.kav](gpu-draw-reads-shared-lists-by-index.kav) | A draw's shared value may hold lists, which its vertex fn and fragment fn read by index, with `Int32` keys and lengths; a set item is drawn at the next draw. | runs |
| 15.3, 3.9 | [gpu-draw-only-reads-shared-lists.kav](gpu-draw-only-reads-shared-lists.kav) | A vertex or fragment fn only reads the lists of the draw's shared value: setting an item is a compile error. | compile error |
| 15.3 | [gpu-shared-value-holds-at-most-6-lists.kav](gpu-shared-value-holds-at-most-6-lists.kav) | A draw's shared value holds at most 6 lists. | compile error |
| 15.3 | [gpu-fragment-fn-gives-several-colours.kav](gpu-fragment-fn-gives-several-colours.kav) | A `gpu fragment fn` may give a record of 2 to 4 colours; a field of another type is a compile error. | compile error |
| 15.3, 14.24.1 | [gpu-shadow-map-darkens-what-is-behind.kav](gpu-shadow-map-darkens-what-is-behind.kav) | `canvas.depths()` and `sample_compare` read a shadow map: what is behind a square seen from the light is dark, as worked out on the CPU; a canvas's depths are 1 until drawn. | runs |
| 15.3 | [gpu-texture-is-compared-or-sampled.kav](gpu-texture-is-compared-or-sampled.kav) | A texture read with both `sample` and `sample_compare` is a compile error. | compile error |
| 15.3 | [gpu-depths-are-read-by-compare-only.kav](gpu-depths-are-read-by-compare-only.kav) | A canvas's depths given for a texture read with `sample` is a panic. | panic |
| 15.3 | [gpu-texture-layers-are-read-by-layer.kav](gpu-texture-layers-are-read-by-layer.kav) | `t.sample(u, v, layer)` reads a layer of a texture made with `layers:`: below 0 the first, past the last the last, on the GPU and the CPU alike. | runs |
| 15.3 | [gpu-cube-map-is-read-by-direction.kav](gpu-cube-map-is-read-by-direction.kav) | `t.sample_dir(x, y, z)` reads 6 square layers as a cube map, on the GPU and the CPU alike. | runs |
| 15.3 | [gpu-sample-dir-needs-a-cube.kav](gpu-sample-dir-needs-a-cube.kav) | `sample_dir` on a texture that isn't 6 square layers is a panic. | panic |
| 15.7, 14.24 | [gpu-draws-are-what-a-kernels-commands-say.kav](gpu-draws-are-what-a-kernels-commands-say.kav) | `frame.draw(p, vertices, draws: commands)` draws what each `DrawCommand` says, so a kernel writing the commands chooses the instances drawn. | runs |
| 15.7 | [gpu-draw-commands-past-their-lists-draw-nothing.kav](gpu-draw-commands-past-their-lists-draw-nothing.kav) | A `DrawCommand` draws the indices from `first`, each plus `base`; one whose corners go past the end of their list draws nothing, and is not a panic. | runs |
| 15.8 | [gpu-subgroups-add-each-subgroup-once.kav](gpu-subgroups-add-each-subgroup-once.kav) | `gpu.subgroup_add` and `subgroup_exclusive_add` give sums over the subgroup: adding each subgroup's sum once gives the whole sum on any GPU with subgroups, and on the CPU, where each number is a subgroup of one. | runs |
| 15.8 | [gpu-subgroups-only-in-a-kernel.kav](gpu-subgroups-only-in-a-kernel.kav) | Subgroup calls work only in a `gpu kernel fn`'s own body; anywhere else they are a compile error. | compile error |
| 15.8 | [gpu-atomics64-change-items-of-int.kav](gpu-atomics64-change-items-of-int.kav) | Where the GPU has 64-bit atomics, a kernel's atomics change items of `Int`s or `UInt64`s, with values made by `Int(x)`, `UInt64(x)`, `<<` and `\|`. | runs |
| 15.8 | [gpu-atomics64-items-only-by-atomics.kav](gpu-atomics64-items-only-by-atomics.kav) | Only atomics change the items of a kernel's list of `Int`s or `UInt64`s: reading one is a compile error. | compile error |
| 15.9 | [gpu-group-kernels-match-the-cpu/](gpu-group-kernels-match-the-cpu/src/main.kav) | An `unsafe gpu kernel fn` runs in groups: its numbers share group memory and wait for each other at `gpu.barrier()`, in loops too, and give the CPU's results. | runs |
| 15.9, 6.4 | [gpu-unsafe-kernel-needs-opt-in.kav](gpu-unsafe-kernel-needs-opt-in.kav) | An `unsafe gpu kernel fn` is `unsafe`: its package needs `unsafe = true` in kavach.toml. | compile error |
| 15.9 | [gpu-barrier-in-a-branch-is-an-error/](gpu-barrier-in-a-branch-is-an-error/src/main.kav) | `gpu.barrier()` inside an `if` is a compile error, as some numbers of the group may never reach it. | compile error |
| 15.9 | [gpu-barrier-only-in-an-unsafe-kernel.kav](gpu-barrier-only-in-an-unsafe-kernel.kav) | `gpu.barrier()` works only in an `unsafe gpu kernel fn`. | compile error |
| 15.9 | [gpu-return-in-an-unsafe-kernel-is-an-error/](gpu-return-in-an-unsafe-kernel-is-an-error/src/main.kav) | `return` is a compile error in an unsafe kernel. | compile error |
| 15.9 | [gpu-run-group-is-for-unsafe-kernels.kav](gpu-run-group-is-for-unsafe-kernels.kav) | `group:` in `gpu.run` given for a kernel that isn't unsafe is a compile error. | compile error |
| 15.9, 7.4 | [gpu-run-groups-must-divide-n/](gpu-run-groups-must-divide-n/src/main.kav) | A group size past 1 to 256, or an `n` that isn't a whole number of groups, is a panic, as a contract's. | panic |
| 15.9 | [gpu-group-memory-fits-every-gpu/](gpu-group-memory-fits-every-gpu/src/main.kav) | An unsafe kernel's group memory past 16,384 bytes in all is a compile error. | compile error |
| 15.5 | [gpu-sum-per-key-keeps-first-seen-order.kav](gpu-sum-per-key-keeps-first-seen-order.kav) | A sum per key of records gives each key's exact sum, keys in the order first seen, wherever it runs. | runs |
| 15.5 | [gpu-filter-of-records-keeps-the-rows.kav](gpu-filter-of-records-keeps-the-rows.kav) | `filter` of records keeps the rows the CPU keeps, in their order, wherever it runs. | runs |
| 15.5, 14.34 | [gpu-table-filter-gives-a-table.kav](gpu-table-filter-gives-a-table.kav) | A table's `filter` and its sum per key run as those of its rows do, and the `filter` gives a table. | runs |
