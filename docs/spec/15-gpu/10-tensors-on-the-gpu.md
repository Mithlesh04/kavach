# 15.10 Tensors on the GPU

`std.tensor`'s operations (14.33) run on the GPU when a tensor's numbers are in GPU memory already, with no code changed ([decision 0254](../../decisions/0254-tensors-on-the-gpu.md)). The result stays there too, only there until the CPU reads it ([decision 0255](../../decisions/0255-tensor-results-stay-until-read.md)), so a chain of operations runs there without copying back.

```kavach
use std.tensor

gpu fn wave(i: Int32) -> Float32 {
    Float32(i % 7) * 0.5
}

fn main() {
    const n: Int32 = 1_000_000
    const xs = (0..n).map(i => wave(i))             // made on the GPU, and kept there (15.7)
    const t = tensor.of(xs).reshape([1000, 1000])   // the same numbers: nothing moves
    const y = (t * 2.0 + 1.0) @ t.transpose()       // each step on the GPU
    print(y.max(axis: 1).shape)                     // [1000]
}
```

**What runs there.** On tensors of `Float32`, `Int32` or `UInt32`, and masks (tensors of `Bool`) where the row says so:

| Operation | On the GPU |
|---|---|
| `a + b`, `a - b`, `a * b`, `a / b`, with a tensor or a number on the right, broadcast as on the CPU | Each number by one GPU thread |
| `a % b` of whole numbers, `-a` | The same |
| `a @ b` of tensors of one or two dimensions, and `a.matmul(b, fast:)` | Each number of the result by one thread, adding its products in order, `k` from 0 up |
| `t.transpose()` | The numbers moved there |
| `t.reshape(shape)` | Nothing moves: the result holds the same numbers, wherever they are |
| `t.sum(axis:)` of whole numbers and of `Float32`, `t.min(axis:)`, `t.max(axis:)` | Each lane by one thread, in order |
| `t.argmin(axis:)`, `t.argmax(axis:)` | The same; the result, a `Tensor<Int>`, comes back to the CPU |
| `t.mean(axis:)`, `t.var(axis:, correction:)`, `t.std(axis:, correction:)` of `Float32` | Each lane's exact sum by one thread, the means first for `var`; the CPU divides and rounds once, and takes `std`'s roots |
| `a < b`, `a <= b`, `a > b`, `a >= b`, with a tensor or a number on the right; `a.eq(b)`, `a.ne(b)` of masks too | Each `Bool` of the mask by one thread |
| `m & n`, `m \| n`, `~m` of masks and of whole numbers | The same |
| `tensor.where(mask, a, b)`, the three broadcast | The same |
| `t.clamp(lo, hi)` | The same |
| `Tensor<U>(t)` among `Float32`, `Int32` and `UInt32` | The same |

- **When.** Where the numbers are decides it, not how many there are. An operation runs on the GPU when the numbers of one of its tensors are in GPU memory already: `tensor.of(xs)` of a list that a GPU `map` made (15.7), or the result of another operation that ran there. With every tensor on the CPU it runs on the CPU, as a list's `sum` does (15.2): copying the numbers over costs more than one operation saves. In the example above, `t * 2.0` runs on the GPU because `xs` was made there; with `xs = [1.0, 2.0]` written in the program, it would run on the CPU.
- **`KAVACH_GPU`** (15.2): `on` sends every operation above there, whatever its size; `check` runs it on both and panics at the first number that differs, floats compared with `near`; `off` keeps tensors on the CPU. A `Float` tensor, or one of another whole-number type, stays on the CPU in every case: a GPU holds only the four types (15.1).
- **Only in a program that uses the GPU.** A program that runs nothing else on the GPU (no `gpu fn` it calls, nothing of `std.gpu`) keeps its tensors on the CPU, with `on` and `check` too, and its executable carries no GPU code: its tensors can't be in GPU memory, and such a program's size stays as it was.
- **The result, only there until read.** A result stays in GPU memory for the next operation, and comes back to the CPU only when the CPU reads its numbers: `t.items`, `t[i, j]`, a slice, `print(t)`, `t == u`, an operation the CPU does. So a chain of operations copies back once, at the end. `reshape` and the length read nothing. The first read waits for the GPU; a loop that reads a tensor it doesn't change brings it back once, before the loop. Setting a number (`t[i] = x`) sends it there, as for a list kept there (15.7). A `Float32` sum, mean or variance along an axis, and an `argmin` or `argmax`, are worked out on the CPU from what the GPU gives, so they stay there.
- **The CPU's results.** Whole numbers are exact: an overflow or a division by zero stops the GPU's work, and the CPU does the operation again, so it panics with its own message and line. Floats are as a `gpu fn` gives them (15.2): `+`, `-` and `*` give the CPU's bits, and `-a` too; `/` may differ in the last bits; each number of `@` adds its products in the CPU's order, but the GPU may fuse a multiply with its add. A `Float32` sum along an axis is exact and rounded once, as on the CPU (14.33), and so are a mean and a variance: the exact sum divided by the count, rounded once, the variance from the mean rounded to `Float32`, each `(x - m) * (x - m)` as the CPU works it out. `min` and `max` give the CPU's own number of each lane, `NaN` last; `argmin` and `argmax` the CPU's place (14.33). A comparison reads a `Float32`'s bits, so `NaN` compares false, `!=` true, and `-0.0` equals `0.0`, as on the CPU (1.8). `where` and `clamp` give one of their numbers, bit for bit. A conversion to `Float32` gives the nearest one, ties to even; to a whole number it cuts off the fraction, and a number the type can't hold (or `NaN`) stops the GPU's work, so the CPU panics with its message.
- `KAVACH_PAR_LOG=1` notes each operation that ran on the GPU: ``kavach: a tensor's `+` ran on the GPU``.

*Not built yet:*

- `map` and `t[mask]`; `%` and `**` of `Float32`.
- `prod` along an axis; reductions of every number.
- `@` of batches (three dimensions or more), and `matmul(fast: true)` through the GPU's own fast products.
- Slices of a tensor in GPU memory (15.4).
- Choosing the GPU by size for a tensor on the CPU, as a `map` does (15.2).
- A tensor in a value of an interface type (2.15) that the runtime prints or compares: its numbers may be only in GPU memory.
