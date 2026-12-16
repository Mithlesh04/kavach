# tools/cli/tests/llvm_frees

Parts of [`tests/llvm_frees.rs`](../llvm_frees.rs), which tests that code LLVM builds never reads a value after it is freed or changed.

| File | What it has |
|---|---|
| `kinds.rs` | The types the random programs use, and what makes, turns, reads and changes a value of each |
