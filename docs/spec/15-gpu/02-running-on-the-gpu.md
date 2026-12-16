# 15.2 Running on the GPU

`list.map(f)` runs on the GPU when:

1. `f` is a `gpu fn` taking one value, or a lambda made only of calls to `gpu fn`s, its parameter or the parameter's fields, numbers, and captured values of the four types above or fields of those types of a captured record (`p => glow(p, gain)`, `p => step(p.x, p.v)`, `q => step(q, peer.x)`);
2. the list's items are one of those types, or tuples or records of 1 to 16 fields of those types. So two lists of numbers can run together through `collections.zip` (14.9):

```kavach
type Particle {
    x: Float32
    v: Float32
}

const moved = particles.map(p => step(p.x, p.v))
const sums = collections.zip(xs, ys).map(t => add(t.0, t.1))
```

3. the work is big enough for the GPU to win, and the machine has a GPU. The runtime decides from the list's length and the work per item, which the compiler estimates from the `gpu fn` (its operations, with a loop counted once per round). While the GPU is still opening, at the program's start, only work that would take the CPU longer than opening it waits for it.

Otherwise the same `map` runs on the CPU. The code is the same either way, and so are the results.

A field of a captured record is captured as a number of its own, as if copied into a `const` first, so the GPU gets only the fields the lambda reads. A lambda that uses the whole record (`q => near(q, peer)`) runs on the CPU, as does one reading a field of a captured tuple (`t.0`): copy that into a `const` first.

The code the GPU runs and the code the CPU runs give the same results:

- Whole-number arithmetic is checked on the GPU too: overflow and division by zero panic with the same message as on the CPU, naming the same line inside the `gpu fn`. When several items fail, the GPU may report a different one first.
- A `map` whose list stays in GPU memory (below) doesn't wait for the GPU to finish, so frames run back to back ([decision 0061](../../decisions/0061-gpu-maps-dont-wait.md)). A panic in its `gpu fn` is reported the next time the program reads the list on the CPU, or when another GPU call waits for its own result, or when the program ends, with the message and the `gpu fn`'s line as always; code after the `map` may have run by then.
- `+`, `-` and `*` on `Float32` give the same bits as on the CPU, unless the GPU fuses a multiply with an add (one rounding instead of two). `/`, `%`, `**`, `math.pow`, `math.sqrt` and the angle, hyperbolic, `exp`, `ln`, `log2` and `exp2` functions, `to_radians` and `to_degrees` may differ in the last bits, and `fma` may round twice, as WGSL allows; `floor`, `ceil`, `round`, `trunc` and `sign` are exact.

A list that a GPU `map` read or made may stay in GPU memory for a while (the runtime decides how long), so a later `map` of it doesn't copy it over again. This is invisible to the program. 15.7 keeps it while the program holds it, and sends only the items set.

```kavach
const steps = xs.map(p => glow(p, 0.5))      // xs and steps stay in GPU memory
const more = steps.map(p => glow(p, 0.25))   // reads steps there: no copy over
```

A `map`'s result kept in a variable stays only in GPU memory until the CPU reads it ([decision 0055](../../decisions/0055-gpu-results-stay-until-read.md)). So a loop of `map`s copies the list back once, at the first read after the loop, and a list that only the GPU reads is never copied back. This is invisible too: every read sees the list's items. A panic in such a `map` shows later, as the list above says.

```kavach
for _ in 0..100 {
    xs = xs.map(x => step(x))   // stays on the GPU
}
print(xs[7])                    // the one copy back
```

`sum`, `min` and `max` of `Int32` or `UInt32` items can end such a pipeline on the GPU (a `sum` of `Float32` items runs on the CPU for now, 15.5): when the list is in GPU memory, they run there, and only the result comes back. They give exactly what the CPU gives. A sum of `Float32`s is exact and rounded once (14.2), so the GPU's order of adding can't change its bits. A whole-number sum is an `Int` (14.2). The GPU adds in another order and in the items' own type, and every partial sum is checked: if any running sum, as the CPU adds the items in order, leaves that type, the CPU adds the list again, so the total is the same. A list on the CPU stays there: copying it over would cost more than the CPU's pass.

```kavach
for _ in 0..100 {
    xs = xs.map(x => step(x))
}
print(xs.sum(x => x))           // on the GPU: only the sum comes back
print(xs.max())
```

