# std.gpu.limits

`gpu.limits() -> GpuLimits ! GpuError` says what the GPU that draws can do, and which GPU that is: `device`, `software`, `texture_size`, `textures`, `vertex_fields`, `buffer_bytes`, `list_bytes` and `shared_bytes`. These are the GPU's own limits; Kavach's own rules still hold where they are smaller. With no GPU, not even a software one, it is `Unavailable`. It needs `Window`. Spec [14.24.5](../../../../docs/spec/14-standard-library/24-gpu.md#14245-what-the-gpu-can-do).

What a GPU can do depends on the machine, so the case prints only what holds on every GPU.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-shadow-map-the-gpu-allows](basic-a-shadow-map-the-gpu-allows.kav) | basic | positive | the spec's `shadow_size`, and the device it names |
| [conformance: gpu-limits-say-what-the-gpu-has](../../../conformance/14-standard-library/gpu-limits-say-what-the-gpu-has.kav) | basic | conformance | each field in range: already a conformance test, linked, not copied |
| [conformance: gpu-limits-needs-window](../../../conformance/14-standard-library/gpu-limits-needs-window.kav) | misuse | conformance | without `uses Window` |
| n/a | forms, layout, inputs, types, nest, chain, places, mix, edges, misuse, fails, recipes, stages | | drawing is experimental (spec [12.8](../../../../docs/spec/12-maintainability.md#128-stable-and-experimental-features)): `basic` cases only until it is stable |
