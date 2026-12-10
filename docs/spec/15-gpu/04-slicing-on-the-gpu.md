# 15.4 Slicing on the GPU

Slices (2.19) of a list in GPU memory (15.2) are made on the GPU, so a pipeline doesn't stop to copy the list back ([decision 0134](../../decisions/0134-slicing-and-indexing.md)).

```kavach
for _ in 0..100 {
    xs = xs.map(x => step(x))          // xs stays in GPU memory
}
const firsts = xs[0:1000]              // made on the GPU: no copy back
const lit = xs[::2].map(x => glow(x, 0.5))   // read in place: no slice made
const top = xs[#100:].max()                 // read in place too
print(firsts[#1])                      // the one copy back: the slice's items
```

- **A slice of a list in GPU memory is made there.** `xs[a:b:step]` copies nothing back to the CPU: the GPU copies the slice's items into a new list in its own memory. The slice stays there like a `map`'s result, so a `map`, `filter`, `sum`, `min` or `max` can follow it there. When the CPU reads the slice, only the slice's items come back, not the whole list.
- **A `map`, `filter`, `sum`, `min` or `max` reads a slice in place.** `xs[a:b:step].map(f)`, `xs[::2].sum(x => x)`, or a `filter` of a slice kept in a variable, reads the slice's items where they are in the list: from its first item, every `step`th. The slice is never made as a list of its own. It is made, as above, only when the CPU reads it. A slice of such a slice reads the first list too.
- **Where it is made.** The GPU makes the slice when the list's items are only in GPU memory, or when the list is there and the slice stays there too (it is kept in a variable, or only a GPU call reads it). Otherwise the CPU makes it, as it makes any slice. An empty slice is made on the CPU.
- **The results are those of the CPU:** the same `#k`, the same clamping, the same step. The ends and the step are worked out on the CPU before the GPU starts, so a step of 0 panics at the same line, with the same message, as on the CPU.
- **A slice in a `gpu fn` is a compile error that says why.** A `gpu fn` holds no lists (15.1), and a program's own `Slice` method (2.16) takes a `Part`, whose ends are `Int?`s, which a `gpu fn` can't hold either.
- **A program's own `Index` in a `gpu fn`.** `v[k]` on a type with `Index` (2.16) calls its `index` method there, as on the CPU, when the method fits a `gpu fn` itself (15.1): its key, its result and its body follow the rules of 15.1 (its `self` is read like a parameter). On the GPU it gives the CPU's results; a `require` in it that fails panics with the CPU's message and line, as overflow does (15.2). A method that doesn't fit is a compile error naming what doesn't. `v[#k]` is a compile error there: it calls `len`, which gives an `Int`. **(For a maintainer's review, 2026-12-10:** `#k` left out; a type with more than one `Index` is left out too, as its methods have chosen names.**)**

```kavach
type Pair: Slice, Index<Int32, Float32> {
    a: Float32
    b: Float32

    fn slice(self, part: Part) -> Pair {
        Pair(a: self.b, b: self.a)
    }

    fn index(self, k: Int32) -> Float32
        require k == 0 or k == 1
    {
        if k == 0 { self.a } else { self.b }
    }
}

gpu fn larger(p: Pair) -> Float32 {
    p[0].max(p[1])       // calls `index`: it fits a `gpu fn`
}

gpu fn turn(p: Pair) -> Pair {
    p[::-1]              // error: a `gpu fn` can't slice
}
```

*Not built yet:*

- **Tensors** in GPU memory, once they can stay there (14.33), sliced there the same way: `t[0:2, 1:]`, `t[:, #1]`.
