# 0184. Copy-free views of mapped `Bytes`: `tensor.view_bytes`

- **Status:** Accepted (a maintainer chose 2026-12-06: the exception, a copy for numbers not aligned, and `tensor.view_bytes`)
- **Date:** 2026-12-06
- **Changes, once accepted:** spec [14.33](../spec/14-standard-library/33-tensor/README.md#making-tensors) (a new function, and its open question on `from_bytes` with no copy closed), [6.1](../spec/06-memory.md#61-level-1-automatic) (one named exception) and [14.3](../spec/14-standard-library/03-fs.md#mapping-a-file) (a line on views); to-do Phase 2, item 13, from step 4, item 1 (G4)

## Context

`fs.map(path, at:, len:)` (spec 14.3) gives a file's bytes as `Bytes` without reading them first. The system loads each page when it is first read. The `Bytes` is not quite a value: another program's writes to the file can show through, and on Linux and macOS a file made shorter ends the reader with `SIGBUS`. Only code that asks for a mapping gets one.

Numbers in such bytes become a list or a tensor only through a copy. `b.as_list<T>()` (2.13) copies them, and so does `tensor.from_bytes<T>(b, shape)` (14.33). For a model's weights this costs three things:

- **Memory.** A 30 GB model can't be copied on a machine with 32 GB. Even when it fits, the copy doubles what the weights take.
- **Start-up.** A copy reads every page at once. A mapping reads only the pages used.
- **Sharing.** Two programs that map one model share its pages. Two copies don't.

A maintainer asked for weights as a tensor with no copy (to-do step 4, item 1, G4; Phase 2, item 13, 2026-12-06: "Yes, plan it").

The hard part is the rule that a list is a value (6.1). A list that reads its numbers from a mapped file shows another program's writes, so it is not quite a value either. Here is what such a list costs in each engine today:

- **Native code** (Cranelift and LLVM share one runtime). A list is an object with a header, then a buffer pointer, a length and a capacity (`runtime/native/src/heap.rs`). Generated code from both backends reads items in place through the pointer, with no call. It changes an item, or pushes one, in place only after an inline check that nobody else holds the list (`rc == 1`); otherwise it calls the runtime, which copies. Lists of 1-, 2- and 4-byte numbers are packed ([0030](0030-byte-packed-lists.md), [0045](0045-packed-lists-of-small-numbers.md)); `Int`, `UInt64` and `Float` take one 8-byte slot each. On a little-endian processor these are exactly the bytes a file holds for the ten number types of fixed size that `as_list` reads. So a list whose pointer points into the mapping reads the right numbers with no change to reading.
- **The interpreter.** A list is a reference-counted vector of boxed values (`compiler/interp/src/items.rs`). Its `fs.map` already reads the whole file instead of mapping it (14.3).

## Decision

**One new function, `tensor.view_bytes<T>(b, shape)`, gives a tensor whose numbers are read in place from mapped `Bytes`, and copied on their first change.**

```kavach
use std.fs
use std.tensor

fn embeddings(path: String, at: Int, rows: Int, cols: Int) -> Tensor<Float32> ! FsError uses Fs.read {
    const b = try fs.map(path, at: at, len: rows * cols * 4)
    tensor.view_bytes<Float32>(b, [rows, cols])        // no copy: read where the file is
}

fn main() ! FsError uses Fs.read, Console {
    const e = try embeddings("model.safetensors", 4096, 50_000, 768)
    print(e[0, 0])                // loads one page of the file
    let tuned = e
    tuned[0, 0] = 0.5             // `tuned` gets its own copy; `e` still reads the file
}
```

1. **The function.** `tensor.view_bytes<T: Number>(b: Bytes, shape: [Int]) -> Tensor<T>` takes the same `T` (a number of fixed size) and has the same `require`s as `from_bytes`. It gives the same numbers as `from_bytes` would.
2. **When it borrows.** In native code, when `b` came from `fs.map` and its bytes are aligned to 8, the tensor's `items` is a **view**: a list that reads its numbers in place from the mapping and keeps the mapping alive. Otherwise the numbers are copied once, as `from_bytes` copies them. `Bytes` that is not mapped is a value, so a copy of it changes nothing a program can see.
3. **Aligned to 8** means the numbers start at a byte of the file that is a multiple of 8 and fill whole 8-byte words: `at % 8 == 0` and `len % 8 == 0`, whatever `T` is, so an odd count of `Float32`s is copied. A mapping starts on a page, so the place in the file decides. Native code reads a list's numbers as 8-byte words, and GPU uploads need them aligned too. **Data not aligned to 8 is copied, not an error.** Both engines then give the same results without the interpreter knowing where a mapped part started. The files this serves are written aligned (GGUF aligns each tensor's data, to 32 bytes by default; safetensors pads its header to 8 bytes). A package that must not copy checks `at % 8 == 0` and `len % 8 == 0` itself, since it chose both.
4. **The exception to 6.1.** A view follows the three rules of a mapped `Bytes` (14.3): another program's writes to the file can show in it, even between two reads of one number; a file made shorter ends the program at the next read past its end on Linux and macOS, and can't be made shorter on Windows; replacing the file (write and rename, as `fs.write_bytes` does) is safe. Inside the program a view is a value: nothing in the program can write the mapped pages.
5. **Copy on write.** The first change to the tensor, or to a list taken from `t.items`, copies all its numbers into the program's memory, as any shared list is copied (6.1). From then on it is a plain value. `t.items` gives the view itself, so the exception goes wherever the list goes.
6. **Native representation.** A view is an ordinary list object: the pointer points into the mapping, the length is the count, the capacity is 0. A mark in the header says it is borrowed (the list's `fixed_len` field, which already marks rings). The `Bytes` it borrows is kept in a small table beside the heap, keyed by the view, so no list gets bigger. Reading needs no change. A push already fails the room check (capacity 0) and calls the runtime, which copies. The inline path that sets an item gains one check of the mark, in both code generators. The runtime's `unique`, `kv_free`, `slots_mut`, and every place that takes a list's buffer apart as a Rust `Vec` (9 places today) copy a view first or skip it: a write into the mapped pages would crash, and freeing them would free memory the system mapped.
7. **The interpreter** copies, as its `fs.map` reads the whole file. So does the fake file system of `kavach test` (11.5). There is no new kind of list there.
8. **`spawn`, `Shared` and channels.** Native code gives a task on another thread a copy of every object it holds ([decision 0020](0020-tasks-take-turns.md)). A view's copy is a new view of the same mapping, not a copy of its numbers. This is safe: the pages are read only, and nothing in the program writes them.
9. **The GPU.** A view of `Float32`, `Int32` or `UInt32` uploads straight from the mapped pages, as a packed list does (0045). The GPU's copy is kept as any list's is (15.7), so a change another program makes after the upload may not reach it; that is inside the exception. A GPU `map` gives a new list, never a view.
10. **Byte order.** Every processor Kavach builds for is little-endian. On a big-endian one, `view_bytes` would copy.

## Consequences

- A model larger than what is left of the machine's memory becomes a tensor at once. Only the pages used are read, and programs that map one model share them.
- Packages for safetensors and GGUF can give tensors with no copy, using only `fs.map` and `view_bytes`.
- One more exception to 6.1. It reaches only programs that call both `fs.map` and `view_bytes`, and the function's name says so.
- A file made shorter can now end the program inside tensor math, far from the `fs.map` call, with no panic message (Linux, macOS). The rule is the one 14.3 gives: map only files nobody changes.
- A copy hides behind data not aligned to 8, and the first change copies every number. A program that will change the weights (fine-tuning) should use `from_bytes`.
- Work to do, spec first: 14.33 gets the function and its rules; 6.1 and 14.3 each get one line pointing to it. Then the native runtime (the view, its table, `unique`, `kv_free`, the `Vec` places, sending to tasks, GPU upload) and the set path in both code generators. Tests: a conformance test for `view_bytes` in both engines (the same numbers as `from_bytes`); native unit tests that a set and a push copy a view, that a task gets a view and not a copy, that the last holder lets the mapping go, and that data not aligned to 8 is copied.

## Alternatives considered

- **Keep copying.** Simple, and no exception to 6.1. But weights too big to copy can't be used at all, and every model pays double memory and a full read at start. `from_bytes` stays, for code that wants a copy.
- **A separate read-only view type**, as `StrView` is for text (2.18): a `TensorView<T>` or a `BytesView<T>`. The type would show the exception. But every tensor method, and every function that takes `[T]` or `Tensor<T>`, would need a second form, or a conversion that copies: the copy we want to avoid. `StrView` works because the text it views never changes; mapped bytes can.
- **Borrowed lists everywhere:** `b.as_list<T>()` borrows from any mapped `Bytes`, or `from_bytes` borrows on its own when it can. No new name. But code that never asked would get the exception, and a snapshot it relies on would become live. Whether numbers are aligned would decide, unseen, between a copy and a view all over a program.
- **`b.view<T>()` on `Bytes`** (2.13), giving a plain `[T]`. More general, and the same kind of list underneath. Not chosen now: the need is tensors, and a tensor checks its shape against its count once, where it is made. It can be added later, on the same view, if a package needs a plain list.
- **An error when the numbers aren't aligned.** It would show the cost at once, instead of a slow start or running out of memory. But the interpreter would have to remember where each mapped part starts, and `view_bytes` would refuse bytes that `from_bytes` takes. Left for a maintainer (below).
- **Reading numbers that aren't aligned in place.** No copy at all. But the runtime reads a buffer as an array of aligned items, and reading such an array out of line is undefined behaviour in Rust; GPU uploads need it aligned too.

## Out of scope

- Views of `Bytes` that is not mapped (a copy is invisible there), and views in the interpreter.
- Writable mappings: changing a model file in place.
- `BFloat16` and `Float16` (D2 in decision 0125) and quantized blocks such as GGUF's `Q4_0`: they are not numbers of fixed size yet. Once a type is, it joins the list.
- Tensor views that share numbers with another tensor (slices, `transpose`), another open question in 14.33.
- Whether `from_bytes`, and `view_bytes` when it copies, fail with a `MemoryError` ([decision 0183](0183-a-typed-error-for-big-allocations.md)) like the other making functions.

## Decided

A maintainer chose (2026-12-06): accept the exception to 6.1 for `view_bytes`, with the three rules of 14.3; numbers not aligned are copied once, not an error; the way in is `tensor.view_bytes`.

Built 2026-12-09 (`runtime/native/src/mapped_lists.rs`, spec 14.33): a view needs its bytes to start and end on 8-byte boundaries, not only `T`'s size, since native code reads a list's numbers a word at a time; other bytes are copied.

- 2026-12-10: a maintainer chose a view to need bytes aligned to 8 (start and length), as native code reads numbers as 8-byte words; data not aligned that way is copied. Rule 3 says so; it said a multiple of `T`'s size before.