*Not built yet:* `sum` of `Float32` items on the GPU. The list comes back, and the CPU adds it, with the same result (15.5).

A loop that adds up results doesn't wait for each one. When a statement like `total += xs.map(f).sum(g)` (with `sum`, `min` or `max`, on a list a GPU `map` or `filter` made) is the only place the loop mentions `total`, and the statement only works out numbers from values the loop doesn't change, the loop goes on while the GPU works, so the next chunk is read and copied over in the meantime ([decision 0067](../../decisions/0067-streaming-data-through-the-gpu.md)). The statement still runs once for each round, in order, with its checks, before any code after the loop. A few rounds' work may be under way at once, fewer for big chunks. This is invisible: nothing can read `total` until its statements have run. Only the moment of a panic shows, as for a `map` that doesn't wait: code after the statement in the loop, and later rounds, may have run by then. A panic that stops the task, or an agent's handler (5.6), lets go of the rounds still under way with the rest of what the loop held: their statements never run. A `print(total)` in the loop keeps the loop as written: each round waits for its sum. `kavach check` says which loops wait, and why: `main.kav:7: note: this loop waits for the GPU each round: the loop also reads what it adds up to`. It says so only for loops in the program's own files: a loop inside the standard library, which the program can't change, gets no note.

```kavach
let total = 0
for chunk in try fs.chunks(path, 67_108_864) {
    const xs = chunk.as_list<Int32>() ?? []
    total += Int(xs.map(x => work(x)).sum(x => x))   // the next chunk is read meanwhile
}
print(total)                                         // every chunk's sum has been added
```

`filter` of a list in GPU memory, of one of the four types, or of records and tuples of them (15.5), runs there too, with a lambda that fits a `gpu fn` (it may call one). It keeps the items the CPU keeps, in their order, and its result stays in GPU memory like a `map`'s, so a pipeline can go on after it.

```kavach
const lit = xs.filter(x => x > 0)   // on the GPU: the kept items stay there
print(lit.map(x => step(x)).sum(x => x))
```

`map`s chained in one expression run as one: `xs.map(f).map(g)` works out `g(f(x))` for each item in a single pass on the GPU, so the list between them is never made, copied back or stored. The results are those of the two `map`s; a panic in either stops the work with its message, as on the CPU. On the CPU the two `map`s run as written.

```kavach
const lit = pixels.map(p => scale(p, gain)).map(p => glow(p, 0.5))   // one pass on the GPU
```

A range's `map` makes no list on the GPU. In `(a..b).map(f)` (or `a..=b`) with `Int32` or `UInt32` ends, each item is worked out where it runs, as the range's start plus the item's place, so nothing is copied over. The results are those of the CPU, which maps the range's numbers in order (2.2).

```kavach
const n: Int32 = 1_000_000
const waves = (0..n).map(i => wave(i, 0.5))   // no list of 0 to n - 1 is made or copied
```

The environment variable `KAVACH_GPU` changes where it runs, for debugging: `off` (or `cpu`) runs everything on the CPU, `on` uses the GPU for any length, and `check` runs each `map`, `gpu.run` (15.7) and tensor operation (15.10) on both and panics at the first item whose results differ (floats compared with `near`, 14.2). Under `check`, a list's `sum`, `filter` and the methods of 15.5 run on the CPU only. `[run] gpu = "cpu"` in `kavach.toml` keeps a program's maps on the CPU the same way, as on a machine whose GPU it shouldn't use; `KAVACH_GPU` at launch wins (decision 0126). Both can name a device too (15.6). Both are read in any case: `KAVACH_GPU=CPU` is `cpu`, and `gpu = "Off"` is `"off"`.

With `on` or `check`, a machine whose only GPUs are software ones (14.24.3) uses the first of them, as if named (15.6). GPU work that no GPU can take still runs on the CPU, and the first such work says so on standard error, so a test meant for the GPU can't pass on the CPU unnoticed (for a maintainer's review):

```
kavach: KAVACH_GPU=on, and no GPU could take the GPU work: it runs on the CPU
```

A `map` too big for one pass of the GPU runs in several passes, with the same results. For tests, `KAVACH_GPU_WORDS=1000` lets one pass hold at most 1000 32-bit words, so small lists test this on any machine.
