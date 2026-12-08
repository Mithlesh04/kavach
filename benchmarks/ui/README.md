# UI-like benchmark

What a user interface does every frame: thousands of rectangles and text runs, and a few thousand reads of `Shared` state (6.2), turned into draw lists for `std.gpu` (14.24.1). It answers two asks of the UI framework item in the [to-do](../../docs/vision/todo.md) (step 7, item 2): ask 11's UI-like benchmark, and ask 36's same frame under `kavach run` and native.

| File | What it is |
|---|---|
| [kavach/frame.kav](kavach/frame.kav) | The frame in Kavach: builds the draw lists (first number), then draws whole frames into an off-screen canvas (second number) |
| [cpp/frame.cpp](cpp/frame.cpp) | The same draw lists built in C++, each shared value behind its own `std::mutex` as Kavach's `Shared` is (first number only) |

## The frame

A 3840 × 2160 picture holds 16 lists side by side, each 240 pixels wide with rows 20 pixels tall, so 109 rows of each list show (the top and bottom ones in part). Each list scrolls by its own offset, which changes every frame. Each row has:

- a background rectangle, striped, or tinted when the row is ticked;
- a check box and a button, rectangles with rounded corners;
- the row's label (`Report 3417`), a text run shaped once when the program starts, as a UI keeps shaped text that doesn't change;
- the button's count, a text run formatted and shaped every frame, as text that changes is;
- two `Shared` reads: whether the row is ticked, and its count.

So a frame is 1,744 rows: 5,232 rectangles, 3,488 text runs of about 22,500 glyphs, and 3,488 `Shared` reads. Between frames, 16 rows change (a count goes up, a box is ticked or not), outside the timer.

- **The font is made up:** glyph `k` (its code less 32) moves the pen 5 + `k` % 4 pixels, and its picture is a cell of a 128 × 60 one-channel atlas the program makes. So the benchmark needs no font file, runs the same in a container with no fonts (14.31.1), and C++ does exactly the same work. Shaping with `std.font` is not in the frame: a UI shapes text when it changes, not every frame.
- **The draw lists** are four lists of records, as a UI batches by kind: the rows' rectangles, the check boxes, the buttons (each list drawn with its own corner radius), and the glyphs. Both programs make new lists each frame.
- Both programs print the same counts and the same `check:` sum, of every rectangle's and glyph's place in the 200 timed frames: if they differ, the two built different frames.

## What is measured

1. **Building the draw lists:** the time `build` takes for one frame, on one core: 200 frames after 10 not timed, the median (p50) and p99, in microseconds. Neither program starts a thread for it. Measured three ways: Kavach under `kavach run` (the interpreter), Kavach built with `kavach build`, and C++ (`g++ -O2` on Linux, `cl /O2` on Windows).
2. **Drawing into a canvas:** whole frames, each built, drawn into a 3840 × 2160 canvas (14.24.1) with four draws (three of rounded rectangles, one of glyphs from the atlas) and shown, 30 back to back after one that opens the GPU and compiles the pipelines. The last frame's read back waits for the GPU, so the time is the GPU's too. The read back of 33 MB is part of the time, so the program also times one more read back alone, to show its share. Kavach only, under `kavach run` and native: a C++ program would need a GPU interface of its own (Vulkan, or `wgpu` from C), and would compare that, not Kavach.

## Results

*To measure*: the CPU part on the Linux build server in Docker, the canvas part on its software GPU (lavapipe), and both on [the laptop](../README.md#the-machine) under Windows with its RTX 4050. Each result names the Kavach commit (`kavach --version`).

### Building the draw lists

One core on every row: each program is pinned to one core (`taskset -c 2` on Linux, `start /affinity 4` on Windows). Microseconds a frame, and the peak memory of the whole run.

| Machine | Way | Cores | Median (p50) | p99 | Peak MB |
|---|---|---|---|---|---|
| Linux server, Docker | Kavach, `kavach run` | 1 | to measure | to measure | to measure |
| Linux server, Docker | Kavach, `kavach build` | 1 | to measure | to measure | to measure |
| Linux server, Docker | C++, `g++ -O2` | 1 | to measure | to measure | to measure |
| Windows laptop | Kavach, `kavach run` | 1 | to measure | to measure | to measure |
| Windows laptop | Kavach, `kavach build` | 1 | to measure | to measure | to measure |
| Windows laptop | C++, `cl /O2` | 1 | to measure | to measure | to measure |

### Drawing into a canvas

The program's own work is one task. A software GPU draws on the processor, with as many threads as it takes: on Linux the row with one core pins everything to one core, the GPU's threads too, and the row with all cores pins nothing. Microseconds a frame, the whole frame: built, drawn, shown.

| Machine | GPU | Way | Cores | A frame | Read back alone |
|---|---|---|---|---|---|
| Linux server, Docker | lavapipe (software) | Kavach, `kavach build` | 1 | to measure | to measure |
| Linux server, Docker | lavapipe (software) | Kavach, `kavach build` | all (64 threads) | to measure | to measure |
| Linux server, Docker | lavapipe (software) | Kavach, `kavach run` | all (64 threads) | to measure | to measure |
| Windows laptop | RTX 4050, Vulkan | Kavach, `kavach build` | 1 for the program | to measure | to measure |
| Windows laptop | RTX 4050, Vulkan | Kavach, `kavach run` | 1 for the program | to measure | to measure |

## Running it

Each program prints its lines: the frame's counts, `check:`, `build:` with the median and p99, and in Kavach `canvas:`. The `check:` line must be the same in all of them.

Linux:

```
kavach build benchmarks/ui/kavach/frame.kav -o ui-frame
g++ -O2 benchmarks/ui/cpp/frame.cpp -o ui-frame-cpp
taskset -c 2 kavach run benchmarks/ui/kavach/frame.kav
taskset -c 2 ./ui-frame
taskset -c 2 ./ui-frame-cpp
KAVACH_GPU=software ./ui-frame                  # the canvas on lavapipe, all cores
KAVACH_GPU=software taskset -c 2 ./ui-frame     # the canvas on lavapipe, one core
/usr/bin/time -f %M ./ui-frame-cpp              # peak memory, in KB
```

Windows (a Developer Command Prompt, for `cl`):

```
kavach build benchmarks\ui\kavach\frame.kav -o ui-frame.exe
cl /O2 /EHsc /std:c++17 benchmarks\ui\cpp\frame.cpp /Fe:ui-frame-cpp.exe
start /b /wait /affinity 4 kavach run benchmarks\ui\kavach\frame.kav
start /b /wait /affinity 4 ui-frame.exe
start /b /wait /affinity 4 ui-frame-cpp.exe
```

The canvas needs no window or screen, only a GPU, or a software one (14.24.3). Without either it prints `canvas: not drawn:` and why.
