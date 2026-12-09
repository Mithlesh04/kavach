# interop/

Lets Kavach use existing code, and existing code use Kavach, so nobody has to rewrite their stack to adopt it.

| Folder | Lets you | Phase |
|---|---|---|
| `c/` | Call C libraries (and anything with a C ABI) | 2 |
| [`bind/`](bind/README.md) | Call a Kavach library from Python, C#, Java, Go and Node.js: the bindings `kavach build --lib --bind` writes (spec 10.10) | 2 |
| `python/` | Use Python packages such as NumPy or PyTorch: planned as a package built on `extern c library`, not in the language ([decision 0221](../docs/decisions/0221-calling-kavach-from-other-languages.md)) | 3 |
| `js/` | Use npm packages; run Kavach inside Node.js: planned as a package, as for Python | 3 |

See [spec 10.7](../docs/spec/10-modules-and-packages/07-interop.md) for the `extern` syntax, and [spec 10.10](../docs/spec/10-modules-and-packages/10-a-library-for-other-languages.md) for libraries other languages call.

**Status:** C works in native code for functions that take numbers, booleans, `Ptr`s, text, `Bytes`, records and callbacks and give numbers, booleans, `Ptr`s and records: `extern c "name" { fn … }` is parsed into ordinary functions marked with their library, the checker keeps calls inside `unsafe`, and the code generators call the C symbol (`compiler/lower/src/lower_c.rs`); text goes as a zero-terminated copy and comes back through `p.text()`, and `alloc`, `free`, `read` and `write` work on C's memory (`compiler/lower/src/lower_ptr.rs`). The folders here hold the parts that need more than the compiler: none yet. A callback is a named Kavach function that can't fail, passed as its bare address. The other way round, `kavach build --lib` makes a Kavach library into a shared library with a C header (spec 10.10). Records reach C through `Ptr`s, laid out as C structs, and by value, as C passes a `struct` (on x86-64 only for now). C functions whose parameters end in `...`, as `printf`'s do, take numbers, `Ptr`s and text after their own. The rules are in spec 10.7.
