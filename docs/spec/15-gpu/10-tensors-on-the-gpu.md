# 15.10 Tensors on the GPU

`std.tensor`'s operations (14.33) run on the GPU when a tensor's numbers are in GPU memory already, with no code changed ([decision 0254](../../decisions/0254-tensors-on-the-gpu.md)). The result stays there too, so the next operation starts there.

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

**What runs there.** On tensors of `Float32`, `Int32` or `UInt32`:

| Operation | On the GPU |
|---|---|
| `a + b`, `a - b`, `a * b`, `a / b`, with a tensor or a number on the right, broadcast as on the CPU | Each number by one GPU thread |
| `a % b` of whole numbers, `-a` | The same |
| `a @ b` of tensors of one or two dimensions, and `a.matmul(b, fast:)` | Each number of the result by one thread, adding its products in order, `k` from 0 up |
| `t.transpose()` | The numbers moved there |
| `t.reshape(shape)` | Nothing moves: the result holds the same numbers, wherever they are |
| `t.sum(axis:)` of whole numbers and of `Float32`, `t.min(axis:)`, `t.max(axis:)` | Each lane by one thread, in order |

- **When.** An operation runs on the GPU when the numbers of one of its tensors are in GPU memory: a list a GPU call left there (15.7), or a result of an operation here. A tensor whose numbers are only on the CPU stays there, as a list's `sum` does (15.2): copying them over costs more than one operation saves.
- **`KAVACH_GPU`** (15.2): `on` sends every operation above there, whatever its size; `check` runs it on both and panics at the first number that differs, floats compared with `near`; `off` keeps tensors on the CPU. A `Float` tensor, or one of another whole-number type, stays on the CPU in every case: a GPU holds only the four types (15.1).
- **The result, here too.** A result stays in GPU memory for the next operation, and its numbers come back to the CPU at once, so reading them (`t.items`, `t[i, j]`, `print(t)`) waits for nothing. A `Float32` sum along an axis is worked out from each lane's exact parts on the CPU, so it stays there.
- **The CPU's results.** Whole numbers are exact: an overflow or a division by zero stops the GPU's work, and the CPU does the operation again, so it panics with its own message and line. Floats are as a `gpu fn` gives them (15.2): `+`, `-` and `*` give the CPU's bits, and `-a` too; `/` may differ in the last bits; each number of `@` adds its products in the CPU's order, but the GPU may fuse a multiply with its add. A `Float32` sum along an axis is exact and rounded once, as on the CPU (14.33). `min` and `max` give the CPU's own number of each lane, `NaN` last (14.33).
- `KAVACH_PAR_LOG=1` notes each operation that ran on the GPU: ``kavach: a tensor's `+` ran on the GPU``.

*Not built yet:*

- A result only in GPU memory until the CPU reads it, as a `map`'s (15.2): needs a fetch at each read of a tensor's numbers, in the runtime's equality and printing too.
- Comparisons and masks (tensors of `Bool`), `where`, `clamp`, `map` and conversions; `%` and `**` of `Float32`.
- `mean`, `var`, `std`, `prod`, `argmin` and `argmax` along an axis; reductions of every number.
- `@` of batches (three dimensions or more), and `matmul(fast: true)` through the GPU's own fast products.
- Slices of a tensor in GPU memory (15.4).
- Choosing the GPU by size for a tensor on the CPU, as a `map` does (15.2).
