# std.gpu.pipeline

`gpu.pipeline(vertex_fn, fragment_fn) -> Pipeline<V, I, S, T>` draws triangles with a `gpu vertex fn` and a `gpu fragment fn`, compiled for the GPU when it is made. On a GPU drawn through Vulkan, the driver's pipeline cache is kept between runs, in the program's cache folder (`app.cache_dir`, 14.30) under `gpu/`, so a second start needn't compile again. Spec [14.24](../../../../docs/spec/14-standard-library/24-gpu.md), [14.24.4](../../../../docs/spec/14-standard-library/24-gpu.md#14244-pipelines-kept-between-runs) (not built yet).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-kept-between-runs](basic-kept-between-runs.kav) | basic | positive, known bug | the cache file is there after a run: `Known-bug: not built (spec 14.24.4)`; Linux with a Vulkan GPU only |
| [conformance: gpu-pipeline-takes-gpu-fns](../../../conformance/15-gpu/gpu-pipeline-takes-gpu-fns.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | forms, inputs, nest, chain, edges, misuse, fails, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
| n/a | layout, types, places, mix, recipes | | experimental (spec 12.8): basic cases only until it is stable |
