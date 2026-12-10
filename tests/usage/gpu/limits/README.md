# std.gpu.limits

`gpu.limits() -> GpuLimits ! GpuError` says what the GPU that draws can do, and which GPU that is: `device`, `software`, `texture_size`, `textures`, `vertex_fields`, `buffer_bytes`, `list_bytes` and `shared_bytes`. These are the GPU's own limits; Kavach's own rules still hold where they are smaller. With no GPU, not even a software one, it is `Unavailable`. It needs `Window`. Spec [14.24.5](../../../../docs/spec/14-standard-library/24-gpu.md#14245-what-the-gpu-can-do).

What a GPU can do depends on the machine, so the case prints only what holds on every GPU.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-a-shadow-map-the-gpu-allows](basic-a-shadow-map-the-gpu-allows.kav) | basic | positive | the spec's `shadow_size`, and the device it names |
| [conformance: gpu-limits-say-what-the-gpu-has](../../../conformance/14-standard-library/gpu-limits-say-what-the-gpu-has.kav) | basic | conformance | each field in range: already a conformance test, linked, not copied |
| n/a | forms | | one way to write it, with no arguments |
| n/a | layout | | made by the tool from the other cases (format.md); no line break changes what it means |
| n/a | inputs | | it takes no arguments |
| [types-every-field](types-every-field.kav) | types | positive | every field |
| [nest-a-size-within-kavachs-own](nest-a-size-within-kavachs-own.kav) | nest | positive | a size within kavachs own |
| n/a | chain | | it gives a record of numbers, read by its fields, as nest shows |
| [places-in-a-spawned-task](places-in-a-spawned-task.kav) | places | positive | in a spawned task |
| n/a | mix | | its values are the GPU's own (14.24.5): a case prints only what holds on every GPU, as basic, nest and places do |
| n/a | edges | | its values are the GPU's own (14.24.5); Kavach's own limit of 8192 is in nest |
| [conformance: gpu-limits-needs-window](../../../conformance/14-standard-library/gpu-limits-needs-window.kav) | misuse | conformance | without `uses Window` |
| [misuse-needs-window](misuse-needs-window.kav) | misuse | negative | needs window |
| n/a | fails | | with no GPU at all it is `Unavailable`, which no case can make on a machine that has one |
| n/a | recipes | | the basic case is the recipe 14.24.5 gives: a shadow map's size chosen from the GPU |
| n/a | stages | | its values are the GPU's own, known only while running; `check` refuses it without `Window` (misuse) |
