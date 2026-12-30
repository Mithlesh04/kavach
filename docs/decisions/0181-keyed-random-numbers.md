# 0181. Keyed random numbers: Threefry, split and fold, as JAX has

- **Status:** Accepted (a maintainer chose 2026-12-06)
- **Date:** 2026-12-06
- **Changes:** spec [14.15](../spec/14-standard-library/15-random.md#keys) and [14.33](../spec/14-standard-library/33-tensor/README.md#making-tensors); adds to [0107](0107-traces-and-metrics.md)'s `random.seeded`, which stays

## Context

`std.random` (14.15) draws from the operating system, or, inside `random.seeded(seed) { … }`, from xoshiro256** seeded for the task running the block. A task spawned inside the block draws from the operating system, because tasks may take turns in different orders on different machines.

So work spread over many tasks can't repeat its numbers. Model training needs exactly that: dropout, weight initialisation and data shuffling, split over `spawn cores` or the GPU, must give the same numbers on the next run, on another machine, and with another number of threads. Otherwise a run that went wrong can't be repeated, and two runs can't be compared. A generator that takes its numbers one after another can't do this: the numbers a thread gets depend on what ran before it.

JAX solved it with **keys**: a key is a small value; a number is a pure function of a key and a position; new keys are made from old ones by splitting. Nothing is shared, so the order in which threads run can't change anything. A maintainer chose this for Kavach (to-do step 4, item 1, G1, 2026-12-06), with the same numbers on the CPU and the GPU.

The GPU sets the limits. Kavach's GPU code is WGSL (decision [0044](0044-gpu-through-wgpu.md)), which has 32-bit whole numbers but no 64-bit ones, and no instruction for the high half of a product. Its `+`, `-` and `*` on `Float32` round correctly; its `/`, `sqrt`, `ln`, `sin` and `cos` may differ in the last bits by vendor (spec 15.2). A recipe that must give the same bits on both sides can use only exact whole-number steps and correctly rounded `+`, `-` and `*`.

## Decision

1. **The generator is Threefry-2x32 with 20 rounds**, as Random123 defines it (Salmon, Moraes, Dror and Shaw, 2011), the one JAX uses by default. It takes a key of two 32-bit words and a counter of two 32-bit words, and gives two 32-bit words:
   - `ks2 = 0x1BD11BDA ^ k0 ^ k1`; `x0 = c0 + k0`, `x1 = c1 + k1`.
   - Each round `r` (0 to 19): `x0 += x1`, `x1 = rotl(x1, R[r % 8])`, `x1 ^= x0`, with `R = [13, 15, 26, 6, 17, 29, 16, 24]`.
   - After rounds 4, 8, 12, 16 and 20 (`s` = 1 to 5): `x0 += ks[s % 3]`, `x1 += ks[(s + 1) % 3] + s`, where `ks = [k0, k1, ks2]`.
   - All additions wrap at 32 bits. Key `(0, 0)` and counter `(0, 0)` give `(0x6b200159, 0x99ba4efe)`, Random123's first known answer (checked against Random123's `tests/kat_vectors` on 2026-12-06, with its other 20- and 13-round answers); the tests check all of its known answers.

2. **A key is `random.Key`, a record of two `UInt32`s, `high` and `low`.** `random.key(seed)` takes the seed's 64 bits: `high` is the top 32, `low` the bottom 32 (as JAX's `PRNGKey`). A key is a plain value: it can be printed, compared, saved and passed to a `gpu fn` (15.1 allows records of `UInt32`s).

3. **Keys are pure: no `uses Random`.** Every keyed function gives the same result for the same key and arguments, on every run. The `Random` capability (8.1) marks numbers from the outside world; a key's numbers come from the program. Under `kavach test` the `Random` fake doesn't touch them.

4. **A key's stream.** Word `n` of a key's stream is word `n % 2` of Threefry(key, counter `b`), where `b = n / 2`, `c0` is `b`'s high 32 bits and `c1` its low 32 bits. `b` stays below 2^63, so `c0`'s top bit is always 0. Every draw from a key starts at word 0 of its stream.

5. **New keys, with `c0`'s top bit set**, so they never share a counter with a draw:
   - `key.split(n)` gives `n` keys; key `j` is Threefry(key, `(0x8000_0000, j)`), its two words being `high` and `low`. `n` is from 0 to 2^32.
   - `key.fold(i)` gives one key for the whole number `i`, from 0 up to 2^32: Threefry(key, `(0x8000_0001, i)`). It names a step, a layer, an item or a task without making a list.

6. **Uniform floats are made exactly**, from whole numbers below 2^24 or 2^53, then multiplied by a power of two. Both steps are exact, on the CPU and on every GPU:
   - `Float32`: `Float32(w0 >> 8) * 2^-24`, from 0 up to `1 - 2^-24`.
   - `Float`: `Float((UInt64(w0) << 21) | UInt64(w1 >> 11)) * 2^-53`, 53 bits, as `random.float()` gives.

