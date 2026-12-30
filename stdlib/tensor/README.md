# stdlib/tensor/

`std.tensor` (spec [14.33](../../docs/spec/14-standard-library/33-tensor/README.md), decisions [0125](../../docs/decisions/0125-kavach-for-ai-work.md) and [0136](../../docs/decisions/0136-tensor-the-one-array-type.md)): numbers in any number of dimensions, Kavach's one array type.

| File | Contents |
|---|---|
| `tensor.kav` | `std.tensor`: `Tensor<T>`, its shape, items, indexing, slicing, masks, and setting numbers, slices and masks; `of`, `of_rows`, `from_bytes`, `full`, `zeros`, `ones`, `eye`, `arange`, `linspace`, `random`, `normal`, `random_int`, `random_from`, `normal_from`, `where`, `concatenate`, `stack`, `assert_close` (by `std.test`'s rule of close floats); the records `Singular`, `Eig`, `Svd` and `Spectrum` |
| `ops.kav` | `std.tensor.ops`: the operators item by item, with broadcasting, each for a tensor or a number on the right; comparisons giving masks, and `&`, `\|`, `~` combining them; `eq`, `ne`, `clamp`; `@` and `matmul(b, fast:)`, with 1-D operands and broadcast batches, through the runtime's product (`runtime/matrix`); `gpu_of`, `gpu_to` and `checked`, which send an operation to the GPU when it takes it, and let `KAVACH_GPU=check` compare (spec 15.10) |
| `reduce.kav` | `std.tensor.reduce`: `sum`, `prod`, `min`, `max`, `argmin`, `argmax`, `mean`, `var`, `std`, `norm`, each of every number or along an axis; `cumsum`; `softmax`, `log_softmax` and `logsumexp`, which take each lane's largest number first so no `exp` overflows |
| `order.kav` | `std.tensor.order`: `sort`, `argsort`, `unique`, `percentile`, `split`, `split_at`, and the work of `concatenate` and `stack`; `sample`, an index drawn from logits by a `random.Key`, with temperature, `top_k` and `top_p` |
| `linalg.kav` | `std.tensor.linalg`: `inv`, `solve` and `det`, by LU decomposition with partial pivoting |
| `decompose.kav` | `std.tensor.decompose`: `eig` of a symmetric matrix (Jacobi) and `svd` (one-sided Jacobi) |
| `fft.kav` | `std.tensor.fft`: `fft` and `ifft` along an axis, radix-2 or Bluestein's, and a `Spectrum`'s `abs` |
| `shapes.kav` | `std.tensor.shapes`: counting, broadcasting, keys of any length, and the lanes along an axis |
| `quant.kav` | `std.tensor.quant` (spec [14.35](../../docs/spec/14-standard-library/35-quantized.md)): `Quantized`, weights in blocks of 32 numbers of 8 or 4 bits with a `Float16` scale each, as GGUF's `Q8_0` and `Q4_0`; `quantize`, `dequantize`, and `q @ x` of a quantized matrix and a vector |
| `drawn.kav` | `std.tensor.drawn`: the numbers of `random` and `normal`, drawn in order through `std.random`, and of `random_from` and `normal_from`, worked out from a `random.Key` ([decision 0181](../../docs/decisions/0181-keyed-random-numbers.md)), a `Float32` tensor's by a `map` that may run on the GPU |
| `exact.kav` | `std.tensor.exact`: float sums that are exact, rounded once (decision 0135) |
