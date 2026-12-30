# 14.33.2 Softmax and sampling

`softmax`, `log_softmax` and `logsumexp` work along an axis without overflowing: each lane's largest number is taken from every number before its `exp`, so no `exp` is of a number above 0. `t.sample(key, …)` draws the next token from logits, by a `random.Key` (14.15), so a key gives the same index on every run.

## The calls

| Written | Gives |
|---|---|
| `t.softmax(axis: Int? = none) -> Tensor<T>` | Along the axis, the last for `none`: each number's `exp` over the sum of its lane's, so each lane adds up to 1. The shape is kept |
| `t.log_softmax(axis: Int? = none) -> Tensor<T>` | The `ln` of `softmax`, worked out without the `ln` of a number that rounded to 0 |
| `t.logsumexp()`, `t.logsumexp(axis: Int)` | The `ln` of the sum of the numbers' `exp`s: a `T` of every number, or a tensor along the axis, as the [reductions](README.md) |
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