7. **`Float32` normals: one word each, by a table, in `+` and `*` only.** Box–Muller needs `ln`, `sqrt`, `sin` and `cos`, which differ on GPUs, and polar or Ziggurat methods add division or a varying number of draws. So the standard normal quantile `Q` is read from a table:
   - From word `w`: the sign `s = w >> 31` and `m = w & 0x7FFF_FFFF`. The probability `p = (2m + 1) / 2^33` is between 0 and 1/2, never either. The result is `Q(p)`, below 0, made positive when `s` is 1, so both sides are exactly balanced.
   - For `m` below 256, `Q(p)` is read from a table of 256 `Float32`s, each the true value rounded once.
   - Otherwise `h = 31 - m.leading_zeros()` (8 to 30) picks one of 23 octaves of `p`, the next three bits `g` one of its 8 segments, and the bits below them, at most 24 of them, give `t` from 0 up to 1, made as in point 6. Segment `(h, g)` holds five `Float32`s `c0` to `c4`, and the result is `(((c4 * t + c3) * t + c2) * t + c1) * t + c0`, each `*` and `+` rounded on its own.
   - The table, 256 + 23 × 8 × 5 = 1,176 `Float32`s (under 5 KB), is fitted once by a script kept in the repository, then frozen: it is part of the numbers, and changing it changes every program's numbers. Each result is within 4 units in the last place of the true value, or within 2^-24 of it near 0. A test checks the bound at every segment's ends and middle.
   - The largest result is about 6.3 (for `m` = 0, `p` = 2^-33).

8. **`Float` normals: Box–Muller, as `tensor.normal` does today** (14.33), one number from four words: `u = 1.0 - uniform` (words 0 and 1) and `v = uniform` (words 2 and 3) give `math.sqrt(-2.0 * math.ln(u)) * math.cos(math.tau * v)`. `std.math`'s functions give the same bits on every CPU (decision [0122](0122-floats-give-the-same-bits-everywhere.md)). A `gpu fn` holds no `Float`, so no GPU recipe is needed.

9. **`categorical` and `shuffle` on the CPU, from the stream.**
   - `key.categorical(weights)` takes weights 0 or more, not all 0, draws `u` as a `Float` (point 6), and gives the first index whose running sum of weights, added in order as `Float`s, is above `u * total`; if rounding leaves none, the last index with a weight above 0.
   - `key.shuffle(items)` is `random.shuffle`'s Fisher–Yates shuffle (14.15), each whole number drawn as `random.int` draws it, with 63 bits made from two words of the stream (`((UInt64(w0) << 32) | UInt64(w1)) >> 1`) in place of the system's.

10. **On the GPU.** A `gpu fn` may call `fold` (with a `UInt32`), `uniform` and `normal` of `Float32` on a key, and gets the CPU's bits. Threefry, the uniform and the table go into the GPU code Kavach writes, as `math.sin` does. `tensor.random_from` and `tensor.normal_from` (14.33) make number `i` of a tensor from word `i` of the key's stream (four words for a `Float` normal), so they may run on any number of cores or on the GPU and give the same tensor.

11. **Today's `std.random` stays as it is.** The operating system's generator stays the default for everything without a key, `random.seeded` keeps xoshiro256** and its numbers, and the `Random` fake keeps its role. Keys are added alongside, for work that must repeat across tasks and devices.

## Consequences

- Training, simulations and tests can give every task, step and item its own key, and get the same numbers on one core, on 64, or on a GPU.
- Keyed functions are pure, so generated tests (11.2) try them like any other function, and a key can be stored in a checkpoint to resume a run exactly.
- A key used for two draws gives both the same bits. As in JAX, a program splits or folds a key for each draw. This is easy to get wrong; a warning for it is an open question.
- Threefry costs about 80 simple 32-bit operations for two words: more than xoshiro256** per number, but each number can be made anywhere, in any order.
- `Float32` normals depend on a frozen table and on `+` and `*` being unfused. Some GPUs fuse a multiply with an add (15.2): that open question, shared with every exact routine on the GPU (14.33), applies here too. The uniform recipe has no such step and is exact everywhere.
- The GPU code generator must emit Threefry and the table, and a `gpu fn` must accept a `random.Key` and these three methods. That is compiler work, in the GPU backend, beside the CPU's Kavach code in `stdlib/random`.
- Numbers are not JAX's: the derivation of keys and the float recipes are Kavach's own, though the generator is the same.

## Alternatives considered

- **Philox-4x32-10**, PyTorch's and cuRAND's choice: four words per call in 10 rounds, but each round needs two 32 × 32 → 64-bit products. WGSL has neither 64-bit numbers nor a high-half multiply, so each product becomes four 16-bit products with carries. Threefry needs only add, rotate and xor, the same in Kavach code, in WGSL and on every CPU. Rejected for that, and because JAX's experience shows Threefry is fast enough.
- **Seeding a xoshiro256** generator per task from a key:** repeats across tasks, but a GPU thread can't hold and step 256 bits of state cheaply, and the number of threads would change which numbers come out. Rejected.
- **Box–Muller for `Float32` normals on the GPU:** the GPU's `ln`, `sqrt`, `sin` and `cos` differ by vendor, so the bits would too. Writing exact versions of all four, without division, would be far more code than one table. Rejected.
- **Ziggurat, as NumPy's newer generator uses:** fast, but it draws again on rare misses, so the number of words per number varies, and its tail needs `ln`. Rejected for a counter-based generator.
- **Logits for `categorical`, as JAX takes:** Gumbel-max needs `ln(-ln u)` per category. Weights keep it exact and simple; logits can go through a softmax first (G6). Left as an open question.
- **A key that needs `uses Random`:** would mark pure functions as reaching the outside world, and stop keyed draws in places that can't have capabilities. Rejected.
- **Replacing `random.seeded` with keys:** would change the numbers of every seeded program and force a key into code that has no tasks. Rejected: both stay.
