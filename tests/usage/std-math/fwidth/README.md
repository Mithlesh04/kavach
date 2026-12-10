# std.math.fwidth

`math.fwidth(x)` is for `Float32`, in a `gpu fragment fn` only: how much `x` changes to the next pixel across and down, on the GPU (15.3); 0 on the CPU ([14.5](../../../../docs/spec/14-standard-library/05-math.md)). What it gives on the GPU depends on the pixels around it, so the cases here run a fragment fn on the CPU, as an ordinary function, where `fwidth` is 0. Anywhere but a `gpu fragment fn` it is a compile error (15.3).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-zero-on-the-cpu](basic-zero-on-the-cpu.kav) | basic | positive | a fragment fn run on the CPU gets 0 |
| n/a | forms |  | one argument, written one way; only `abs`, `min`, `max` and `clamp` have a method form too |
| n/a | layout |  | made by the tool from the other cases |
| n/a | inputs |  | on the CPU every input gives 0; the inputs that matter are pixels on the GPU |
| n/a | types |  | `Float32` only: a `gpu fn` takes no `Float` |
| n/a | nest |  | as for inputs: needs a fragment run on the GPU |
| n/a | chain |  | as for inputs: needs a fragment run on the GPU |
| n/a | places |  | only in a `gpu fragment fn`: basic and recipes show it there, misuse elsewhere |
| n/a | mix |  | needs a frame drawn on the GPU; the recipe mixes it with `max` and `clamp` |
| n/a | edges |  | the GPU's results depend on the pixels and the hardware (15.3) |
| [misuse-outside-fragment](misuse-outside-fragment.kav) | misuse | negative | fwidth works only in a gpu fragment fn; in an ordinary fn it is a compile error |
| [conformance: gpu-fwidth-only-in-a-fragment-fn](../../../conformance/15-gpu/gpu-fwidth-only-in-a-fragment-fn.kav) | misuse | conformance | already a conformance test, linked, not copied |
| n/a | fails |  | never fails: 0 on the CPU |
| [recipes-soft-edge](recipes-soft-edge.kav) | recipes | positive | a circle's edge is softened by one pixel's width; on the CPU fwidth is 0, so the edge is sharp |
| [recipes-striped-flag](recipes-striped-flag.kav) | recipes | positive | stripes with edges soft on the GPU, sharp on the CPU |
| [recipes-grid-lines](recipes-grid-lines.kav) | recipes | positive | grid lines at least a pixel wide |
| n/a | stages |  | only in a `gpu fragment fn`, which a module constant can't be; on the CPU every value gives 0 |
