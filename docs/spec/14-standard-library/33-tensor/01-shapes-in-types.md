# 14.33.1 Shapes in types

How many dimensions a tensor has, or its whole shape, may be part of its type, so a shape that is wrong is a compile error.

## Dimensions and shapes in the type

From [decision 0137](../../../decisions/0137-numbers-in-types.md) (2.9). `Tensor<Float>` has any number of dimensions; `Tensor<Float, dims: 2>` has exactly two; `Tensor<Float, shape: [3, 4]>` has exactly that shape, so two dimensions as well. What a type says is checked while compiling; what it leaves out is checked when the program runs, as above.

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
| `+ - * / % **`, `< <= > >=`, `&`, `\|`, `tensor.where` | The shape both have, or the broadcast one with a size not known |
| `t.broadcast_to(shape)` | The shape given, as for `reshape` |
| `a @ b`, `a.matmul(b)` | `[m, n]`, with the batch before it; a 1-D side's dimension taken out |
| `t.transpose()` | The last two sizes swapped |
| `-t`, `~t`, `map`, `clamp`, `sort`, `argsort`, `cumsum`, `softmax`, `log_softmax`, `inv`, `Tensor<U>(t)` | `t`'s; `a.solve(b)` gives `b`'s |
| `sum`, `mean` and the other reductions along an axis | `t`'s without that size |
| `t[…]` with ranges | One dimension fewer for each index that is one number |
| `t.unique()`, `t[mask]` | `dims: 1` |

- Two shapes known in full that differ are a `type-mismatch` compile error for an operation item by item, also when one could be broadcast to the other ([broadcasting](README.md#item-by-item-and-broadcasting)).
- What is known and never fits is an `always-fails` compile error (7.7), with the words of the panic it saves: shapes that don't broadcast, inner sizes of `@` that differ, an axis the tensor doesn't have, `transpose` of fewer than two dimensions, and a `reshape` to another count of numbers.
- A size that is a number parameter, or not known, is never an error while compiling: the operation checks it when it runs.
- *Not built yet:* `concatenate`, `stack` and `split` give a plain `Tensor<T>`, and `t.shape` a plain `[Int]` with no `len`.
- `x += y`, `x @= y` and the like, for an `x` whose written type has a shape or `dims`, need a result that keeps to it.
