# UI-like benchmark

What a user interface does every frame: thousands of rectangles and text runs, and a few thousand reads of `Shared` state (6.2), turned into draw lists for `std.gpu` (14.24.1). It answers two asks of the UI framework item in the [to-do](../../docs/vision/todo.md) (step 7, item 2): ask 11's UI-like benchmark, and ask 36's same frame under `kavach run` and native.

| File | What it is |
|---|---|
| [kavach/frame.kav](kavach/frame.kav) | The frame in Kavach: builds the draw lists (first number), then draws whole frames into an off-screen canvas (second number) |
| [cpp/frame.cpp](cpp/frame.cpp) | The same draw lists built in C++, each shared value behind its own `std::mutex` as Kavach's `Shared` is (first number only) |
| [kavach/empty-gpu.kav](kavach/empty-gpu.kav) | An empty window drawn with `gpu.screen` (14.24), for [an empty window's numbers](#an-empty-window) and [the first frame](#the-first-frame) |
| [kavach/empty-pixels.kav](kavach/empty-pixels.kav) | An empty window drawn with `win.present` (14.22.5), no GPU, for the same numbers |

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

1. **Building the draw lists:** the time `build` takes for one frame, on one core: 200 frames after 10 not timed, the median (p50) and p99, in microseconds. Neither program starts a thread for it. Measured these ways: Kavach under `kavach run` (the interpreter), Kavach built with `kavach build` (LLVM, and Cranelift with `KAVACH_BACKEND=cranelift`), and C++ (`g++ -O2` on Linux, `cl /O2` on Windows).
2. **Drawing into a canvas:** whole frames, each built, drawn into a 3840 × 2160 canvas (14.24.1) with four draws (three of rounded rectangles, one of glyphs from the atlas) and shown, 30 back to back after one that opens the GPU and compiles the pipelines. The last frame's read back waits for the GPU, so the time is the GPU's too. The read back of 33 MB is part of the time, so the program also times one more read back alone, to show its share. Kavach only, under `kavach run` and native: a C++ program would need a GPU interface of its own (Vulkan, or `wgpu` from C), and would compare that, not Kavach.

## Results

Measured 2026-12-08 on [the laptop](../README.md#the-machine) under Windows, **under load**: another build and other sessions' work shared the machine, so treat differences under about 10% as noise. Kavach at commit a15a0159 (`kavach --version`), the compiler built with `--release`; C++ by MSVC 19.44 (`cl /O2 /EHsc /std:c++17`). The native programs ran 7 times each, in turns (C++, LLVM, Cranelift, C++, …); `kavach run` ran 5 times. Each figure is the median of the runs, with the lowest and highest in brackets. Every run printed `check: 16669138698`, as a model of the frame written in Python predicts.

*Still to measure*: the Linux build server in Docker, the CPU part and the canvas on its software GPU (lavapipe).

### Building the draw lists

One core on every row: each program is pinned to one core (`taskset -c 2` on Linux, `start /affinity 4` on Windows, logical processor 2), and none starts a thread for this part. Microseconds a frame. Peak memory is of the same program without its canvas part (a copy with `draw_frames` not called), measured by sampling the process's peak working set.

| Machine | Way | Cores | Median (p50) | p99 | Peak MB |
|---|---|---|---|---|---|
| Windows laptop | Kavach, `kavach run` | 1 | 179,809 (176,916–190,911) | 232,777 (225,267–294,693) | 231 |
| Windows laptop | Kavach, `kavach build` (LLVM) | 1 | 2,147 (2,076–2,325) | 3,102 (2,391–4,587) | 30 |
| Windows laptop | Kavach, `kavach build` with `KAVACH_BACKEND=cranelift` | 1 | 1,921 (1,828–2,971) | 2,685 (2,125–4,301) | 29 |
| Windows laptop | C++, `cl /O2` | 1 | 905 (825–1,084) | 1,255 (1,051–3,930) | 13 |
| Linux server, Docker | Kavach, `kavach run` | 1 | to measure | to measure | to measure |
| Linux server, Docker | Kavach, `kavach build` | 1 | to measure | to measure | to measure |
| Linux server, Docker | C++, `g++ -O2` | 1 | to measure | to measure | to measure |

### Drawing into a canvas

The program's own work is one task, pinned to one core as above; the GPU draws. A software GPU draws on the processor, with as many threads as it takes: on Linux the row with one core will pin everything to one core, the GPU's threads too, and the row with all cores pins nothing. Microseconds a frame, the whole frame: built, drawn, shown, with the last frame's read back. The whole program, canvas included, peaked at 560 MB native.

| Machine | GPU | Way | Cores | A frame | Read back alone |
|---|---|---|---|---|---|
| Windows laptop | RTX 4050, Vulkan | Kavach, `kavach build` (LLVM) | 1 for the program | 9,409 (8,697–10,674) | 93,607 (90,478–111,634) |
| Windows laptop | RTX 4050, Vulkan | Kavach, `kavach build` with `KAVACH_BACKEND=cranelift` | 1 for the program | 9,292 (8,669–11,459) | 93,405 (88,414–98,569) |
| Windows laptop | RTX 4050, Vulkan | Kavach, `kavach run` | 1 for the program | 238,280 (222,185–256,712) | 825,344 (761,310–931,762) |
| Linux server, Docker | lavapipe (software) | Kavach, `kavach build` | 1 | to measure | to measure |
| Linux server, Docker | lavapipe (software) | Kavach, `kavach build` | all (64 threads) | to measure | to measure |
| Linux server, Docker | lavapipe (software) | Kavach, `kavach run` | all (64 threads) | to measure | to measure |

**What the numbers say:**

- **Native Kavach builds the frame in about 2 ms, 2.1–2.4× C++ on one core.** At 60 frames a second a frame has 16.7 ms, so the draw lists of a frame this full take an eighth of it. C++ still uses half the time: where the rest goes (the `Shared` reads, each count formatted and its list of characters made, records pushed into lists that grow) is for T-UI-32 and a profile.
- **Cranelift was a little faster than LLVM here** (1.9 against 2.1 ms), so LLVM's optimizations don't help this code yet; the gap is within the load's noise on some runs, but it held in 6 runs of 7.
- **`kavach run` takes about 180 ms a frame, about 85× native**: a UI with this many shapes needs native code, or `kavach run --native`, to reach its frame rate while it is developed; a smaller frame of a few hundred rows would fit.
- **The GPU draws a 4K frame of 5,232 rectangles and 22,625 glyphs in about 9.4 ms a frame (the median)**, the build included, with the program on one core. Reading the canvas back (33 MB into a `[UInt8]`) takes about 93 ms natively and 825 ms under `kavach run`, so a test that reads pixels back should read a small canvas.

## An empty window

What a window program costs before it draws anything (ask 36 of the to-do's UI item): two programs that open a 640 × 480 window and fill it with one colour, one through the GPU (`gpu.screen`, a `frame.clear` and `show`), one with pixels and no GPU (`win.present`). Each prints the wall clock's milliseconds (`time.now_ms()`) once its first picture is shown, then only waits for events, sleeping in `events()` (14.22.1), until a timer ends it after 12 seconds.

- **Executable size:** the file `kavach build` makes, with LLVM and with `KAVACH_BACKEND=cranelift`. It is already stripped: on Linux `strip` takes nothing more off, and on Windows the debug information is never in the file.
- **Time to the first frame:** from the process's creation (as the system records it) to the printed milliseconds, so it holds the loader, the runtime's start, opening the window, the GPU's start and the first `show` or `present` returning. The pixels program makes its 1.2 MB picture in that time too.
- **Idle memory:** the working set and the private bytes 10 seconds after the start, and the peak working set until then.
- **Idle processor use:** the processor time the program used from second 5 to second 10, when it does nothing. Windows counts it in steps of 15.6 ms, so 0 and 16 both mean "under 0.3% of one core".

Measured 2026-12-09 on [the laptop](../README.md#the-machine) under Windows (Intel i7-13700HX; the GPU program drew on the discrete RTX 4050, the default (14.24.3)), **under load**: other sessions' work shared the machine. Kavach at commit edb8e94c, the compiler and runtime built with `--release`. Each program ran 3 times, in turns, by a PowerShell script that started it, read its process at 5 and 10 seconds (`Process.Refresh()`, `WorkingSet64`, `PrivateMemorySize64`, `PeakWorkingSet64`, `TotalProcessorTime`) and waited for its end. Each figure is the median, with the lowest and highest in brackets. The Linux sizes come from the build server in Docker, at the same commit.

| Program | Way | Size, Windows | Size, Linux | First frame, ms | Working set at 10 s, MB | Private, MB | Peak, MB | Processor, s 5–10 |
|---|---|---|---|---|---|---|---|---|
| `gpu.screen` | LLVM | 11.5 MB | 13.8 MB | 1,765 (1,691–2,014) | 179 (179–211) | 402 (402–420) | 191 (189–222) | 16 ms (all 3) |
| `gpu.screen` | Cranelift | 14.2 MB | 13.8 MB | 2,283 (1,771–3,048) | 178 (178–211) | 402 (402–421) | 189 (189–221) | 16 ms (0–16) |
| `win.present` | LLVM | 3.3 MB | 6.8 MB | 70 (68–193) | 22.0 | 20.6 | 22.0 (22.0–22.8) | 0 ms (0–62) |
| `win.present` | Cranelift | 6.1 MB | 6.8 MB | 89 (82–115) | 22.2 | 21.0 | 23.0 | 0 ms (0–16) |

The GPU program with `KAVACH_GPU=low-power`, so on the Intel UHD Graphics, LLVM build: first frame 1,883 ms (1,489–2,336), working set 330 MB, private 329 MB, processor 0 ms (0–31) in seconds 5–10. Shared GPU memory counts in its working set.

**What the numbers say:**

- **Idle costs nothing measurable:** both programs sleep in `events()`, so from second 5 to 10 they used at most one 15.6 ms step of processor time, under 0.3% of one core.
- **The GPU costs about 1.7 seconds and 180 MB at the start; pixels cost 70 ms and 22 MB.** The GPU program spends about 1.9 s of processor time before its first frame, on either GPU, and most of its memory is the GPU driver's. A window is drawn one way for as long as it is open (14.22.5), so a GPU program can't show a quick `present` picture while its GPU starts. Where the 1.7 seconds go (the Vulkan instance, choosing the GPU, the surface) is not measured here.
- **On Windows the LLVM build is 2.7 MB smaller than Cranelift's for both programs**, while on Linux the two are the same size. Why is not measured here.
- On Linux under X11 (the server's Xvfb) `win.present` gives `Unavailable`, as 14.22.5 says, so the pixels program ran only on Windows; the GPU program ran under Xvfb on lavapipe, under `kavach run` and both native builds, as a check that it works, not timed.

*Still to measure:* time, memory and processor use on Linux, on a desktop with a Wayland session and a real GPU.

## The first frame

Where the time to an empty GPU window's first frame goes on Windows, and what Kavach changed. The program is [kavach/empty-gpu.kav](kavach/empty-gpu.kav): it opens a 640 × 480 window, clears it with `gpu.screen` and prints the wall clock's milliseconds once `show` returns. It has no pipelines, so no shader is compiled.

Measured 2026-12-09 on [the laptop](../README.md#the-machine) under Windows (RTX 4050 and Intel UHD 770; the program draws on the RTX 4050 through Vulkan, the default), **under load** from other sessions. Kavach at commit cd3cad4b, built with `--release`, LLVM. A PowerShell script starts the program with .NET's `Process.Start` and times from just before the start to the printed milliseconds, 5 runs, and kills it at once. Steps were timed with temporary timers in the runtime, since removed.

- Timed this way, a program that only prints its milliseconds takes 6–14 ms. Started with PowerShell's `Start-Process` and its output sent to files, the same program took about 500 ms, which is PowerShell's own cost, not the program's: compare such figures only with each other.

| Step | Before, ms | After, ms |
|---|---|---|
| The program's start, to `main` | 12–17 | the same |
| `window.open` | 33–46 | the same |
| Listing through Vulkan (loading the NVIDIA and Intel drivers: 2 GPUs) | 410–430 | 380–410 |
| Listing through DirectX 12 (3 GPUs: the two and WARP) | 225–250 | not before the first frame |
| Listing through OpenGL (1 GPU, already listed) | 125–135 | not before the first frame |
| Opening the RTX 4050 | 34–44 | the same |
| `configure`: the window's swap chain, in the NVIDIA driver | 340–360 | 340–480 |
| The first `frame` and `show` | under 2 | the same |
| **First frame, median of 5 (lowest–highest)** | **1,213 (1,141–1,273)** | **974 (928–1,020)** |

**What changed:** a program's first screen or canvas now opens the first discrete GPU Vulkan lists as soon as Vulkan has listed it, without waiting for DirectX 12 and OpenGL (`runtime/gpu/src/first.rs`, spec 15.6). Vulkan is listed first, so that GPU is device 0 whatever the others add, and no device's number changes. The other interfaces are listed when other GPU work, `gpu.devices()` or `system.gpus()` first needs them; an empty window never does. The time to the first frame fell by about 240 ms, 20%.

**What is left is the drivers' own:** loading the Vulkan drivers (about 400 ms) and making the swap chain (about 350 ms) are about 80% of the 974 ms. The Vulkan instance doesn't wait for the machine's one extra layer (Epic's overlay): with `VK_LOADER_LAYERS_DISABLE=~implicit~` it took the same.

**Tried and not taken:**

- *DirectX 12 first on Windows.* Listing through it took 290–310 ms, opening the GPU 86–200 ms and `configure` 210–230 ms: 1,171 ms to the first frame in a run where Vulkan first, with everything listed, took 1,228–1,270. Only GPUs drawn through Vulkan keep a pipeline cache (14.24), and DirectX 12 without `dxcompiler.dll` compiles pipelines with the slower FXC, so a program with pipelines could lose more than this gains. Left for a maintainer to decide.
- *Opening the GPU while the window opens*, from the program's start: `window.open` takes 33–46 ms, so it could save at most that here, and it would open the GPU for a program that only might draw. Not done.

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

An empty window, on Windows: build each program, then start it and read its process at 5 and 10 seconds, as [above](#an-empty-window). Each prints `shown:` and the milliseconds, and ends by itself after 12 seconds.

```
kavach build benchmarks\ui\kavach\empty-gpu.kav -o empty-gpu.exe
kavach build benchmarks\ui\kavach\empty-pixels.kav -o empty-pixels.exe
```
