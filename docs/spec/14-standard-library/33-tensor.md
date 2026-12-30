# 14.33 std.tensor

A `Tensor<T>` holds numbers in any number of dimensions. It is Kavach's one array type, as NumPy's `ndarray` is Python's: a vector is a tensor of one dimension, a matrix one of two ([decision 0136](../../decisions/0136-tensor-the-one-array-type.md)). It serves science, data work and machine learning ([decision 0125](../../decisions/0125-kavach-for-ai-work.md)).

Every operation checks its shapes. A tensor always holds as many numbers as its shape counts: that is its invariant (7.3), so `Tensor(shape: [2], items: [1.0])` is a panic where it is made. What a method needs of its own tensor and its other arguments, as an axis it has or a square matrix, is its `require` (7.1), so breaking it is a contract failure naming the condition, and generated tests (11.2) try only what meets it. Two tensors whose shapes don't fit each other are a panic naming both shapes. Every result has the same bits on every machine and at every thread count (2.1), and on the GPU too, but for the float operations 15.10 names.

```kavach
use std.tensor

fn main() {
    const x = tensor.of_rows([[1.0, 2.0], [3.0, 4.0]])   // shape [2, 2]
    const w = tensor.ones<Float>([2, 3])
    const y = x @ w
    print(y.shape)                 // [2, 3]
    print(y.items)                 // [3.0, 3.0, 3.0, 7.0, 7.0, 7.0]
    print((x + 1.0).sum())         // 14.0
    print(x.sum(axis: 0).items)    // [4.0, 6.0]: the sum of each column
    print(x.mean())                // 2.5
    print(x[1, #1])                // 4.0
}
```

- `T` is a number type (`Float`, `Float32`, a whole-number type or `Decimal`, 2.1) or `Bool`. A tensor of `Bool` is a **mask** (below). A tensor of any other type is a compile error.
- Arithmetic needs `T: Number`; `mean`, `std`, `var`, `percentile`, linear algebra and the FFT need `T: Floating` (2.9). A method used on another `T` is a compile error that names the bound.
- A tensor is a value, as a list is (6.1): a copy shares its numbers until one of them changes.
- The numbers are kept in one flat list, `t.items`, the last dimension's next to each other (row by row for a matrix).

## Making tensors

| Call | Gives |
|---|---|
| `tensor.of(items: [T]) -> Tensor<T, dims: 1>` | A tensor of one dimension |
| `tensor.of_rows(rows: [[T]]) -> Tensor<T, dims: 2>` | A matrix from its rows; it requires rows of one length |
| `tensor.full(shape: [Int], value: T) -> Tensor<T> ! MemoryError` | Every number `value` |
| `tensor.zeros<T>(shape: [Int])`, `tensor.ones<T>(shape: [Int])` | Every number 0, or 1 |
| `tensor.eye<T: Number>(n: Int) -> Tensor<T, dims: 2> ! MemoryError` | `n` × `n`, 1 on the diagonal and 0 elsewhere |
| `tensor.arange<T: Number>(start: T, end: T, step: T = T(1)) -> Tensor<T, dims: 1> ! MemoryError` | `start + i * step` for `i` from 0 up, while below `end` (above it for a negative `step`), as `start..end` counts |
| `tensor.linspace<T: Floating>(start: T, end: T, count: Int) -> Tensor<T, dims: 1> ! MemoryError` | `count` numbers from `start` to `end`, both included, evenly spaced |
| `tensor.random<T: Floating>(shape: [Int]) -> Tensor<T> ! MemoryError uses Random` | Each number from 0 up to, not including, 1, as `random.float()` (14.15) |
| `tensor.normal<T: Floating>(shape: [Int], mean: T = 0.0, std: T = 1.0) -> Tensor<T> ! MemoryError uses Random` | Numbers from the normal distribution with this mean and standard deviation |
| `tensor.random_int(shape: [Int], from: Int, until: Int) -> Tensor<Int> uses Random` | Each a whole number from `from` up to, not including, `until`, drawn as `random.int` draws it, so a seed gives the same numbers either way (14.15); at most 16,777,216 (2^24) numbers at a time (a `require`) |
| `tensor.random_from<T: Floating>(key: random.Key, shape: [Int]) -> Tensor<T> ! MemoryError` | Each number as `key.uniform<T>()` gives it (14.15), with no `uses Random`; at most 2^30 numbers (a `require`) |
| `tensor.normal_from<T: Floating>(key: random.Key, shape: [Int], mean: T = 0.0, std: T = 1.0) -> Tensor<T> ! MemoryError` | Each number `mean + std * z`, `z` as `key.normal<T>()` gives it (14.15), with no `uses Random`; at most 2^30 numbers (a `require`) |
| `tensor.from_bytes<T: Number>(b: Bytes, shape: [Int]) -> Tensor<T>` | The numbers in `b`, little-endian, read as `b.as_list<T>()` reads them (2.13) and copied once (below) |
| `tensor.view_bytes<T: Number>(b: Bytes, shape: [Int]) -> Tensor<T>` | The same numbers, read in place from a file mapped with `fs.map`, with no copy (below) |

What the shape given puts in the result's type is in [dimensions and shapes in the type](#dimensions-and-shapes-in-the-type), below.

```kavach
print(tensor.arange(0, 10, 3).items)          // [0, 3, 6, 9]
print(tensor.arange(1.0, 0.0, -0.25).items)   // [1.0, 0.75, 0.5, 0.25]
print(tensor.linspace(0.0, 1.0, 5).items)     // [0.0, 0.25, 0.5, 0.75, 1.0]

random.seeded(7) {
    const noise = tensor.normal<Float32>([2, 3])   // the same six numbers on every machine
}
```

