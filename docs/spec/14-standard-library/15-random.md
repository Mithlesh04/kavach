# 14.15 std.random

Random numbers, behind the `Random` capability (8.1), written in Kavach (`stdlib/random/random.kav`).

```kavach
use std.random

fn roll() -> Int uses Random {
    random.int(1, 7)            // 1 to 6: the end is left out, as in `1..7`
}
```

| Function | Gives |
|---|---|
| `random.int(from, until) -> Int` | A whole number from `from` up to, not including, `until`; each equally likely. `until` must be greater than `from` (a `require`) |
| `random.float() -> Float` | A number from `0.0` up to, not including, `1.0` |
| `random.bool() -> Bool` | `true` or `false`, each half the time |
| `random.pick<T>(items) -> T?` | One of `items`, each equally likely; `none` when there are none |
| `random.shuffle<T>(items) -> [T]` | A copy of `items` in a random order, every order equally likely |
| `random.bytes(n) -> Bytes` | `n` random bytes. `n` is from 0 to 65,536 (a `require`), as in browsers' `crypto.getRandomValues`; for more, call it again |

Every function needs `uses Random`. The numbers come from the operating system's cryptographically secure generator, so they are safe for tokens, keys and passwords; there is no weaker, faster kind to pick by mistake.

Under `kavach test`, the `Random` fake (11.5) gives numbers from the test run's seed instead, so a run can be repeated exactly (11.9).

`std.random` asks the runtime for 64 random bits at a time, with `random_bits()`, which only the standard library may call. Everything else is Kavach code in the module: a whole number in a range takes bits until they fall in an unbiased span, so no value comes up more often than another.

`tensor.random_int` (14.33) asks the runtime for many whole numbers at once, with `random_ints(n, from, until)`, which only the standard library may call either. The runtime draws each one from the same bits, in the same way, as `random.int`, so a seed gives the same numbers whichever is called.

## Seeded

`random.seeded(seed) { … }` runs its block with every `std.random` function drawing from `seed` instead of the operating system (4.8, [decision 0107](../../decisions/0107-traces-and-metrics.md)). The same seed gives the same numbers, on every machine and in every version of Kavach: for simulations, generated worlds and games whose players must all see the same thing.

```kavach
use std.random

fn world(seed: Int) -> [Int] uses Random {
    random.seeded(seed) {
        [random.int(0, 100), random.int(0, 100), random.int(0, 100)]
    }
}
// world(7) gives the same three numbers on every run
```

