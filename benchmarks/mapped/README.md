# Mapped files

A model's weights in a file: 1 GB of `Float32`s, mapped with `fs.map` and made a tensor in two ways, then 4,096 numbers read from all over it, as a model's first steps read a few rows (spec 14.33, [decision 0184](../../docs/decisions/0184-copy-free-views-of-mapped-bytes.md)):

| Way | What it does |
|---|---|
| `copy` | `tensor.from_bytes<Float32>(b, [n])`: every number copied into the program's memory first |
| `view` | `tensor.view_bytes<Float32>(b, [n])`: the numbers read where the file is, with no copy |

| Folder | Contents |
|---|---|
| [kavach/](kavach/) | `weights.kav`, run as `weights <file> copy` or `weights <file> view` |

This compares Kavach with itself: it shows what the copy costs. It needs a file and an argument, so `scripts/run-benchmarks.sh` doesn't run it. Run it by hand on Linux:

```
perl -e '$b = pack("f<", 0.5) x (1 << 20); print $b for 1..256' > w.bin
kavach build benchmarks/mapped/kavach/weights.kav -o weights
/usr/bin/time -f "%e s %M KB" ./weights w.bin copy
/usr/bin/time -f "%e s %M KB" ./weights w.bin view
```

## Results

Measured 2026-12-09 on the branch that built `view_bytes`, before it landed (`kavach --version` printed a snapshot, 2a330ad7), on the build server, not [the laptop](../README.md#the-machine): an AMD EPYC 7452 (32 cores, 64 threads), 64 GB, in a Docker container limited to 16 GB, `kavach build` (LLVM). One core: neither way uses more. The file was in the system's cache (written just before), so no run read the disk. Six runs of each, in two rounds of three copies, then three views; the table gives the fastest and the slowest, and the peak memory (GNU time's `%M`).

| Way | Seconds | Peak memory |
|---|---|---|
| `copy` | 0.94 to 1.23 | 2,050 MB |
| `view` | 0.05 to 0.14 | 259 MB |

**What the numbers say:** a view is ready about 10 to 20 times sooner, and holds an eighth of the memory. The copy holds the gigabyte twice: the file's pages it read, and its own copy of them. The view's 259 MB are the file's pages around the 4,096 numbers read, which the system loads in blocks; they are the system's cache, shared with any other program that maps the file. From a cold disk the copy would also wait for the whole file to be read, and the view only for the pages it uses; that wasn't measured here, as the container can't empty the system's cache.
