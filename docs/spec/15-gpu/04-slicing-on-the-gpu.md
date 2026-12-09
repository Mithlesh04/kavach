# 15.4 Slicing on the GPU

Slices (2.19) of a list in GPU memory (15.2) are made on the GPU, so a pipeline doesn't stop to copy the list back ([decision 0134](../../decisions/0134-slicing-and-indexing.md)).

```kavach
for _ in 0..100 {
    xs = xs.map(x => step(x))          // xs stays in GPU memory
}
const firsts = xs[0:1000]              // made on the GPU: no copy back
const lit = xs[::2].map(x => glow(x, 0.5))   // read in place: no slice made
print(firsts[#1])                      // the one copy back: the slice's items
```

- **A slice of a list in GPU memory is made there.** `xs[a:b:step]` copies nothing back to the CPU: the GPU copies the slice's items into a new list in its own memory. The slice stays there like a `map`'s result, so a `map`, `filter`, `sum`, `min` or `max` can follow it there. When the CPU reads the slice, only the slice's items come back, not the whole list.
- **A `map` reads a slice in place.** `xs[a:b:step].map(f)`, or a `map` of a slice kept in a variable, reads the slice's items where they are in the list: from its first item, every `step`th. The slice is never made as a list of its own. It is made, as above, only when something other than a `map` reads it: the CPU, `filter`, `sum`, `min` or `max`. A slice of such a slice reads the first list too.
- **Where it is made.** The GPU makes the slice when the list's items are only in GPU memory, or when the list is there and the slice stays there too (it is kept in a variable, or only a GPU call reads it). Otherwise the CPU makes it, as it makes any slice. An empty slice is made on the CPU.
- **The results are those of the CPU:** the same `#k`, the same clamping, the same step. The ends and the step are worked out on the CPU before the GPU starts, so a step of 0 panics at the same line, with the same message, as on the CPU.
- **A slice in a `gpu fn` is a compile error that says why.** A `gpu fn` holds no lists (15.1), and a program's own `Slice` method (2.16) takes a `Part`, whose ends are `Int?`s, which a `gpu fn` can't hold either.

```kavach
type Pair: Slice {
    a: Float32
    b: Float32

    fn slice(self, part: Part) -> Pair {
        Pair(a: self.b, b: self.a)
    }
}

gpu fn turn(p: Pair) -> Pair {
    p[::-1]       // error: a `gpu fn` can't slice
}
```

*Not built yet:*

- **Tensors** in GPU memory, once they can stay there (14.33), sliced there the same way: `t[0:2, 1:]`, `t[:, #1]`.
- **A program's own `Index` methods** (2.16) called in a `gpu fn` (`v[i]`) when the method fits a `gpu fn` itself (15.1): pure, and only numbers, records and tuples of the four types. An index out of range would panic with the CPU's message and line, as overflow does (15.2).
