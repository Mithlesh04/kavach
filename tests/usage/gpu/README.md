# gpu

Usage tests for running and drawing on the GPU: `gpu fn` and `map` (spec [chapter 15](../../../docs/spec/15-gpu/README.md)) and `std.gpu` (spec [14.24](../../../docs/spec/14-standard-library/24-gpu.md)). Every case that runs on the GPU says `Needs: gpu`; a case the compiler refuses, or one that calls a `gpu fn` only directly, needs nothing. `gpu fn` and `map` are stable and have every category; drawing, kernels and atomics are experimental (spec [12.8](../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)) and covered in every category too ([format.md](../format.md)), their cases rewritten when they change. Results are printed only where the spec fixes them: whole numbers, and `+`, `-`, `*` of `Float32`s that are exact (15.2).

| Item | Covers | Cases |
|---|---|---|
| [gpu-fn](gpu-fn/README.md) | `gpu fn`, the shift amount in it | 16 + 4 tables (21 rows) |
| [map](map/README.md) | `list.map` on the GPU, `on:` | 11 + 4 tables (23 rows) + 1 matrix |
| [slice](slice/README.md) | slices of a list in GPU memory (15.4) | 7 + 1 table (7 rows) |
| [grouping](grouping/README.md) | grouping, counting, sums per key, joins and tables on the GPU (15.5, not built yet) | 9 + 1 table (5 rows) |
| [kernel](kernel/README.md) | `gpu kernel fn`, `gpu.run`, atomics | 17 |
| [atomic-min](atomic-min/README.md) | `gpu.atomic_min` | 9 |
| [atomic-max](atomic-max/README.md) | `gpu.atomic_max` | 9 |
| [compare-exchange](compare-exchange/README.md) | `gpu.compare_exchange` | 10 |
| [canvas](canvas/README.md) | `gpu.canvas`, `frame.clear`, `canvas.pixels`, the software GPU | 15 |
| [texture](texture/README.md) | `gpu.texture` | 13 |
| [screen](screen/README.md) | `gpu.screen`, `Present` | 10 |
| [vertex-fn](vertex-fn/README.md) | `gpu vertex fn` | 11 |
| [fragment-fn](fragment-fn/README.md) | `gpu fragment fn` | 11 |
| [pipeline](pipeline/README.md) | `gpu.pipeline`, kept between runs (not built yet) | 11 |
| [set-clip](set-clip/README.md) | `frame.set_clip` | 2 + 9 table rows |
| [clear-clip](clear-clip/README.md) | `frame.clear_clip` | 1 + 4 table rows |
| [set-mask](set-mask/README.md) | `frame.set_mask`, `Mask` | 1 + 8 table rows |
| [clear-mask](clear-mask/README.md) | `frame.clear_mask` | 1 + 5 table rows |
| [set-premultiplied](set-premultiplied/README.md) | `frame.set_premultiplied` | 2 + 6 table rows |
| [compressed-texture](compressed-texture/README.md) | `gpu.compressed_texture` | 6 |
| [sample-dir](sample-dir/README.md) | `texture.sample_dir`, cube maps | 9 |
| [sample-compare](sample-compare/README.md) | `texture.sample_compare`, shadow maps | 8 |
| [depths](depths/README.md) | `canvas.depths` | 5 |
| [limits](limits/README.md) | `gpu.limits`, `GpuLimits` (14.24.5) | 5 |
| [lost](lost/README.md) | `GpuError.Lost`, a lost GPU (14.24.6) | 7 |
| [texture16](texture16/README.md) | `gpu.texture16`, textures of 16-bit parts (14.24.1) | 10 + 5 tables (19 rows) |
| [subgroup-add](subgroup-add/README.md) | `gpu.subgroup_add` (15.8) | 8 + 5 tables (19 rows) |
| [tensors](tensors/README.md) | `std.tensor`'s operations on the GPU (15.10) | 6 + 10 tables (57 rows) |

The group's name has no `std-`, so the tool asks it for a type family's dimensions. It has none:

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| n/a | limits, literals, declare, convert, ops | | `gpu fn` and `std.gpu` are a way to run code, not a type family |

## Tables across the items

Each row of these tables is a case of the item its `func` column names.

| Item or file | Category or dimension | Cases | About |
|---|---|---|---|
| [edges-frame-state.cases.toml](edges-frame-state.cases.toml) | edges | positive, 7 rows | at an edge |
| [edges-premultiplied.cases.toml](edges-premultiplied.cases.toml) | edges | positive, 1 row | turned on and off again |
| [fails-set-clip-below-zero.cases.toml](fails-set-clip-below-zero.cases.toml) | fails | failure, 2 rows | a number worked out below zero: a panic |
| [forms-masks.cases.toml](forms-masks.cases.toml) | forms | positive, 3 rows | each other `Mask` |
| [inputs-frame-state.cases.toml](inputs-frame-state.cases.toml) | inputs | positive, 2 rows | values worked out from the canvas |
| [inputs-premultiplied.cases.toml](inputs-premultiplied.cases.toml) | inputs | positive, 1 row | a `Bool` worked out |
| [misuse-frame-state.cases.toml](misuse-frame-state.cases.toml) | misuse | negative, 5 rows | wrong arguments, refused |
| [mix-clip-and-mask.cases.toml](mix-clip-and-mask.cases.toml) | mix | positive, 4 rows | a clip and a mask together |
| [mix-premultiplied.cases.toml](mix-premultiplied.cases.toml) | mix | positive, 2 rows | with `Blend.Add` |
| [places-frame-state.cases.toml](places-frame-state.cases.toml) | places | positive, 4 rows | in a loop or a branch |
| [places-premultiplied.cases.toml](places-premultiplied.cases.toml) | places | positive, 1 row | in a branch |
