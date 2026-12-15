# 14.35 Quantized tensors

A model run on one's own machine keeps its weights in few bits: 8 or 4 for each number, in blocks of 32 numbers that share one scale. `std.tensor` (14.33) keeps such weights as a `Quantized` tensor, laid out byte for byte as the GGUF files of llama.cpp lay out their `Q8_0` and `Q4_0` tensors. So a model file's weights are used as they are, with no copy, and a matrix of them multiplies a vector of `Float32`s, which is the work of each step of inference.

```kavach
use std.tensor

fn main() {
    const w = tensor.of((0..64).map(i => Float32(i) / 8.0)).reshape([2, 32])
    const q = w.quantize(Quant.Q8)              // 2 blocks of 34 bytes
    print(q.blocks.len())                       // 68
    print(q.dequantize()[1, 0])                 // 4.0307617: 65 steps of 0.06201171875, for 4.0
    const x = tensor.full([32], Float32(1.0))
    print((q @ x).items)                        // [61.9812, 190.5]: each row's sum, near 62.0 and 190.0
}
```

| Written | Gives |
|---|---|
| `Quant.Q8`, `Quant.Q4` | The two layouts, of the union `Quant`: 8 bits for each number (GGUF's `Q8_0`), or 4 (`Q4_0`) |
| `t.quantize(format: Quant) -> Quantized` | The tensor's numbers in blocks of `format`, each block's scale chosen from its numbers (below). For `T: Floating` |
| `Quantized(format: Quant, shape: [Int], blocks: Bytes)` | A quantized tensor of `shape` whose blocks are the bytes `blocks`, as a file holds them; not copied |
| `q.format`, `q.shape`, `q.blocks` | Its layout, its shape, and its bytes, to write to a file |
| `q.dequantize() -> Tensor<Float32>` | Its numbers as `Float32`s, each exactly its block's scale times its whole number |
| `q @ x -> Tensor<Float32>` | The product of a quantized matrix, `[n, k]`, and a vector of `Float32`s, `[k]`: a vector `[n]` (below) |

## The blocks

A quantized tensor's numbers are in `items` order, as a tensor's are (14.33), and cut into blocks of 32. The last size of its shape is a multiple of 32, so every row of a matrix starts a block of its own.

Each block starts with its **scale** `d`, a `Float16` in two bytes, little-endian: IEEE 754's half precision, one bit of sign, five of exponent and ten of fraction. Its whole numbers follow:

- **`Q8`**: 32 bytes, one for each number in order. Each is a whole number `q` from -128 to 127, in two's complement, as an `Int8` is kept. The number is `d × q`. A block is 34 bytes: 8.5 bits for each number.
- **`Q4`**: 16 bytes, two numbers in each. Byte `i` holds number `i` in its low four bits and number `i + 16` in its high four. Each four bits are a whole number `n` from 0 to 15, and the number is `d × (n - 8)`. A block is 18 bytes: 4.5 bits for each number.

```kavach
// One Q4 block: scale 0.5 (the Float16 0x3800), then 16 bytes
const b = Bytes([0x00, 0x38, 0x9F] + (0..15).map(_ => UInt8(0x88)))
const q = Quantized(format: Quant.Q4, shape: [32], blocks: b)
print(q.dequantize()[0])     // 3.5: number 0 is byte 0's low bits, 15 - 8 = 7 steps of 0.5
print(q.dequantize()[16])    // 0.5: number 16 is its high bits, 9 - 8 = 1 step
```

- `Quantized(…)` has the invariant (7.3) that the shape has one dimension or more, sizes of 0 or more, a last size that is a multiple of 32, and that `blocks` holds exactly one block for every 32 numbers: `blocks.len()` is the count over 32, times 34 for `Q8` or 18 for `Q4`. Other bytes are a panic where it is made.
- **No copy.** The tensor holds `blocks` as they are. Bytes from `fs.map(path, at:, len:)` (14.3) stay mapped, so a model of many gigabytes is used where the file is: `Quantized(format: Quant.Q4, shape: [4096, 4096], blocks: try fs.map(path, at: start, len: 4096 * 4096 / 32 * 18))`.
- Each number `d × q` is exact as a `Float32`: a `Float16` has 11 bits and `q` at most 8, so their product fits a `Float32`'s 24. `dequantize` works out each one as a `Float` and gives it with no rounding. A scale that is `inf` or `NaN`, which no quantizer writes, gives `inf` and `NaN` as IEEE 754 says: `0 × inf` is `NaN`.

## Quantizing

`t.quantize(format)` chooses each block's scale from its numbers, then each whole number as the nearest step. Every step is worked out as a `Float`, so the blocks are the same on every machine.

- **`Q8`.** Let `a` be the largest size `|x|` of the block's numbers. The scale `d` is the smallest `Float16` at or above `a / 127`. Each `q` is `x / d` rounded to the nearest whole number, a half away from zero, as `math.round` rounds (14.5). A block of zeros has scale 0 and every `q` 0.
- **`Q4`.** Let `m` be the block's number of largest size, the first if several have it. The scale `d` is `-m / 8`, its size rounded up to the next `Float16` and its sign kept: so `m` becomes 8 steps the way that has 8 (`n` of 0), and the other numbers fit between. Each `q` is `x / d` rounded to the nearest whole number, a half up (`math.floor(x / d + 0.5)`), then kept from -8 to 7; `n` is `q + 8`. A block of zeros has scale 0 and every `q` 0, as for `Q8`, so each of the 16 bytes after its scale is `0x88`.
- **How close.** Since the scale is rounded up, no number is more than 127 steps (8 for `Q4`) from 0, and each comes back near where it was. For `Q8`, `|x - q.dequantize()| ≤ d / 2` for every number. For `Q4`, the same, except for numbers more than 7.5 steps from 0 on the side away from `m`, which become 7 steps: they are within `|d|`. And `d` is within one `Float16` step of `a / 127` (of `|m| / 8` for `Q4`): within `2^-10` of it, relative, unless it is below `2^-14`.
- It requires a tensor of one dimension or more whose last size is a multiple of 32, and numbers that are finite and small enough that each scale fits a `Float16`, whose largest is 65504: sizes up to 65504 × 127 for `Q8`, and 65504 × 8 for `Q4`.

```kavach
const w = tensor.of([1.0] + (0..31).map(_ => -0.5))
const q = w.quantize(Quant.Q8)
print(q.blocks[0:4])            // Bytes(09207fc1): the scale 0x2009, then 127 and -63
print(q.dequantize()[1])        // -0.49651337: -63 steps of 0.00788116455078125
```

llama.cpp's own quantizer rounds the scale to the nearest `Float16` after it works out each `q` with the scale before rounding. Here each `q` is worked out with the scale the block keeps, rounded up, so the bounds above hold for every number. A `q` may then differ by one from llama.cpp's.

## The product

`q @ x` multiplies a quantized matrix by a vector, as `@` of two tensors does (14.33): number `i` of the result is the sum of row `i`'s numbers times `x`'s. Weights are read once for each vector, which is what each new token of a language model needs.

- `q` has two dimensions, `[n, k]`, and `x` is a `Tensor<Float32>` of one, `[k]`: what `matmul` requires. The result is a `Tensor<Float32>` of shape `[n]`. A `k` that doesn't match is a panic naming both shapes, as for `@` of tensors: `` `@` needs [2, 64]'s last size (64) to match [32]'s size (32) ``.
- **The rounding.** For each row, each block's 32 products `q × x` are worked out as `Float`s, which is exact (`q` has 8 bits and `x` 24), and added in order, from the block's first number, each sum rounded to a `Float`. That sum is multiplied by the block's scale, rounded, and added to the row's total, the blocks in order from the first. The total is rounded once to `Float32`. No multiply is fused with an add (decision 0111). So the result has the same bits on every machine and in both engines.
- **How close.** Before its rounding to `Float32`, the total is within about `(k + 2) × 2^-53` times the sum of the products' sizes, `Σ |d × q × x|`, of the exact product of `q.dequantize()` and `x`. That is far closer than `q.dequantize() @ x`, which adds in `Float32`; the two agree within `Float32`'s rounding: `tensor.assert_close(q @ x, q.dequantize() @ x)` holds (14.7).
- It is written in Kavach, in `std.tensor`, as one loop over the bytes. Built with `kavach build`, it takes about half a nanosecond for each weight on one core, for `Q8` and `Q4` alike (2026-12-08, Windows): about 8 ms for a 4096 × 4096 matrix.

## Open questions

- **Chosen (a maintainer, 2026-12-07):** the names `Quant`, `Quantized`, `quantize` and `dequantize`; the record made from its bytes, rather than a function such as `tensor.from_q8_bytes`; the scale rounded up, unlike llama.cpp's nearest; `Q4` rounding a half up, as llama.cpp does, where `Q8` rounds it away from zero, as `math.round` and llama.cpp's `Q8_0` do; the product in `Float`s in one order, rather than llama.cpp's way below.
- **llama.cpp's product.** llama.cpp quantizes `x` to `Q8` blocks too and adds each block's 32 products of two `Int8`s as an `Int32`, which the processor's integer vector instructions do many at a time. It is faster, and less close, as `x` is rounded. It could be `q.matmul(x, fast: true)`, with its rounding written here, or the same bits kept by an `Int32` sum, exact, in one order.
- **Speed.** The product is Kavach code, one number at a time. A runtime helper using vector instructions, with the same order of sums, may follow if it is too slow for large models.
- **Not yet:** GGUF's K-quants (`Q4_K`, `Q5_K`, `Q6_K`, blocks of 256 with scales of their own), `Q5_0` and `Q4_1`; a product with `x` of two dimensions, `[k, m]`, for many tokens at once; quantized tensors on the GPU (14.33).
