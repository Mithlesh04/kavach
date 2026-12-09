# 15.7 Lists kept on the GPU

A game keeps data on the GPU for its whole run: meshes drawn every frame, a swarm moved every frame, counters that many GPU threads add to. In Kavach this data is lists, as everywhere else ([decision 0172](../../decisions/0172-lists-kept-on-the-gpu.md), which extends [decision 0106](../../decisions/0106-drawing-on-the-gpu.md)). There is no buffer type, and no call that keeps a list.

```kavach
use std.gpu

gpu kernel fn move(i: Int32, inout dots: [Dot], dt: Float32) {
    const d = dots[i]
    dots[i] = Dot(x: d.x + d.vx * dt, y: d.y + d.vy * dt, vx: d.vx, vy: d.vy)
}

gpu kernel fn count(i: Int32, inout cells: [UInt32], dots: [Dot]) {
    const c = Int32((dots[i].x + 1.0) * 32.0).clamp(0, 63)
    const _ = gpu.atomic_add(cells[c], 1)        // many items add to one cell at once
}

// dots: a `let` [Dot] of a million; cells: a `let` [UInt32] of 64 zeros
for _ in 0..frames {
    gpu.run(move, dots.len(), dots, 0.016)        // dots stays in GPU memory
    gpu.run(count, dots.len(), cells, dots)       // runs after move, and sees its writes
    dots[0] = Dot(x: 0.0, y: 0.0, vx: 0.0, vy: 0.0)   // only this item goes over
    const frame = try screen.frame()
    frame.draw(swarm, quad, instances: dots)      // drawn where it is
    frame.show()
}
print(cells[7])                                   // the one copy back of cells
```

