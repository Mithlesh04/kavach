# 13.10 Measuring it

*Not built yet.* The benchmark arrives in Phase 3 (13.11).

The claim must be measured, not assumed. `benchmarks/tokens/` will hold realistic tasks done by an AI agent twice: once with plain file tools (read, search, write) and once with the Kavach tools.

| Task | Example |
|---|---|
| Find and change | Find every caller of a function and add a parameter |
| Extend | Add a field to a record and use it in two places |
| Fix | Fix a compile error in a large module |
| Feature | Add a small feature, with tests |

For each task the benchmark records input and output tokens, and whether the result is correct. The target is a **90% reduction on finding and editing tasks**. Results are published, including the tasks where the target is not reached.
