# compiler/backend/wgsl/

KIR to WGSL: the kernel of each `map` that may run on the GPU (spec [chapter 15](../../../docs/spec/15-gpu/README.md), [decision 0044](../../../docs/decisions/0044-gpu-through-wgpu.md)). The CLI calls `attach` after lowering; the GPU runtime (`runtime/gpu`) compiles each kernel at its first use.

| File | Job |
|---|---|
| [src/lib.rs](src/lib.rs) | `kernel` and `attach`: which `map`s get a kernel, and their stages |
| [src/prelude.rs](src/prelude.rs) | The kernel frame (buffers, checked arithmetic, the stop flag), and scalar types as WGSL types and buffer words |
| [src/expr.rs](src/expr.rs) | KIR function bodies as WGSL functions |
| [src/function.rs](src/function.rs) | A KIR function as a WGSL function: its parameters, locals and body; a kernel's own takes its lists as buffers |
| [src/kernel.rs](src/kernel.rs) | The kernel of a `gpu.run` (spec 15.7): its lists as storage buffers, read or written in place, items read and set with the CPU's range check, its values in a uniform; a list atomics change bound as `atomic<i32>` or `atomic<u32>` |
| [src/group.rs](src/group.rs) | An unsafe kernel, run in groups (spec 15.9): its `Group`, group memory as `var<workgroup>` words, barriers, a `main` that runs whole groups, its size set by the runtime |
| [src/render.rs](src/render.rs) | A pipeline's shaders: the vertex and fragment fns with `vs_main` and `fs_main` around them, and the buffers' layout, depth and texture count first (spec 15.3) |
| [src/wide.rs](src/wide.rs) | A kernel's 64-bit values (spec 15.8): lists of `Int`s or `UInt64`s as `atomic<i64>` or `atomic<u64>`, checked sums and shifts, and the header line `// needs atomics64` |
| [src/subgroup.rs](src/subgroup.rs) | A kernel's subgroup calls (spec 15.8) as WGSL's `subgroupAdd` and kin, a sum checked as `+` is; the header line `// needs subgroups` |
| [src/render_lists.rs](src/render_lists.rs) | The lists a draw's shared value holds, read by index in its vertex and fragment fns: storage buffers after its words, an item out of range read as zero (spec 15.3) |
| [src/targets.rs](src/targets.rs) | A fragment fn giving a record of 2 to 4 colours, each at a location of its own, for several pictures at once (spec 15.3, 14.24.1) |
| [src/texture.rs](src/texture.rs) | A fragment fn's `Texture` parameters as `texture_2d<f32>`, and `sample` through the pipeline's sampler; those read with `sample_compare` as `texture_depth_2d`, compared through `kcompare` (spec 15.3) |
| [src/vec.rs](src/vec.rs) | `std.vec`'s types of `Float32` as WGSL's own `vec2<f32>` to `mat4x4<f32>`, and its methods as WGSL's operations (spec 14.28) |
| [src/values.rs](src/values.rs) | Values' parts: a field of a record, tuple or `std.vec` value, and each type's zero value |
| [src/convert.rs](src/convert.rs) | Conversions, checked as the CPU checks them, and the `std.math` calls a `Float32` power or root arrives as |
| [src/ops.rs](src/ops.rs) | Operators as WGSL, checked and unchecked, and whether written code can stop an item |
| [src/cost.rs](src/cost.rs) | The work per item, roughly, which the runtime weighs against starting the GPU |
| [src/frame.rs](src/frame.rs) | The frame of a kernel of items: its header, the prelude, its structs and captured values, and how it reads an item |
| [src/filter.rs](src/filter.rs) | The kernel of `filter`: run once to count each workgroup's kept items, then to write them (or, for records and tuples, their places) in order |
| [src/grouped.rs](src/grouped.rs) | The kernel of a reduction per key (spec 15.5): each item's key and value, its key's slot found or claimed in a hash table, and atomic 64-bit counts; for sums and counts per key, `count_by`, `unique` and `unique_by`, with `Float32` keys too |
| [src/random.rs](src/random.rs) | `std.random`'s keys (spec 14.15, decision 0181): Threefry-2x32-20, the `Float32` uniform, and the `Float32` normal from the table in `stdlib/random/quantile.kav`, for `fold`, `uniform` and `normal` on a key and `std.random`'s `word` and `normal_of_word`; its tests |
| [src/reduce.rs](src/reduce.rs) | Kernels for `sum`, `min` and `max` of 32-bit whole numbers: one ordered partial per workgroup |
| [src/tests.rs](src/tests.rs) | Kernels written from whole programs: the work estimate, record items |
| [src/tests_chain.rs](src/tests_chain.rs) | The kernels of chains of `map`s (spec 15.2): one kernel for the chain, and none when a record-taking function comes twice |
| [src/tests_kernel.rs](src/tests_kernel.rs) | The kernels of `gpu.run`, written from whole programs and checked as WGSL with no GPU (spec 15.7) |
| [src/tests_group.rs](src/tests_group.rs) | The kernels of unsafe kernels run in groups, checked as WGSL for several sizes, and their run on the CPU (spec 15.9) |
| [src/tests_grouped.rs](src/tests_grouped.rs) | The kernels of sums and counts per key, `unique` and `filter` of records, on lists and tables, checked as WGSL (spec 15.5) |
| [src/tests_draw.rs](src/tests_draw.rs) | Depth, textures, indices and `std.vec`, written and drawn off-screen (spec 15.3, 14.24, 14.28) |
| [src/tests_draw_lists.rs](src/tests_draw_lists.rs) | Lists of a draw's shared value read by index, written and drawn off-screen (spec 15.3) |
| [src/tests_targets.rs](src/tests_targets.rs) | Several colours at once, canvases of floats and canvases' depths compared with, written and drawn off-screen (spec 15.3, 14.24.1) |
| [src/tests_ui.rs](src/tests_ui.rs) | Drawing for user interfaces (spec 14.24.1, 15.3), off-screen: the shared value, `fwidth` and `smoothstep`, the mask, the clip and premultiplied blending |