**A list stays on the GPU while the program holds it.** A list any GPU call used (a `map`, `filter` or slice, a `gpu.run`, a draw's vertices, instances or indices, or a list its shared value holds, 15.3) stays in GPU memory until its last holder ends. Its type stays `[T]`. This replaces 15.2's "for a while":

- **Copied back once:** at the first CPU read of its items after a GPU call changed it (15.2). Then the CPU and the GPU both have it, until the next change. `xs.len()` reads no items, so it copies nothing.
- **The CPU side:** a list whose items came from the CPU keeps its CPU copy, so reading it costs nothing. A list a GPU call made or changed has no CPU copy until it is read.
- **A draw of an unchanged list sends nothing,** and its indices aren't checked again: a mesh is sent at its first draw only. `KAVACH_PAR_LOG=1` notes each list a draw sends: `kavach: a draw sent a list of 4 items to the GPU, which keeps it`.
- **When GPU memory runs out,** the list used longest ago leaves it, copied back first if the CPU has no copy. `KAVACH_PAR_LOG=1` notes each one.
- **No capability:** keeping GPU memory needs none, as a `map` needs none.
- **Across tasks:** a list one task kept stays kept in the task that gets it, as a task's value or through a channel. So a task that loads a level draws each mesh once, into a small canvas (14.24.1), and the frames that draw it then send nothing. *Not built yet* in an LLVM build's tasks that run at once on several cores, which get copies (9.8): there a copy is sent again at its first draw. For a maintainer's review: no call sends a list without drawing it, as [decision 0172](../../decisions/0172-lists-kept-on-the-gpu.md) has no call that keeps a list.

**Writing items sends only those items.** `xs[i] = v` and `xs[a:b:step] = ys` (2.19) change a kept list in place when nothing else holds it; the runtime's own hold doesn't count. Only the items set go to the GPU, and a list whose items are only there isn't copied back for it. A list held twice is copied first, as any list is (2.2), on the GPU when its items are there. A change of length (`push`, `pop`, `+=`, `remove`) copies the list back first if it must; the next GPU use sends it whole.

**Kernels.** A `gpu kernel fn` writes lists. `gpu.run(f, n, …)` runs it once for each number from 0 to `n - 1`, all at once, with the other arguments given to every run:

- It takes the item's number (`Int32`) first, then up to 6 lists and any values a `gpu fn` takes (15.1). It gives nothing.
- Its body follows 15.1, and may also read any list it takes by index (`xs[j]`, `xs.len()`, an `Int32`), and set items of its `inout` lists (`xs[j] = v`). Its other lists it only reads. It may call `gpu fn`s, which still take no lists.
- An `inout` argument is a `let` list or a field of one, and one list can't be given twice when one is `inout` (3.9). So no two names reach one list.
- `n` is 0 to 2,147,483,647; more is a panic (a contract): `contract failed: require n >= 0 and n <= 2147483647, the numbers gpu.run gives a kernel` (the wording is for a maintainer's review). An index out of range and an overflow panic with the CPU's message and line, as in a `map` (15.2).
- `gpu.run` doesn't wait for the GPU ([decision 0061](../../decisions/0061-gpu-maps-dont-wait.md)). It runs where its lists are, on the GPU chosen as 15.6 says. With no GPU, with `KAVACH_GPU=off`, or when its lists don't fit in GPU memory, it runs on the CPU, the numbers in order from 0. Called directly, a kernel runs one number on the CPU, as an ordinary function.
- When none of its lists is in GPU memory yet, it goes there only when the work is big enough, as a `map` does (15.2); `KAVACH_GPU=on` sends it there anyway. It runs on the CPU too when a list it sets is also held elsewhere (another variable, a slice not made yet, a frame not shown yet), as the GPU would change it for them too; the CPU copies it first (2.2). Neither changes its results (for a maintainer's review). `KAVACH_PAR_LOG=1` notes each list a run sends, `kavach: a gpu.run sent a list of 1000000 items to the GPU, which keeps it`, and each list copied back, `kavach: a list of 1000000 items came back from the GPU`.
- `kernel` is a word only between `gpu` and `fn`, as `vertex` and `fragment` are (15.3).

**A fixed order.** GPU calls (maps, `gpu.run`s, draws, writes of items) happen in the order the program makes them: each sees what the calls before it wrote, and nothing the calls after it write. A draw sees a list as it was when `frame.draw` was called. Inside one `gpu.run`, the numbers run in no fixed order.

**Atomics.** In a `gpu kernel fn`, these work on an item of an `inout` list of `Int32`s or `UInt32`s, safely when many items change it at once. Anywhere else they are a compile error.

| Call | Does | Gives |
|---|---|---|
| `gpu.atomic_add(xs[j], v)` | `xs[j] += v` | the old value |
| `gpu.atomic_min(xs[j], v)`, `gpu.atomic_max(xs[j], v)` | `xs[j] = xs[j].min(v)`, or `.max(v)` | the old value |
| `gpu.compare_exchange(xs[j], expected, new)` | sets `new` when `xs[j]` is `expected` | `(old, swapped)` |

- An add is checked as `+` is: an overflow panics.
- `compare_exchange` fails only when the item isn't `expected`, never by chance.
- A list an atomic touches can be read and set as usual in the same kernel.
- Called outside `gpu.run`, as an ordinary function, a kernel's atomics read and set the item on the CPU, as they do there.

**Same results as the CPU,** unless items race: two set one item, or one reads an item another sets, in one run. A race gives one of the values written, never broken memory, since every index is checked. Sums, minimums and maximums made by atomics are the same on every run; the old values they give, and `compare_exchange`'s results, depend on the order. `KAVACH_GPU=check` (15.2) compares a kernel's lists, except a kernel that uses those.

Left out on purpose: GPU buffer and pointer types; other atomics (sub, and, or, xor, exchange), and `Float32` and 64-bit ones; writes and atomics in vertex and fragment fns, so a draw stays read-only; workgroup size, workgroup memory and barriers, which come with kernels in `unsafe`; and order between groups inside one run.
