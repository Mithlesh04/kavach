# std-tensor

Usage cases for `std.tensor`, Kavach's one array type. Spec [14.33](../../../docs/spec/14-standard-library/33-tensor.md).

`std.tensor` is experimental (spec 12.8, decision 0190), so each item has a `basic` case only; the other categories wait until it is stable. Many more of its rules are in the conformance tests (`tests/conformance/14-standard-library/tensor-*.kav`).

| Folder | Item | About |
|---|---|---|
| [tensor](tensor/README.md) | `std.tensor.Tensor` | the type, with a number of dimensions or a shape |
| [of](of/README.md) | `std.tensor.of` | a tensor of one dimension |
| [of-rows](of-rows/README.md) | `std.tensor.of_rows` | a matrix from its rows |
| [full](full/README.md) | `std.tensor.full` | every number the same |
| [zeros](zeros/README.md) | `std.tensor.zeros` | every number 0 |
| [ones](ones/README.md) | `std.tensor.ones` | every number 1 |
| [eye](eye/README.md) | `std.tensor.eye` | the identity matrix |
| [arange](arange/README.md) | `std.tensor.arange` | numbers by a step |
| [linspace](linspace/README.md) | `std.tensor.linspace` | evenly spaced numbers |
| [random](random/README.md) | `std.tensor.random` | numbers from 0 below 1 |
| [normal](normal/README.md) | `std.tensor.normal` | numbers from the normal distribution |
| [random-int](random-int/README.md) | `std.tensor.random_int` | whole numbers in a range |
| [random-from](random-from/README.md) | `std.tensor.random_from` | numbers from 0 below 1, from a key |
| [normal-from](normal-from/README.md) | `std.tensor.normal_from` | numbers from the normal distribution, from a key |
| [from-bytes](from-bytes/README.md) | `std.tensor.from_bytes` | numbers stored as bytes |
| [len](len/README.md) | `std.tensor.Tensor.len` | how many numbers |
| [dims](dims/README.md) | `std.tensor.Tensor.dims` | how many dimensions |
| [item](item/README.md) | `std.tensor.Tensor.item` | the one number |
| [index](index/README.md) | `std.tensor.Tensor.index` | one number by its place |
| [index-set](index-set/README.md) | `std.tensor.Tensor.index_set` | changing one number |
| [slice](slice/README.md) | `std.tensor.Tensor.slice` | part of a tensor |
| [get](get/README.md) | `std.tensor.Tensor.get` | a number or none |
| [reshape](reshape/README.md) | `std.tensor.Tensor.reshape` | the same numbers in another shape |
| [transpose](transpose/README.md) | `std.tensor.Tensor.transpose` | the last two dimensions swapped |
| [map](map/README.md) | `std.tensor.Tensor.map` | each number through a function |
| [to-rows](to-rows/README.md) | `std.tensor.Tensor.to_rows` | a matrix's rows as lists |
| [convert](convert/README.md) | `std.tensor.Tensor.convert` | each number converted |
| [clamp](clamp/README.md) | `std.tensor.Tensor.clamp` | each number limited |
| [broadcasting](broadcasting/README.md) | `std.tensor.broadcasting` | item by item across shapes |
| [where](where/README.md) | `std.tensor.where` | choosing item by item |
| [eq](eq/README.md) | `std.tensor.Tensor.eq` | equal, item by item |
| [ne](ne/README.md) | `std.tensor.Tensor.ne` | not equal, item by item |
| [mask](mask/README.md) | `std.tensor.Tensor.mask` | numbers a mask picks |
| [any](any/README.md) | `std.tensor.Tensor.any` | whether any passes |
| [all](all/README.md) | `std.tensor.Tensor.all` | whether every one passes |
| [count](count/README.md) | `std.tensor.Tensor.count` | how many pass |
| [sum](sum/README.md) | `std.tensor.Tensor.sum` | the sum, or the sums along an axis |
| [prod](prod/README.md) | `std.tensor.Tensor.prod` | the product |
| [min](min/README.md) | `std.tensor.Tensor.min` | the smallest |
| [max](max/README.md) | `std.tensor.Tensor.max` | the largest |
| [argmin](argmin/README.md) | `std.tensor.Tensor.argmin` | where the smallest is |
| [argmax](argmax/README.md) | `std.tensor.Tensor.argmax` | where the largest is |
| [mean](mean/README.md) | `std.tensor.Tensor.mean` | the mean |
| [var](var/README.md) | `std.tensor.Tensor.var` | the variance |
| [std](std/README.md) | `std.tensor.Tensor.std` | the standard deviation |
| [cumsum](cumsum/README.md) | `std.tensor.Tensor.cumsum` | running sums |
| [sort](sort/README.md) | `std.tensor.Tensor.sort` | sorted numbers |
| [argsort](argsort/README.md) | `std.tensor.Tensor.argsort` | the order that sorts |
| [unique](unique/README.md) | `std.tensor.Tensor.unique` | each number once |
| [percentile](percentile/README.md) | `std.tensor.Tensor.percentile` | a percentile |
| [concatenate](concatenate/README.md) | `std.tensor.concatenate` | parts one after another |
| [stack](stack/README.md) | `std.tensor.stack` | parts along a new axis |
| [split](split/README.md) | `std.tensor.Tensor.split` | equal parts |
| [split-at](split-at/README.md) | `std.tensor.Tensor.split_at` | parts cut at points |
| [matmul](matmul/README.md) | `std.tensor.Tensor.matmul` | the matrix product |
| [inv](inv/README.md) | `std.tensor.Tensor.inv` | the inverse |
| [solve](solve/README.md) | `std.tensor.Tensor.solve` | solving a @ x == b |
| [det](det/README.md) | `std.tensor.Tensor.det` | the determinant |
| [norm](norm/README.md) | `std.tensor.Tensor.norm` | the Euclidean norm |
| [eig](eig/README.md) | `std.tensor.Tensor.eig` | eigenvalues and eigenvectors |
| [svd](svd/README.md) | `std.tensor.Tensor.svd` | the singular value decomposition |
| [fft](fft/README.md) | `std.tensor.Tensor.fft` | the discrete Fourier transform |
| [ifft](ifft/README.md) | `std.tensor.Spectrum.ifft` | the inverse transform |
| [spectrum-abs](spectrum-abs/README.md) | `std.tensor.Spectrum.abs` | each complex number's size |
| [softmax](softmax/README.md) | `std.tensor.Tensor.softmax` | numbers into probabilities |
| [log-softmax](log-softmax/README.md) | `std.tensor.Tensor.log_softmax` | the log of softmax |
| [logsumexp](logsumexp/README.md) | `std.tensor.Tensor.logsumexp` | the log of the sum of exps |
| [sample](sample/README.md) | `std.tensor.Tensor.sample` | drawing an index from logits |
| [assert-close](assert-close/README.md) | `std.tensor.assert_close` | tensors close enough |
| [quant](quant/README.md) | `std.tensor.Quant` | the two quantized layouts, 14.35 |
| [quantize](quantize/README.md) | `std.tensor.Tensor.quantize` | numbers in blocks of 8 or 4 bits |
| [quantized](quantized/README.md) | `std.tensor.Quantized` | a quantized tensor from its bytes |
| [quantized-dequantize](quantized-dequantize/README.md) | `std.tensor.Quantized.dequantize` | its numbers as `Float32`s |
| [quantized-matmul](quantized-matmul/README.md) | `std.tensor.Quantized.matmul` | a quantized matrix times a vector |

NumPy's names (`ndim`, `astype`, `tolist` and the rest of 14.33's table) are not methods: they are compile errors that name Kavach's, so they are habits, in [habits/python](../habits/python/README.md).

## Not covered yet

- The `dims:` and `shape:` in the type: not built yet.
- Setting a slice or a mask (`t[0:2, :] = u`, `t[mask] = x`): only through conformance tests.
- Tensors on the GPU, and slicing them there (14.33, 15.4): not built yet, and their results are the CPU's, so no output would show it.
- `fft`'s exact real and imaginary parts: a zero part may be `-0.0` (14.33), so the basic case prints sizes.