- The numbers come from xoshiro256**, its state made from `seed` by SplitMix64, as their published versions make it.
- They are not safe for keys, tokens or passwords: anyone who knows the seed knows the numbers.
- `uses Random` is still needed, and under `kavach test` the seed wins over the `Random` fake.
- Seeds nest: an inner `seeded` block draws from its own seed, and the outer one goes on after it where it left off.
- The seed belongs to the task running the block. A task spawned inside it draws from the operating system: tasks may take turns in different orders on different machines (`spawn cores`, 9.8). For numbers that repeat across tasks, give each task a key ([below](#keys)).

## Keys

Built: `random.key`, `split`, `fold`, `uniform`, `normal`, `categorical` and `shuffle`, written in Kavach in `stdlib/random/random.kav`, the `Float32` normal's table in `stdlib/random/quantile.kav`; and `fold`, `uniform` and `normal` on the GPU, whose code the compiler writes (`compiler/backend/wgsl/src/random.rs`) ([decision 0181](../../decisions/0181-keyed-random-numbers.md)).

A **key** gives random numbers that repeat across tasks, cores and the GPU, as JAX's keys do. A number is worked out from a key alone, so no task's numbers depend on what another did first, or on how many threads ran.

```kavach
use std.random

fn simulate(key: random.Key) -> Float {
    key.uniform<Float>()
}

const keys = random.key(42).split(8)
const runs = keys.map(k => spawn cores simulate(k))   // the same 8 numbers on 1 core or 64
```

| Call | Gives |
|---|---|
| `random.key(seed: Int) -> Key` | The key for `seed` |
| `key.split(n: Int) -> [Key]` | `n` new keys, each unlike `key` and the others; `n` is from 0 to 2^32 (a `require`) |
| `key.fold<N: Number>(i: N) -> Key` | The key for the whole number `i`, from 0 up to 2^32 (a `require`), of any number type, so a `gpu fn` folds with a `UInt32`: a step, a layer, an item, a task |
| `key.uniform<T: Floating>() -> T` | A number from `0.0` up to, not including, `1.0` |
| `key.normal<T: Floating>() -> T` | A number from the standard normal distribution: mean 0, standard deviation 1 |
| `key.categorical<T: Floating>(weights: [T]) -> Int` | An index of `weights`, each as likely as its weight. Weights are 0 or more and not all 0 (a `require`) |
| `key.shuffle<T>(items: [T]) -> [T]` | A copy of `items` in an order the key chooses, every order equally likely |

- **A key is a value.** `random.Key` is a record of two `UInt32`s, `high` and `low`; `random.key(seed)` puts the seed's top 32 bits in `high` and the bottom 32 in `low`. A key can be printed, compared, stored in a checkpoint and passed to a task or a `gpu fn`.

  ```kavach
  print(random.key(7))    // Key(high: 0, low: 7)
  ```

- **No capability.** Keyed functions need no `uses Random`: the same key and arguments give the same result on every run, every machine and in both engines. Under `kavach test`, the `Random` fake doesn't change them.

  ```kavach
  fn noise(key: random.Key) -> Float32 {   // no `uses Random`
      key.uniform<Float32>()
  }
  ```

- **One key, one draw.** Every draw starts at the beginning of its key's numbers, so two draws from one key use the same bits. Split or fold the key for each draw.

  ```kavach
  const k = random.key(1)
  const a = k.uniform<Float>()
  const b = k.uniform<Float>()           // a == b
  const c = k.fold(1).uniform<Float>()   // another number
  ```

- **Splitting and folding.** `split` and `fold` make keys with Threefry, from counters no draw uses, so a new key's numbers are unrelated to its parent's. `key.split(n)[j]` and `key.fold(j)` are different keys.

  ```kavach
  const k = random.key(42)
  const rates = (0..1000).map(step => k.fold(step).uniform<Float>())   // each step its own key
  ```

- **The generator** is Threefry-2x32 with 20 rounds (decision 0181 gives every step). Word `n` of a key's numbers is word `n % 2` of Threefry's result for the key and the counter `n / 2`.
- **`uniform`** is made exactly: a `Float32` is `Float32(w >> 8) * 2^-24` from the first word `w`, a `Float` is the first two words' top 53 bits times `2^-53`, as `random.float()` has.

  ```kavach
  const x = random.key(3).uniform<Float32>()   // x >= 0.0 and x < 1.0
  ```

- **`normal`** of a `Float32` takes one word, and reads the normal distribution's quantile from a fixed table with only `+` and `*` (decision 0181), so the CPU and the GPU agree. On the GPU, each product of the polynomial is rounded before its add, as on the CPU, even where the GPU would fuse them (15.2). Its numbers reach about ±6.3, and each is within 4 units in the last place of the true quantile, or within 2^-24 of it near 0. Each of the table's segments is a polynomial of degree 4: one of degree 3 misses that bound. `scripts/fit-normal-table.kav` fitted the table, and shows how; the table is frozen, as changing it would change every program's numbers. A `Float` takes four words, by Box–Muller as `tensor.normal` does (14.33): `math.sqrt(-2.0 * math.ln(u)) * math.cos(math.tau * v)`, `u` being `1.0` minus the first uniform and `v` the next.

  ```kavach
  const z = random.key(3).normal<Float32>()   // the same bits on the CPU and the GPU
  ```

- **`categorical`** draws `u` as a `Float` `uniform`, then gives the first index whose running sum of weights, added in order as `Float`s, is above `u` times their total; if rounding leaves none, the last index whose weight is above 0. A weight of 0 is never chosen. It takes weights, not logits: turn logits into weights with `math.exp` or a softmax first.

  ```kavach
  const i = random.key(5).categorical([0.1, 0.0, 0.9])   // 0 or 2, 2 nine times in ten
  ```

- **`shuffle`** is `random.shuffle`'s Fisher–Yates shuffle, each index drawn as `random.int` draws it, from the key's words instead of the operating system.

  ```kavach
  const order = random.key(9).shuffle([1, 2, 3, 4])   // the same order on every run
  ```

- **On the GPU.** A `gpu fn` may take a `random.Key` and call `fold`, with a `UInt32`, and `uniform` and `normal` of `Float32` on it, and gets the CPU's bits. So each item can have its own number, whatever the GPU's thread count:

  ```kavach
  gpu fn drop(x: Float32, i: UInt32, key: random.Key) -> Float32 {
      if key.fold(i).uniform<Float32>() < 0.1 { 0.0 } else { x / 0.9 }
  }
  ```

  A `map` runs such a `gpu fn` on the GPU when its lambda passes the key's fields, as a lambda passing a captured record whole runs on the CPU (15.2). The `gpu fn` makes the key from them:

  ```kavach
  use std.random
  use std.random.{Key}

  gpu fn noise(i: UInt32, high: UInt32, low: UInt32) -> Float32 {
      Key(high: high, low: low).fold(i).normal<Float32>()
  }

  const k = random.key(7)
  const (high, low) = (k.high, k.low)
  const zs = (UInt32(0)..UInt32(1_000_000)).map(i => noise(i, high, low))   // on the GPU
  ```

  A `fold` with an `Int32`, as a `for` loop counts, is a compile error in a `gpu fn`, which says to write `key.fold(UInt32(i))`: a negative number would panic, with another message than the CPU's. `tensor.random_from` and `tensor.normal_from` (14.33) make whole tensors from a key, a `Float32` one on the GPU when the runtime chooses it.
- **Keys sit beside the rest.** Without a key, every function above draws from the operating system or from `random.seeded`'s seed, as before. Keys are for numbers that must repeat across tasks and devices.

## Open questions

- **A warning for a key drawn from twice.** Two draws from one key give the same bits (above). The checker could warn when a key is used after a `split`, or drawn from twice, as JAX's documentation asks people not to do.
- **A fresh key from the system.** `random.key(seed)` needs a seed; a `random.new_key() -> Key uses Random` could take one from the operating system, for runs that need to repeat only once recorded.
- **Logits for `categorical`**, as JAX takes them, through Gumbel-max, which needs `ln(-ln u)` per category, and a batch form over a tensor's rows (to-do item G6's sampling).
- **Fused multiply-add on the GPU, for other exact routines.** Some GPUs fuse a multiply with an add (15.2). The code the compiler writes for a `Float32` normal keeps each product apart from its add, so it gives the CPU's bits on those GPUs too (one NVIDIA GPU fused them, 2026-12-08). The same question stands for every other exact routine on the GPU (14.33).