- A shape's sizes are 0 or more, and their product fits an `Int`: what `full`, `zeros`, `ones`, `eye`, `random` and `normal` require. `tensor.full([], 2.5)` has shape `[]`: one number and no dimensions.
- **Running out of memory.** `full`, `zeros`, `ones`, `eye`, `arange`, `linspace`, `random`, `normal`, `random_from` and `normal_from` ask for the memory of all their numbers at once, before making any; `arange` first works out how many it makes, from `(end - start) / step`. When their numbers would take more than the machine's physical memory (`system.memory().total`, 14.25; 1 GB under `kavach test`, 11.9), each counted at its own size (8 bytes for a `Float`, 4 for a `Float32`), or the system won't give it, they fail with a `MemoryError` before making any (where the system doesn't say how much memory it has, only its refusal counts), so a trainer can try a smaller batch: `tensor.zeros<Float32>([rows, 4096]) catch _ => …`. Not handled, it is a panic, as before (5.10). `zeros` and `ones` are written `-> Tensor<T> ! MemoryError` too.
- `arange` requires a `step` other than 0. Each number is worked out as `start + i * step`, not by adding `step` again and again, so no rounding builds up.
- `linspace`'s number `i` is `start + T(i) * ((end - start) / T(count - 1))`, and the last is exactly `end`. A `count` of 1 gives `[start]`, of 0 an empty tensor; it requires one of 0 or more.
- Random tensors draw their numbers in order, through `std.random` (14.15). So `random.seeded(s) { … }` gives the same tensor on every machine and device, and under `kavach test` the `Random` fake gives repeatable ones (11.5). A `Float32` from `random` is never 1.0: a number that rounds up to 1.0 is drawn again. `normal` uses the Box–Muller method, with `std.math`'s functions, which give the same bits everywhere (decision 0122). It draws two numbers for each two it gives: `u = 1.0 - random.float()` and `v = random.float()` give `sqrt(-2 ln u) cos(2πv)`, then `sqrt(-2 ln u) sin(2πv)`, worked out as `Float`s; each `z` becomes `mean + std * T(z)`. For an odd count the last sine is not used.
- `random_from` and `normal_from` ([decision 0181](../../decisions/0181-keyed-random-numbers.md)) take number `i`, in `items` order, from word `i` of the key's numbers: two words for each `Float` from `random_from`, four for each `Float` from `normal_from`. So number `i` depends only on the key and `i`, and the tensor is the same on any number of cores and on the GPU. `key.uniform<T>()` is number 0 of `tensor.random_from<T>(key, [1])`. `mean + std * z` is a multiply, then an add, each rounded. They count the key's words in `UInt32`s, as the GPU does, so a tensor holds at most 2^30 numbers, four words each at most.

  ```kavach
  const w = try tensor.normal_from<Float32>(random.key(0).fold(3), [256, 256], std: 0.02)   // layer 3's weights
  ```

**From bytes.** `tensor.from_bytes<T>(b, shape)` makes a tensor from numbers stored in a file, such as a model's weights: a block read with `fs.map(path, at:, len:)` or `f.read_at` (14.3) becomes a tensor in one call.

```kavach
const b = Bytes.of_list<Float32>([1.0, 2.0, 3.0, 4.0, 5.0, 6.0])
const t = tensor.from_bytes<Float32>(b, [2, 3])
print(t[1, 0])                                      // 4.0
const bias = tensor.from_bytes<Float32>(try fs.map("model.safetensors", at: start, len: 768 * 4), [768])
```

- `T` is written, and is a number of fixed size, as for `as_list` (2.13): `Int8`, `Int16`, `Int32`, `Int`, `UInt8`, `UInt16`, `UInt32`, `UInt64`, `Float32` or `Float`. Another type, a type parameter, or no `T` at all is a compile error.
- It requires a shape whose sizes are 0 or more, with a count that fits an `Int`, and `b` holding exactly that many numbers: `b.len()` is the count times the size of one `T`. Bytes left over, or too few, break the contract.
- The bytes are little-endian, so a file reads the same on every machine. They need no alignment: the numbers are copied once, into the tensor's `items`. `view_bytes` reads them without a copy (next).
- Weights kept in blocks of 8 or 4 bits with a scale each, as GGUF's `Q8_0` and `Q4_0`, are a `Quantized` tensor, used with no copy ([14.35](35-quantized.md)).

**From a mapped file, with no copy.** `tensor.view_bytes<T>(b, shape)` gives the tensor `from_bytes` gives, but when `b` came from `fs.map` (14.3) it reads the numbers where the file is ([decision 0184](../../decisions/0184-copy-free-views-of-mapped-bytes.md)). A model too big to copy becomes a tensor at once, only the pages used are read, and programs that map one file share them.

```kavach
const b = try fs.map("model.bin", at: 4096, len: 50_000 * 768 * 4)
const e = tensor.view_bytes<Float32>(b, [50_000, 768])   // no copy: read where the file is
print(e[0, 0])                // reads one page of the file
let tuned = e
tuned[0, 0] = 0.5             // `tuned` gets its own copy; `e` still reads the file
```

- It takes the same `T` and has the same `require`s as `from_bytes`.
- **The one exception to values (6.1).** Such a tensor follows the three rules of a mapped `Bytes` (14.3): another program's writes to the file can show in it, even between two reads of one number; a file made shorter ends the program at the next read past its end on Linux and macOS; replacing the file is safe. Inside the program it is a value, as nothing in the program writes the file. `t.items` gives the same list, so the exception goes where the list goes, also to a task on another core, which reads the same pages.
- **Copied on the first change.** The first change to the tensor, or to a list taken from its `items`, copies all its numbers into the program's memory, as any shared list is copied (6.1); from then on it is a plain value. A program that changes its weights, as fine-tuning does, should use `from_bytes`.
- **Aligned numbers only.** The numbers are read in place when they start at a byte of the file that is a multiple of 8 and fill whole 8-byte words: `at % 8 == 0` and `len % 8 == 0`, whatever `T` is, so an odd count of `Float32`s is copied (a maintainer's choice, 2026-12-10, [decision 0184](../../decisions/0184-copy-free-views-of-mapped-bytes.md): native code reads a list's numbers as 8-byte words). Otherwise they are copied once, as `from_bytes` copies them, which is not an error. GGUF aligns each tensor's data to 32 bytes, and safetensors pads its header to 8.
- **Where it copies.** `Bytes` that isn't mapped is a value, so a copy changes nothing a program can see; the bytes of an embedded file (10.16) are read in place too. The interpreter, the fake file system of `kavach test` (11.5) and a big-endian processor copy. The GPU reads such a tensor straight from the mapped pages (15.7).

## Shape, items and indexing

| Written | Gives |
|---|---|
| `t.shape -> [Int]`, `t.items -> [T]` | Its sizes, and its numbers, the last dimension's next to each other |
| `t.len() -> Int`, `t.dims() -> Int` | How many numbers it holds, and how many dimensions: `t.shape.len()` |
| `t.item() -> T` | The one number of a tensor that holds exactly one, of any shape; it requires one |
| `t[i, j, …] -> T` | The number at one index per dimension, each counted from 0; `#k` counts from the end (2.19). It requires each index in range, and one number for each dimension: for a row of a matrix write `t[1, :]`, not `t[1]` |
| `t[0:2, :, #1]` | A slice, as a new tensor: a slice keeps its dimension, a number drops it, as in NumPy. Fewer parts than dimensions take the rest whole; it requires no more |
| `t[i, j] = v` | Changes that number; `t` must be a `let` (2.19) |
| `t[0:2, :] = u` | Changes the numbers of the slice to `u`'s, broadcast to the slice's shape (below); a number `x` for `u` sets each of them to `x` |
| `t.get(at: [Int]) -> T?` | The number at `at`, or `none` when an index is out of range, as a list's `get` |
| `t.reshape(shape: [Int]) -> Tensor<T>` | The same numbers in another shape; it requires one that counts as many |
| `t.transpose() -> Tensor<T>` | The last two dimensions swapped; for a tensor of fewer than two, a compile error when its dimensions are known (below), and otherwise it requires two or more |
| `t.map(f: fn(T) -> U) -> Tensor<U>` | Each number through `f`, the shape kept |
| `t.to_rows() -> [[T]]` | The rows of a matrix; it requires a tensor of two dimensions |
| `Tensor<U>(t)` | Each number converted to `U`, as `U(x)` converts one (2.1): `Tensor<Float>(counts)` |

```kavach
const t = tensor.arange(0, 6, 1).reshape([2, 3])   // [[0, 1, 2], [3, 4, 5]]
print(t[1, #1])               // 5
print(t[:, #1].items)         // [2, 5]: the last column
print(t[0:1, ::2].shape)      // [1, 2]
print(t.transpose().shape)    // [3, 2]

let m = tensor.zeros<Int>([2, 3])
m[0, :] = tensor.of([1, 2, 3])   // one row
m[:, #1] = 9                     // the last column
print(m.to_rows())               // [[1, 2, 9], [0, 0, 9]]
```

- A tensor is indexed with a key of any length, a list of `Part`s (2.16): each place between the commas is a number, `#k` or a slice, and `#k` counts from the end of its own dimension.
- **Setting a slice.** `t[0:2, :] = u` sets the numbers the slice `t[0:2, :]` would give, in its order. `u` is broadcast to the slice's shape (below); a shape that doesn't broadcast to it is a panic naming both: `` can't set a slice of shape [2, 3] from [2] ``. The slice is clamped first, as any slice is (2.19). `u` is read whole before any number changes, so `t[1:, :] = t[:#1, :]` works as NumPy's does.
- A number given as an argument where a `Tensor<T>` is asked for is a tensor of shape `[]` holding it, as NumPy takes a number for an array: `tensor.where(t < 0.0, 0.0, t)`, `t.eq(4.0)`.

## The number of dimensions in the type

*Not built yet.*

The number of dimensions may be written in the type, as numbers in types are written: by name, after the item type (2.9, to-do 29).

```kavach
fn row_sums(m: Tensor<Float, dims: 2>) -> Tensor<Float, dims: 1> {
    m.sum(axis: 1)
}

const m = tensor.of_rows([[1.0, 2.0], [3.0, 4.0]])   // Tensor<Float, dims: 2>
print(row_sums(m).items)                             // [3.0, 7.0]
row_sums(tensor.of([1.0, 2.0]))   // error: `row_sums` takes a `Tensor<Float, dims: 2>`, and this has 1 dimension
```

- `Tensor<Float>` has any number of dimensions; `Tensor<Float, dims: 2>` has exactly two. `t.dims()` gives the number either way.
- A `Tensor<T, dims: n>` may be given wherever a `Tensor<T>` is asked for.
- A `Tensor<T>` becomes one with known dimensions through `try Tensor<T, dims: 2>(t)`, which fails when `t` has another number, as `try Int(text)` fails (5.2).
- **What the compiler checks.** Where every operand's number of dimensions is known, the result's is known too, and a wrong number is a compile error: giving a 2-D tensor where a 1-D one is asked for, `t.inv()` of a 1-D tensor, or `t.sum(axis: 2)` of a 2-D one. The rules for each result are in the table below.
- **What is checked as the program runs.** The sizes along each dimension, and the number of dimensions of a plain `Tensor<T>`. A size that doesn't fit is a panic naming both shapes: `` `@` needs [2, 2]'s last size (2) to match [3, 3]'s next to last (3)… ``.
- A shape written as a list literal has a known length, so `tensor.zeros<Float>([2, 3])` is a `Tensor<Float, dims: 2>`. A shape held in a variable gives a plain `Tensor<T>`, unless its type is `[Int]<len: n>`.
- With `dims: n` known, `t.shape` is an `[Int]<len: n>`.

| Operation | Dimensions of the result |
|---|---|
| `tensor.of`, `arange`, `linspace`, `t[mask]`, `t.unique()` | 1 |
| `tensor.of_rows`, `eye` | 2 |
| `full`, `zeros`, `ones`, `random`, `normal`, `random_int`, `random_from`, `normal_from`, `reshape` | The length of the shape |
| `a + b` and the other item-by-item operators, comparisons, `tensor.where` | The most of the operands' (a number counts as 0) |
| `a @ b` | 2 and 2 give 2; 1 and 2, or 2 and 1, give 1; 1 and 1 give 0; more give the most of the two |
| A reduction with `axis:` (`sum`, `mean`, `argmax`, `norm`, `percentile`, `logsumexp` …) | One fewer; without `axis:` it gives a number, not a tensor |
| `transpose`, `map`, `clamp`, `cumsum`, `softmax`, `log_softmax`, `sort`, `argsort`, `concatenate`, `split`, `inv`, `fft` | The same |
| `tensor.stack` | One more than each part |
| `t[…]` | One fewer for each part that is a number |

## Item by item, and broadcasting

| Written | Gives |
|---|---|
| `a + b`, `a - b`, `a * b`, `a / b`, `a % b`, `a ** b` | Item by item, after broadcasting `a` and `b` to one shape |
| `-a` | Each number negated |
| `t + x`, `t * x`, … with a number `x: T` | The number used for every item, as a tensor of shape `[]` |
| `t.clip(lo, hi)` | A compile error that names `clamp` |
| `t.clamp(lo: T, hi: T) -> Tensor<T>` | Each number limited to `lo..=hi`, as a number's `clamp` (14.2); it requires `lo` at most `hi` |

**Broadcasting** lets two tensors of different shapes work item by item, as in NumPy:

1. Line the two shapes up from the right.
2. The one with fewer dimensions gets sizes of 1 on its left.
3. Two sizes fit when they are equal, or when one of them is 1. The result takes the larger.
4. A size of 1 is used again for every place of the other size. Nothing is copied to do so.

Shapes that don't fit are a panic naming both: `` `+` can't broadcast [2, 3] with [2]: sizes 3 and 2 don't fit, and neither is 1 ``.

```kavach
const m = tensor.of_rows([[1.0, 2.0, 3.0], [4.0, 5.0, 6.0]])   // [2, 3]
print((m + tensor.of([10.0, 20.0, 30.0])).to_rows())           // [[11.0, 22.0, 33.0], [14.0, 25.0, 36.0]]
const col = tensor.of([1.0, 2.0]).reshape([2, 1])              // [2, 1]
print((m * col).to_rows())                                     // [[1.0, 2.0, 3.0], [8.0, 10.0, 12.0]]
print((m / 2.0).items)                                         // [0.5, 1.0, 1.5, 2.0, 2.5, 3.0]
print((m ** 2.0).sum())                                        // 91.0
```

- An item type has no range: `Tensor<Int<range: 1..=5>>` is a compile error (`type-mismatch`, 13.6), as arithmetic on items would leave the range. *Not built yet:* items of fixed places, `Tensor<Decimal<digits: 10, places: 2>>` (2.1), a compile error too, as they would not be rounded: use `Tensor<Decimal>`.
- Both operands have one item type: a `Tensor<Int>` and a `Tensor<Float>` don't mix, as `Int` and `Float` don't (1.8). Convert one first: `Tensor<Float>(counts) / total`.
- `Tensor<T>` implements each operator twice (2.16): once for a tensor on the right (`Add<Tensor<T>>`) and once for a number (`Add<T>`). So `m + u` and `m + 1.0` are both `+`.
- The number goes on the right, as for any operator of a program's own type (2.16): `m * 2.0`. `2.0 * m` is a compile error that says to write `m * 2.0`.
- Each item works as its numbers would alone (1.8, 5.6). For whole numbers, `/` cuts off the fraction; division by zero, a negative power and overflow panic.
- *Not built yet:* That panic names the item's place: `overflow in \`*\` at [1, 2]`.
- `t += x` and the other `op=` forms are `t = t op x`, so `t` must be a `let`.

## Comparisons, masks and `where`

A comparison item by item gives a mask, a `Tensor<Bool>` of the broadcast shape. A mask picks numbers out, or chooses between two tensors. `< <= > >=` come through the `Compare` interface (2.16), for a tensor or a number on the right.

| Written | Gives |
|---|---|
| `a < b`, `a <= b`, `a > b`, `a >= b` | A mask: the comparison item by item; `b` is a tensor or a number (`t > 0.5`) |
| `a.eq(b)`, `a.ne(b)` | A mask: equal, or not equal, item by item |
| `m & n`, `m \| n`, `~m` | Masks combined item by item, after broadcasting: both, either, not. Through `BitAnd`, `BitOr` and `BitNot` (2.16); on whole-number tensors they work on the bits, as on numbers (1.8) |
| `t[mask] -> Tensor<T, dims: 1>` | The numbers where `mask` is `true`, in order; `mask` has `t`'s shape |
| `t[mask] = x` | Sets those numbers to `x`; `t` must be a `let` |
| `t[mask] = u` | Sets those numbers to `u`'s, in order; `u` is broadcast to one dimension of as many numbers as `mask` has `true`s |
| `tensor.where(mask, a, b) -> Tensor<T>` | `a`'s number where `mask` is `true`, else `b`'s; all three broadcast to one shape; `a` and `b` are tensors or numbers |
| `t.any(test)`, `t.all(test)`, `t.count(test)` | As for a list (14.2): whether any or every number passes `test`, or how many do |
| `tensor.assert_close(a, b, rel:, abs:, ulps:) ! NotClose` | For `T: Floating`: fails unless `a` and `b` have one shape and each number of `a` is close to `b`'s in the same place, by the one rule of close floats (14.7). Its `NotClose` names the shapes, or how many numbers aren't close and the first by its place: `at [1, 2], 2.0 and 2.1 are not close: …` |

```kavach
const t = tensor.of([3.0, -1.0, 4.0, -1.5])
print(t[t > 0.0].items)                           // [3.0, 4.0]
print(tensor.where(t < 0.0, 0.0, t).items)        // [3.0, 0.0, 4.0, 0.0]
print(t.eq(4.0).items)                            // [false, false, true, false]
print(t.count(x => x < 0.0))                      // 2
print(((t > 0.0) & (t < 3.5)).items)              // [true, false, false, false]
print((~t.eq(-1.0)).items)                        // [true, false, true, true]
let u = t
u[u < 0.0] = 0.0                                  // u is [3.0, 0.0, 4.0, 0.0]
```

- `&` and `|` bind tighter than the comparisons (1.8), so each comparison they join is written in parentheses, as in NumPy: `(t > 0.0) & (t < 3.5)`.
- `a == b` and `a != b` compare whole tensors, as for every type (1.8): the same shape and the same numbers, giving one `Bool`. Equality item by item is the method `eq` (and `ne`), so the two never mix.
- `Tensor<T>` has no order of its own (`Comparable`), so a list of tensors can't be sorted with `sort()`.
- A `NaN` is equal to nothing and neither below nor above any number, as IEEE 754 says: `t.eq(t)` is `false` where `t` is `NaN`.
- To compare computed tensors in a test, write `try tensor.assert_close(got, want)`, not `got == want`: rounding makes most computed numbers differ in their last bits (1.8).

## Reductions by axis

A reduction works on every number, or along one dimension, its **axis**, counted from 0. With `axis:`, the result has that dimension taken out: the sum of each column of a matrix is `m.sum(axis: 0)`, and of each row `m.sum(axis: 1)`.

| Written | Gives |
|---|---|
| `t.sum()`, `t.prod()` | The sum or the product of every number, in order: `T` |
| `t.min()`, `t.max()` | The smallest or largest number, or `none` for no numbers: `T?` |
| `t.argmin()`, `t.argmax()` | The place of the first smallest or largest in `t.items`, or `none` for no numbers: `Int?` |
| `t.mean()`, `t.var(correction: Int = 1)`, `t.std(correction: Int = 1)` | The mean, variance and standard deviation: `T?`, `none` when there are no numbers, or no more than `correction`. The variance divides by `len - correction`: by the count minus 1, as for lists; `correction: 0` is NumPy's form. A negative `correction` is allowed, as NumPy's `ddof` is; `var` and `std` require `len - correction` below 2^31 |
| `t.sum(axis: Int)`, and `prod`, `min`, `max`, `mean`, `var`, `std` | The same along one axis, as a tensor with that dimension taken out |
| `t.argmin(axis: Int)`, `t.argmax(axis: Int)` | The index along the axis of the first smallest or largest: a `Tensor<Int>` |
| `t.cumsum(axis: Int? = none)` | The running sums along the axis, the last one for `none`: the shape kept |

```kavach
const m = tensor.of_rows([[1.0, 5.0, 2.0], [4.0, 3.0, 6.0]])
print(m.sum(axis: 0).items)       // [5.0, 8.0, 8.0]: each column
print(m.max(axis: 1).items)       // [5.0, 6.0]: each row
print(m.argmax(axis: 1).items)    // [1, 2]
print(m.mean(axis: 0).items)      // [2.5, 4.0, 4.0]
print(m.cumsum().to_rows())       // [[1.0, 6.0, 8.0], [4.0, 7.0, 13.0]]
print(m.std() ?? 0.0)             // 1.8708286933869707
```

- **A float sum is exact, rounded once.** `sum` gives the true sum of its numbers, rounded once to `T`, as lists' sums do (to-do 27). No order changes it, so it has the same bits on every machine, core count and device. `mean` is that exact sum divided by the count, rounded once. `var` sums the squared distances from the mean the same way, then divides once. Each running sum of `cumsum` is exact, rounded once. A `NaN`, or `inf` with `-inf`, gives `NaN`; a result too large for `T` is `inf`, as IEEE 754 says.
- `prod` multiplies in order, from index 0 up.
- `min`, `max`, `argmin`, `argmax` and `mean` along an axis require it of size 1 or more, and `var` and `std` one longer than `correction`; `sum` gives 0 and `prod` 1 along an axis of size 0.
- `NaN` comes after every number, as in a list's `min`, `max` and `sort` (14.2): `max` and `argmax` find a `NaN` if there is one; `min` and `argmin` find one only when every number is `NaN`.
- Whole numbers overflow as anywhere (5.6): `sum` and `prod` panic on a result that doesn't fit.
- *Not built yet:* That panic names the axis.
- An axis is from 0 up to `t.dims()`, not including it: what each method that takes one requires. A written negative axis is a compile error, as `xs[-1]` is (2.19).
- *Not built yet:* An axis out of range is a compile error when the number of dimensions is known.
- `t.sum()` gives a `T` and `t.sum(axis: 0)` a tensor: `std.tensor` writes each reduction twice, once with `axis:`, and the call chooses by whether `axis:` is given. Only the standard library writes a method twice this way (2.16).

## Sorting, joining and splitting

| Written | Gives |
|---|---|
| `t.sort(axis: Int? = none)` | The numbers sorted along the axis, the last one for `none`, smallest first; `NaN` last (14.2) |
| `t.argsort(axis: Int? = none) -> Tensor<Int>` | The indexes that would sort it; equal numbers keep their order |
| `t.unique() -> Tensor<T, dims: 1>` | Every number once, sorted; all `NaN`s count as one, last |
| `t.percentile(q: Float)`, `t.percentile(q: Float, axis: Int)` | The `q`th percentile, `q` from 0 to 100, by linear interpolation between the two nearest numbers, as NumPy's default: `T?`, or a tensor along an axis |
| `tensor.concatenate(parts: [Tensor<T>], axis: Int = 0)` | The parts one after another along the axis; their other sizes must match |
| `tensor.stack(parts: [Tensor<T>], axis: Int = 0)` | The parts, all of one shape, along a new axis |
| `t.split(count: Int, axis: Int = 0) -> [Tensor<T>]` | `count` equal parts along the axis; it requires a `count` that divides its size |
| `t.split_at(points: [Int], axis: Int = 0) -> [Tensor<T>]` | Parts cut before each of `points`; it requires points that go up, from 0 to the axis's size |

```kavach
const t = tensor.of([3.0, 1.0, 2.0, 1.0])
print(t.sort().items)                 // [1.0, 1.0, 2.0, 3.0]
print(t.argsort().items)              // [1, 3, 2, 0]
print(t.unique().items)               // [1.0, 2.0, 3.0]
print(t.percentile(50.0))             // 1.5
const a = tensor.of([1, 2])
print(tensor.stack([a, a]).shape)               // [2, 2]
print(tensor.concatenate([a, a]).items)         // [1, 2, 1, 2]
print(tensor.arange(0, 6, 1).split(3)[1].items) // [2, 3]
```

- The sort is stable, so `argsort` gives the same indexes everywhere.
- `percentile` of no numbers is `none`; along an axis, it requires one of size 1 or more. It requires a `q` from 0 to 100.
- `concatenate` and `stack` of an empty list are a panic: there is no shape to give.

## Linear algebra

The products and solvers of linear algebra take matrices: tensors of two dimensions, `Tensor<T, dims: 2>`, of `T: Floating` (`@` also takes others, below).

| Written | Gives |
|---|---|
| `a @ b` | The matrix product (2.16 `MatMul`), as NumPy's `matmul`: below |
| `a.matmul(b, fast: true)` | The same product, as fast as the machine allows (below) |
| `a.inv() -> Tensor<T, dims: 2> ! Singular` | The inverse of a square matrix, its zeros signed as IEEE 754's arithmetic gives them (`0.0` and `-0.0` are equal, 1.8); fails with `tensor.Singular` when it has none |
| `a.solve(b) -> Tensor<T> ! Singular` | The `x` with `a @ x == b`, for a square `a` and a `b` of 1 or 2 dimensions, without working out the inverse; `x` has `b`'s shape |
| `a.det() -> T` | The determinant of a square matrix |
| `t.norm()`, `t.norm(axis: Int)` | The square root of the sum of the squares (the Euclidean norm), of every number or along an axis |
| `a.eig() -> Eig<T>` | For a symmetric matrix: `values`, smallest first, and `vectors`, one column for each value |
| `a.svd() -> Svd<T>` | The singular value decomposition, `a == u @ diag(s) @ vt` up to rounding: `u`, `s` (largest first) and `vt` |

```kavach
const a = tensor.of_rows([[2.0, 1.0], [1.0, 3.0]])
const x = a.solve(tensor.of([3.0, 5.0])) catch tensor.zeros<Float>([2])
print(x.items)                    // [0.8, 1.4]
print(a.det())                    // 5.0
print(a.eig().values.shape)       // [2]: about 1.382 and 3.618, (5 ∓ √5) / 2
print(tensor.of([3.0, 4.0]).norm())   // 5.0
```

**`a @ b`** follows NumPy's `matmul`:

- Two matrices, `[n, k]` and `[k, m]`, give `[n, m]`. The inner sizes must match.
- A 1-D `a` is a row and a 1-D `b` a column; that dimension is taken out of the result. So a vector and a matrix give a vector, and two vectors of one length give their dot product, a tensor of shape `[]` (`(u @ v).item()`).
- With more than two dimensions, the last two are the matrices, and the others are a batch: `[3, 2, 2] @ [3, 2, 2]` is `[3, 2, 2]`, one product for each of the 3. Batches of different shapes are broadcast as above: `[8, 2, 3] @ [3, 4]` is `[8, 2, 4]`.
- `@=` is `a = a @ b`.

`Decimal`, `BigInt` and whole numbers wider than 64 bits (2.1) are multiplied exactly, one after the other. A sum too large for a wide type panics, as its `+` does.

**The same bits, or `fast`.** By default each number of `a @ b` adds its products in one order, `k` from 0 up, a multiply then an add, never fused (decision 0111). The work is still spread over the cores and the vector units, and a 2-D block of `Float` or `Float32` runs the exact kernel of `runtime/matrix`. `a.matmul(b, fast: true)` may add in another order and fuse multiplies with adds, through `gemm`, for the full speed of the machine; a float result may then differ in its last bits between machines. For whole numbers both give the same result, and overflow panics. `Decimal`s are exact, so both give the same result there too.

- `a @ b` needs `T: Number`; the other calls here need `T: Floating`.
- `Eig<T>` and `Svd<T>` are records of `std.tensor`, with the fields named above; `Singular` is its error type (5.1).
- `inv`, `solve` and `det` use LU decomposition with partial pivoting. `eig` uses the Jacobi method, `svd` the one-sided Jacobi method. Each is one fixed algorithm, so its result has the same bits everywhere.
- Each eigenvector and singular vector is turned so that its number of largest size (the first, if several) is positive. So the result is the same everywhere, not only up to a sign. For `svd`, each column of `u` is turned so, and the row of `vt` that goes with it is turned with it.
- `svd` gives the reduced form: for an `[m, n]` matrix and `k = min(m, n)`, `u` is `[m, k]`, `s` is `[k]` and `vt` is `[k, n]`.
- `inv`, `det` and `solve` require a square matrix, `svd` a matrix, and `eig` a symmetric one, checked exactly: `a[i, j] == a[j, i]` for every pair.
- `Singular` is reported when a pivot is exactly 0; `det` of such a matrix is 0.0. The pivot of each column is the first number of largest size on or below the diagonal.

## The FFT

| Written | Gives |
|---|---|
| `t.fft(axis: Int? = none) -> Spectrum<T>` | The discrete Fourier transform of a real tensor along the axis, the last one for `none` |
| `s.fft(axis: Int? = none)`, `s.ifft(axis: Int? = none) -> Spectrum<T>` | The transform, or its inverse, of complex numbers |
| `tensor.Spectrum(re: Tensor<T>, im: Tensor<T>)` | Complex numbers as two tensors of one shape: the real parts and the imaginary parts, with `invariant re.shape == im.shape` (7.3) |
| `s.abs() -> Tensor<T>` | Each number's size, `sqrt(re² + im²)` |

```kavach
const t = tensor.of([1.0, 0.0, -1.0, 0.0])
const s = t.fft()
print(s.re.items)                 // [0.0, 2.0, 0.0, 2.0]
print(s.im.items)                 // [0.0, 0.0, 0.0, 0.0]
print(s.ifft().re.items)          // [1.0, 0.0, -1.0, 0.0]
```

- As in NumPy, `fft` doesn't scale and `ifft` divides by the length.
- Any length works. A length that is a power of two uses the radix-2 algorithm; others use Bluestein's, through radix-2 transforms of a power of two at least twice as long. The angles come from `std.math`'s `sin` and `cos`, each from an angle of at most π/4, so quarter turns are exact; the result has the same bits everywhere (decision 0122).
- `ifft` is the transform of the complex conjugates, conjugated and divided by the length.
- **A zero part may be `-0.0`.** A length that is a power of two gives `-0.0` only where the input holds one. Other lengths may also give it where the exact part is 0, from Bluestein's multiplications. `tensor.of([-0.0]).fft().re.items` prints `[-0.0]`. `-0.0 == 0.0` is `true`, so compare parts with `==` or `assert_close`, not by their printed text.
- `T` is `Float` or `Float32`.

## On the GPU

Tensors of `Float32`, `Int32` and `UInt32` run on the GPU as lists do, with no code changed: their operators, comparisons, `where`, `clamp`, conversions, `@`, `transpose` and reductions along an axis, when their numbers are in GPU memory already. What runs there, and how its results match the CPU's, is in 15.10 ([decision 0254](../../decisions/0254-tensors-on-the-gpu.md), [decision 0255](../../decisions/0255-tensor-results-stay-until-read.md)). A tensor of `Float` (64 bits), `Decimal` or another whole-number type stays on the CPU: a `gpu fn` takes only those four types (15.1), and WGSL has no 64-bit floats.

## NumPy's names

Each job has one name (14.2). Where NumPy's name differs, it is a compile error that names Kavach's:

| NumPy | Kavach |
|---|---|
| `t.ndim`, `t.rank()` | `t.dims()` |
| `t.size` | `t.len()` |
| `t.clip(lo, hi)` | `t.clamp(lo, hi)` |
| `t.astype(U)` | `Tensor<U>(t)` |
| `t.T` | `t.transpose()` |
| `a.dot(b)` | `a @ b` |
| `t.tolist()` | `t.items`, or `t.to_rows()` for a matrix |
| `tensor.concat`, `tensor.cat` | `tensor.concatenate` |
| `tensor.identity` | `tensor.eye` |
| `t.scale(k)` | `t * k` |
| `a.product(b, fast: true)` | `a.matmul(b, fast: true)` |

`use std.matrix` and the type `Matrix<T>`, which this module replaces (2.17), are compile errors that name `std.tensor` and `Tensor<T, dims: 2>`.

## Dimensions and shapes in the type

From [decision 0137](../../decisions/0137-numbers-in-types.md) (2.9). `Tensor<Float>` has any number of dimensions; `Tensor<Float, dims: 2>` has exactly two; `Tensor<Float, shape: [3, 4]>` has exactly that shape, so two dimensions as well. What a type says is checked while compiling; what it leaves out is checked when the program runs, as above.

```kavach
const x: Tensor<Float, shape: [2, 2]> = tensor.of_rows([[1.0, 2.0], [3.0, 4.0]])
const w = tensor.ones<Float>([2, 3])     // a Tensor<Float, shape: [2, 3]>
const y = x @ w                          // a Tensor<Float, shape: [2, 3]>
const z = w @ x                          // compile error: `@` needs [2, 3]'s last size (3) to match [2, 2]'s next to last (2)

fn rows_of(m: Tensor<Float, dims: 2>) -> Int { m.shape[0] }
rows_of(tensor.of([1.0, 2.0]))           // compile error: a tensor of 1 dimension where 2 are needed

fn embed_words<b: Int>(x: Tensor<Float32, shape: [b, 768]>) -> Tensor<Float32, shape: [b, 64]> { … }
```

- `dims` is from 0 to 64. A shape is a list of sizes, each a number known while compiling or a number parameter (2.9). `dims` and `shape` together are a compile error: a shape says its dims.
- A tensor whose type says more may be given where one that says less is expected: a shape where its `dims` is asked for, and either where a `Tensor<T>` is. The other way takes `try` or `catch`: `try Tensor<Float, dims: 2>(t)` and `try Tensor<Float, shape: [2, 2]>(t)` fail with a `SizeError` when `t` has other dimensions or another shape (2.9). They convert no numbers: `T` is `t`'s own, and may be left out, as in `try Tensor<dims: 2>(t)`.
- As for a collection's number (2.9), a `let` with no written type takes its value's type without `dims` or `shape`, as it may change; a `const` keeps them. Where two tensors meet in one place, a shape that differs is dropped, and `dims` is kept when both have as many.
- A tensor whose type has a shape or `dims` can't have its `shape` field set.

**What the checker works out.** It knows these rules for `std.tensor`'s own operations. A shape is in the result's type when every size of it is known, and `dims` when only their number is.

| Written | The result's type says |
|---|---|
| `zeros`, `ones`, `full`, `random`, `normal`, `random_from`, `normal_from`, `random_int`, `from_bytes`, `view_bytes`, `t.reshape` | The shape given: `[2, 6]` written out is that shape; `[n, 6]` with an `n` known while running is `dims: 2`; `u.shape` is what `u`'s type says |
| `tensor.of`, `of_rows` | The sizes of a list literal; else `dims: 1`, `dims: 2` |
| `eye(n)`; `arange`, `linspace` | `[n, n]`; `dims: 1` |
| `+ - * / % **`, `< <= > >=`, `&`, `\|`, `tensor.where` | The broadcast shape |
| `a @ b`, `a.matmul(b)` | `[m, n]`, with the batch before it; a 1-D side's dimension taken out |
| `t.transpose()` | The last two sizes swapped |
| `-t`, `~t`, `map`, `clamp`, `sort`, `argsort`, `cumsum`, `softmax`, `log_softmax`, `inv`, `Tensor<U>(t)` | `t`'s; `a.solve(b)` gives `b`'s |
| `sum`, `mean` and the other reductions along an axis | `t`'s without that size |
| `t[…]` with ranges | One dimension fewer for each index that is one number |
| `t.unique()`, `t[mask]` | `dims: 1` |

- What is known and never fits is an `always-fails` compile error (7.7), with the words of the panic it saves: shapes that don't broadcast, inner sizes of `@` that differ, an axis the tensor doesn't have, `transpose` of fewer than two dimensions, and a `reshape` to another count of numbers.
- A size that is a number parameter, or not known, is never an error while compiling: the operation checks it when it runs.
- `x += y`, `x @= y` and the like, for an `x` whose written type has a shape or `dims`, need a result that keeps to it.

## Softmax and sampling

`softmax`, `log_softmax` and `logsumexp` work along an axis without overflowing: each lane's largest number is taken from every number before its `exp`, so no `exp` is of a number above 0. `t.sample(key, …)` draws the next token from logits, by a `random.Key` (14.15), so a key gives the same index on every run.

| Written | Gives |
|---|---|
| `t.softmax(axis: Int? = none) -> Tensor<T>` | Along the axis, the last for `none`: each number's `exp` over the sum of its lane's, so each lane adds up to 1. The shape is kept |
| `t.log_softmax(axis: Int? = none) -> Tensor<T>` | The `ln` of `softmax`, worked out without the `ln` of a number that rounded to 0 |
| `t.logsumexp()`, `t.logsumexp(axis: Int)` | The `ln` of the sum of the numbers' `exp`s: a `T` of every number, or a tensor along the axis, as the reductions (above) |
| `t.sample(key: random.Key, temperature: Float = 1.0, top_k: Int? = none, top_p: Float = 1.0) -> Int` | For logits, a tensor of one dimension: an index drawn as likely as its number of `softmax(t / temperature)`, from the `top_k` largest, then from the fewest most likely whose probabilities reach `top_p` |

```kavach
use std.random
use std.tensor

fn main() {
    const x = tensor.of([1000.0, 1000.0, 999.0])
    print(x.softmax().items)    // about [0.4223, 0.4223, 0.1554]: exp(1000.0) alone is inf
    print(x.logsumexp())        // 1000.8619948040582
    const logits = tensor.of([2.0, 1.0, 0.0, -5.0])
    const k = random.key(42)
    print(logits.sample(k, temperature: 0.0))      // 0: the largest
    print(logits.sample(k.fold(1), top_k: 2))      // 0 or 1, the same on every run
    print(logits.sample(k.fold(2), top_p: 0.9))    // 0 or 1: they hold 0.91 of the probability
}
```

- **How they are worked out.** For each lane, `m` is its largest number, or 0 when that is `inf` or `-inf` or the lane is empty. Each `exp(x - m)` is worked out as a `Float` by `std.math`'s `exp`, and their sum `s` is exact, rounded once, as `sum`'s. `softmax` gives `exp(x - m) / s`, `log_softmax` gives `(x - m) - ln(s)`, and `logsumexp` gives `m + ln(s)`, each worked out as a `Float` and rounded once to `T`. So the results have the same bits everywhere, and large numbers give what the math says: `softmax` of `[1000.0, 1000.0]` is `[0.5, 0.5]`, where a softmax without `m` gives `inf / inf`, `NaN`.
- Infinities and `NaN` give what PyTorch's give: a lane holding a `NaN` gives `NaN`s; a lane of only `-inf` gives `NaN`s from `softmax` and `log_softmax`, and `-inf` from `logsumexp`; `logsumexp` of no numbers is `-inf`; an `inf` makes `logsumexp` `inf`, and `softmax` `NaN` in its place and 0 elsewhere.
- They need `T: Floating`. `softmax` and `log_softmax` take an axis as `cumsum` does, and each requires an axis the tensor has.

**Sampling** goes in these steps, as Hugging Face's `generate` does:

1. Order the indexes by their logits, largest first, equal logits by index.
2. A `temperature` of 0 gives the first of them, the first largest logit (greedy decoding); the key is not used.
3. Keep the first `top_k`, or all of them for `none` or a `top_k` past the length.
4. Weigh each kept index by `exp((x - m) / temperature)`, `m` the largest logit, as `Float`s. Its probability is its weight over their exact sum.
5. With a `top_p` below 1.0, keep the fewest first ones whose running sum of probabilities, exact and rounded once, reaches `top_p`; the first is always kept.
6. Draw one as `key.categorical` of their probabilities draws (14.15).

```kavach
let tokens: [Int] = []
for step in 0..20 {
    const logits = model.next(tokens)    // a Tensor<Float32>, one logit for each token
    tokens.push(logits.sample(key.fold(step), temperature: 0.8, top_p: 0.95))
}
```

- `sample` requires a tensor of one dimension, no `NaN` or `inf`, a logit above `-inf`, a `temperature` of 0 or more, a `top_k` of 1 or more, and a `top_p` above 0 and at most 1. A logit of `-inf` is never drawn, so a token is masked by setting its logit to `-inf`.
- The key alone decides the index, so it is the same on every machine and in both engines. Draw each token with its own key, as `key.fold(step)` above.

## Open questions

- **`t[i]` of a tensor of more than one dimension.** NumPy gives row `i`. Here a key of numbers only gives a `T`, so it needs one number for each dimension, and `t[i, :]` gives the row. Now that `dims:` is in the type, `t[i]` of a matrix could give the row.
- **`random_int`'s bound, for a maintainer's review.** The runtime draws `random_int`'s numbers all at once, with `random_ints(n, from, until)`, which only the standard library may call. It takes the same bits and keeps the same ones as `random.int`, so a seeded draw gives the numbers it gave before, and the old limit of 65,536 is gone. A bound stays, as a `require` on the shape, because the tests `kavach test` makes try shapes as large as `Int`'s largest and must end within their budget (11.9). It is 16,777,216 (2^24) numbers, a 4,096 × 4,096 matrix, 128 MB of `Int`s. NumPy has no bound. A budget charged per number drawn, as `repeat` charges per kilobyte, would let a program draw more, but a generated test of a huge shape would then fail on its budget instead of being skipped as a case its `require` rules out.
- **Choices made where this page said nothing, closest to NumPy, for review:** `normal`'s order of draws (above); a `Float32` draw of 1.0 drawn again; `percentile` of numbers with a `NaN` is `NaN`, as NumPy's; `percentile` interpolates as NumPy's `_lerp`, from the upper number when the fraction is 0.5 or more; `split_at` panics on points outside `0` to the size; and `cumsum`, `sort` and `argsort` take `axis: Int? = none`, `none` meaning the last axis, as a default can't name `self`.
- **Exact routines on every GPU.** Some GPUs fuse a multiply with an add, and a GPU's `/` may differ in the last bits (15.2, 15.10). Whether every vendor can be made to give the CPU's bits, or such GPUs leave floats to the CPU, needs testing on real hardware.
- **Random tensors on the GPU.** Making them there with the CPU's numbers needs a generator that can jump ahead. Keyed tensors (`random_from`, `normal_from`) have one, Threefry ([decision 0181](../../decisions/0181-keyed-random-numbers.md)), and a `Float32` one is made by a `map` that may run on the GPU; a `Float` one stays on the CPU, as a `gpu fn` holds no `Float`. `random`, `normal` and `random_int` draw from xoshiro256** inside `random.seeded`, which can't jump ahead, so they stay on the CPU.
- **Choices made for linear algebra and the FFT, closest to NumPy, for review:** `Singular` is a record holding the matrix's shape; `solve`'s `x` has `b`'s shape; `det` of a `[0, 0]` matrix is 1.0 and its `inv` is `[0, 0]`, as NumPy's; the pivot of each column is the first number of largest size; a vector's sign is set by its number of largest size, and for `svd` by `u`'s column, `vt`'s row turned with it; `svd` fills a column of `u` for a singular value of 0 with the first unit vector not in the others' span, made orthogonal to them, so `u` stays orthonormal; `eig` and `svd` stop after 100 sweeps if they have not settled; `fft`'s `axis` is `Int? = none`, `none` meaning the last, as `cumsum`'s; the products and sums inside `solve`, `eig`, `svd` and the FFT go in order, not exactly as `sum` does, while `norm` sums its squares exactly; `@` of a tensor of shape `[]` is a panic naming both shapes.
- **`cumsum` without an axis.** NumPy's flattens the tensor first; here it runs along the last axis, as `sort` does.
- **More of NumPy:** several axes at once (`axis: [0, 1]`), keeping the reduced dimension (`keepdims`), `cumprod`, other norms (`ord`), `eig` of matrices that aren't symmetric (complex results), `svd`'s full form, linear algebra on batches of matrices, and `unique`'s counts.
- **A `Complex` number type**, which would make `Spectrum<T>` a `Tensor<Complex<T>>`.
- A size left open in a shape's type (`shape: [_, 768]`), beyond a function's number parameter (2.9), and shape rules for a program's own functions: `fn double<n: Int>(…) -> Tensor<Float, shape: [n * 2]>` needs arithmetic on numbers in types (2.9).
- A `fast` form for sums and the other reductions, not only for `@` (decision 0125, D3). Related: a float sum in a fixed tree or Kahan order the program picks, faster than the exact sum and still the same everywhere.
- **Sampling, for a maintainer's review.** Chosen closest to PyTorch and Hugging Face: `m` of 0 when a lane's largest is infinite; `top_p` keeps each index whose probabilities before it add up to less than `top_p`, as Hugging Face's, with the running sums exact; `temperature` and `top_p` are `Float`s whatever `T` is. Not yet: sampling a batch, `[batch, vocab]` logits giving one index for each row, row `i` with `key.fold(i)`; `min_p` and repetition penalties.
- `BFloat16` and `Float16` for storage (D2), and autodiff as a tape (D4).
- Views that share numbers with the tensor they came from (slices, `transpose`), and the layout choice of to-do 14.
