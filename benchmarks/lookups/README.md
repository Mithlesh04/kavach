# Lookup benchmarks

Single reads at a given index or key (asked for 2026-11-02: at least 20×
the big dynamic languages), in Kavach, C++ (`g++ -O2`), Python and Node
(when installed), timed whole:

| Benchmark | What it measures |
|---|---|
| `index` | 50 million reads at indexes a Lehmer generator picks, from a list of 10 million integers (80 MB, past the caches) |
| `dict` | 20 million reads at keys a Lehmer generator picks, from a map of 2 million entries |
| `words` | 10 million reads at text keys a Lehmer generator picks, from a map of 1 million entries |

Every language runs the same algorithm: the same generator
(`j = j * 48271 % 2147483647`), the same sizes, a running total printed
at the end so nothing is optimized away. The indexes jump around the
whole list, so the reads miss the caches; that memory latency binds every
language the same way, which makes this an honest floor for "how fast can
a lookup be", not a loop the compiler can vectorize.

Run them (Linux or WSL):

```
sh scripts/run-benchmarks.sh "" benchmarks/lookups
```

## Results

Measured 2026-11-09 at commit 38fb662d (`kavach --version`; WSL Ubuntu, g++ 13, Python 3.12, i7-13700HX, [the machine](../README.md#the-machine)), in three rounds of best of 9 (Python: best of 3) one after another; each row is the best of the three rounds. Ratio is Kavach ÷ C++, so below 1 is faster than C++.

| Benchmark | Kavach ms | C++ ms | Ratio | Python ms | × Python |
|---|---|---|---|---|---|
| `index` | 300 | 561 | **0.53** | 17450 | **58×** |
| `dict` | 272 | 613 | **0.44** | 9195 | **34×** |

The ratio in each round, in order: `index` 0.56, 0.54, 0.53; `dict` 0.42, 0.43, 0.44. On 2026-11-02 they were 0.53 and 0.40.

Both pass the bar.

**Prefetching** (`compiler/kir/src/prefetch.rs`) took `index` from 0.86
to 0.53 of C++'s time and `dict` from 0.69 to 0.40. Each read here waits
on main memory in every language; what can change is whether the waits
overlap. The next index comes from the recurrence `j = j * 48271 %
2147483647`, not from what was read, so the compiler runs a copy of the
recurrence 32 rounds ahead and asks the memory for the list item, or
the map bucket, the loop will need then. Measured in C++ first: 16
rounds ahead gave 1.5×, 32 gave 1.66×, 64 no more; 2 MB pages gave 8%.

**What the numbers said before prefetching:** a list read past the caches is one bounds
check and one load, and the check's branch predicts perfectly. A map
read was 1.16× C++ when this benchmark was first measured (85 ns: a
probe in the position index, then the entry's slots — two cache misses).
Two changes made it 1.55× *faster* than C++: integer-keyed maps now
probe sixteen-byte buckets that hold the key and the value together, so
a lookup costs one memory access; and the table keeps this run's hash
seed in itself instead of reading the process-wide `OnceLock` twice per
lookup. C++'s `std::unordered_map` still chases a node pointer per
lookup and cannot change its layout; that is the better-defaults gap
to-do item 1 predicts.

## Text keys: the hash's top bits in the index

Measured 2026-12-09 on branch `sp-cache` (base commit fcb884a12) on the build server: AMD EPYC 7452 (L2 512 KB a core, L3 16 MB per four cores), Linux 6.8, in Docker, g++ `-O2`. The server was **busy** (load 55 to 90 on 64 threads), so only runs in turns compare. `words` times its 10 million reads alone (`time.monotonic_ns`, the map built first), the runtime as it was and with the change built from one checkout, 15 runs each in turns: median, lowest in brackets.

| `words` reads | before ms | after ms | change |
|---|---|---|---|
| 1 core (`taskset -c 40`) | 9161 [7620] | 8264 [7880] | −10% |
| all cores free | 7592 [6158] | 6749 [5233] | −11% |

The whole `words` program against C++ (`std::unordered_map<std::string, int64_t>`), before the change, 7 runs each, 1 core: Kavach 6014 ms median, C++ 6909 ms; both wait on memory for each read.

**What changed:** a map whose keys are not integers found an entry through its position index (4 bytes a position), then compared the entry's stored hash in a separate array, then the key in the entries: three places in memory, each a cache miss in a map past the caches. Each index position now holds the entry number and the top 32 bits of its hash together (8 bytes a position), so a probe compares the hash right there and goes straight to the entry: one miss fewer for each read (`runtime/native/src/table.rs`, [docs/architecture/hash-maps.md](../../docs/architecture/hash-maps.md)). The index takes 4 bytes more a position: for a map past 8 entries, 8 to 16 bytes more an entry. Test: `a_probe_compares_only_keys_whose_hash_bits_match`.
