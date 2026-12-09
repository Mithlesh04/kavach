# gpu

Usage tests for running and drawing on the GPU: `gpu fn` and `map` (spec [chapter 15](../../../docs/spec/15-gpu/README.md)) and `std.gpu` (spec [14.24](../../../docs/spec/14-standard-library/24-gpu.md)). Every case that runs says `Needs: gpu`; a case the compiler refuses needs nothing. Results are printed only where the spec fixes them: whole numbers, and `+`, `-`, `*` of `Float32`s that are exact (15.2).

| Item | Covers | Cases |
|---|---|---|
| [gpu-fn](gpu-fn/README.md) | `gpu fn` | 5 + 1 table (5 rows) |
| [map](map/README.md) | `list.map` on the GPU, `on:` | 4 + 1 table (5 rows) + 1 matrix |
| [kernel](kernel/README.md) | `gpu kernel fn`, `gpu.run`, atomics (not built yet) | 4 |
| [canvas](canvas/README.md) | `gpu.canvas`, `frame.clear`, `canvas.pixels` | 3 |
| [texture](texture/README.md) | `gpu.texture` | 3 |
