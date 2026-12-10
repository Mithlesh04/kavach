# 15.6 Choosing a GPU

A machine may have several GPUs, of any vendors: an NVIDIA or AMD card, the processor's own Intel or AMD GPU, a software one. Each is a **device**, numbered from 0 as `system.gpus()` (14.25) and `gpu.devices()` (14.24) list them, the best first ([decision 0139](../../decisions/0139-choosing-gpus.md)). GPUs of different vendors share no memory, so a list one GPU holds and another must read goes through main memory.

**By default the system decides.** A program needs no code to use the right GPU:

- **The devices are ranked once, at the first GPU work:** discrete GPUs, then integrated ones, then virtual and other ones, each kind in the order the system lists them. The CPU comes last. A software GPU (`GpuKind.Software`, which draws on the processor) runs work only when chosen, or with `KAVACH_GPU=on` or `check` on a machine with no other GPU (15.2), as the CPU runs Kavach's own code faster.
- **New work goes to the least busy device:** the one with the least work in its queue, by Kavach's own count of the work it sent and hasn't finished; on a tie, the best ranked. A list already in one GPU's memory (15.2) is worked on there.
- **A device that fails is skipped from then on:** one that can't be opened, or runs out of memory. Its work goes to the next device in the ranking, and to the CPU after the last. The results are the same on any device (15.2), so only the time shows it.
- **A device that is lost is opened again** at the next work that goes to it: its driver was reset, it was unplugged, or the system moved the program to another GPU. After a driver reset the GPU is usually there again, so work goes on there; one that can't be opened again fails, as above. Work on it when it was lost goes on as for a device that fails. What it held is gone (below).
- **Listing the devices takes at most 10 seconds.** A GPU driver that doesn't answer by then leaves the program with no GPU: its GPU work runs on the CPU, and a device it names is missing (below). The program's end doesn't wait for that driver either: once its output is written and its finishing hooks have run, the program ends at once, as on `cli.exit` (5.8), so the driver's clean-up can't hold it up.

**A developer can choose**, in four ways:

```kavach
use std.gpu

gpu fn step(x: Float32) -> Float32 {
    x * 0.5 + 1.0
}

gpu(1) fn shade(x: Float32) -> Float32 {     // this function's maps on device 1
    x * x
}

fn main() uses Console, Gpu {
    const xs = [Float32(1.0), Float32(2.0), Float32(3.0)]
    const devices = gpu.devices()            // [GpuDevice], the best first
    for d in devices {
        print(`{d.index}: {d.name} ({d.vendor})`)
    }
    const a = gpu.on(devices[0]) {
        xs.map(step)                         // device 0, as every GPU map in the block
    }
    const b = xs.map(step, on: devices[0])   // this call on device 0
    const c = on gpu(1) xs.map(step)         // device 1, by its number (4.9)
    const d = xs.map(shade)                  // device 1: `shade` says so
}
```

- **A block:** `gpu.on(device) { … }` is a block given to a call (4.8). Every GPU `map`, `filter`, `sum`, `min` and `max` in it runs on `device`, and so does the GPU work of the tasks it spawns (9.1).
- **An argument on a call:** `xs.map(f, on: device)` runs that one `map` on `device`, with any GPU work in working out `xs`. It wins over a block around it. `on:` comes after `f`.
- **A value:** `on gpu(n) x` (4.9) runs the GPU work of `x` on device `n`, as a block does.
- **A function:** `gpu(n) fn` runs the GPU work of the function on device `n`: a `map` given the function, or a lambda calling it (15.2). `n` is a whole number written in the code, 0 or more. A lambda calling `gpu(n) fn`s of two numbers is a compile error. Called from another `gpu fn`, its number means nothing: the outer function's work decides.

Where several choices cover one call, the nearest wins: the call's `on:`, then the innermost `gpu.on`, `on gpu(n)` or `on cpu` around it, then `gpu(n) fn`, then the settings below, then the system. A choice says only where: whether a `map` is big enough to run on a GPU at all is still decided as 15.2 says, and the values are the same as without it.

- **Choosing a device or listing them needs `uses Gpu`** (8.1): `gpu.devices()`, `gpu.on`, `on:`, `on gpu(n)`, and a `map` of a `gpu(n) fn`. A `gpu fn` and its `map` with no choice need nothing, as before.
- **A missing device stops the program at its start,** before any of its code runs, with exit code 1 and a message naming the device and the ones the machine has: a `gpu(n) fn` or an `on gpu(n)` with a number written in the code, or `KAVACH_GPU` or `[run] gpu` naming a device that isn't there (`software` on a machine with no software GPU too; `low-power` is never missing). A number worked out while running that names no device is a panic. A device the list has but that can't be opened is skipped, as a device that fails.

**With no code change**, for one run or for a project:

- `KAVACH_GPU` at launch takes a vendor's name (`nvidia`, `amd`, `intel`, `apple`, `qualcomm`, `arm` or `microsoft`, in any case: the best device of that maker), a device's number (`KAVACH_GPU=1`), a kind, or `cpu`. The kinds are `software`, the first software GPU (14.24.3), and `low-power`, the best integrated GPU, which uses less power, or the system's choice on a machine with none. A name, number or kind takes the system's place; the code's own choices still win. `cpu` (or `off`) keeps every GPU `map` on the CPU, the code's choices too, as do `on` and `check` (15.2).
- `[run] gpu` in `kavach.toml` takes the same devices, kinds and `cpu`, plus `auto`: `gpu = "amd"`, `gpu = "1"`, `gpu = "low-power"`, `gpu = "cpu"`, or `"auto"`, the default, for the system's choice (10.11). `on` and `check`, which are for debugging (15.2), are refused there. `KAVACH_GPU` at launch wins.
- Drawing (15.3, 14.24) uses the program's GPU: the device `KAVACH_GPU` or `[run] gpu` names, or else the best one. A list a `map` left on another device is copied over to be drawn. When no other device opens, drawing uses a software GPU (14.24.3); GPU `map`s go to the CPU, as before.
- **Drawing doesn't wait for the whole list.** The interfaces are listed in a fixed order, Vulkan first, so when Vulkan lists a discrete GPU, the first it lists is device 0 whatever the others add. With no device named, a program's first screen or canvas opens that GPU as soon as Vulkan has listed it, and the other interfaces are listed when other GPU work, `gpu.devices()` or `system.gpus()` first needs them. The numbers are the same as when everything is listed first; only the first frame comes sooner (about 0.3 s on a Windows laptop, [benchmarks/ui](../../../benchmarks/ui/README.md#the-first-frame)). (Accepted by a maintainer, 2026-12-09.)
- `KAVACH_PAR_LOG=1` notes each device when it opens, each device skipped, with why, and a listing given up at its limit.

**A big job splits across the GPUs** ([decision 0144](../../decisions/0144-one-map-across-gpus.md)), as an `on cores` loop is cut across cores (4.9). A `map` (or `map`s chained into one, 15.2) is cut into parts, one for each device, when all of these hold:

- **No choice covers it:** no `on:`, `gpu.on`, `on gpu(n)` or `gpu(n) fn`, and no device named by `KAVACH_GPU` or `[run] gpu`. A choice says where the work goes, so it goes there whole.
- **Its items are in main memory.** A list already in one GPU's memory is worked on there (above), and so are `filter`, `sum`, `min` and `max`, which run only on a list a GPU holds (15.2).
- **Two or more devices may take automatic work:** not software, not failed, and open. A device not open yet doesn't hold the work up: it opens meanwhile, and takes parts of later work. A program ends only once no device is still opening, waiting at most 10 seconds, so its end never stops a thread inside a GPU driver, which can leave the program hanging; a short GPU program may end up to one device's opening later. A device still opening after those 10 seconds is left as a listing that doesn't answer is: the program ends at once.
- **Its size pays for moving the data:** the work would take the CPU at least a second, and is at least 100 units for each 32-bit word of an item and its result that crosses to a GPU and back, where a unit is the compiler's estimate of one simple operation (15.2). The results of a split come back to main memory, where those of one device could have stayed, so light work stays on one device. Once each device has done parts of earlier work, its speed is known, and a `map` splits only when its parts would end at least a tenth sooner than the fastest device alone, counting 2 ms for each part's own cost.

How it is cut, and what it gives:

- **One part for each device, in the ranking's order:** the first items go to the best device, the next to the second, and so on. Each part is a run of whole items, as long as each device's speed: at first by kind (a discrete GPU counted as 8 integrated ones), then by how fast each did its parts of earlier work. A device whose part would be under 256 items is left out.
- **The parts run at once**, each in its own device's memory, and their results go back into one list, in the list's order.
- **The results are exactly those of one device, and of the CPU** (15.2): each item is worked out by the same `gpu fn`, on its own. A sum of the results is the CPU's in any split, as a sum is exact in any order (15.5).
- **A panic in a part stops the work** with its message, as on one device. When items fail in several parts, the first part's is reported.
- **A device that fails during its part** (lost, out of memory) is skipped, as above, and its part goes to the next device, or to the CPU.
- A split's results come back to main memory: they don't stay in GPU memory for a later `map` (15.2).
- `KAVACH_PAR_LOG=1` notes each split, with each device's items: `kavach: a map of 4096 items split across GPUs: 0 (2048), 1 (2048)`.
- For tests and comparisons, `KAVACH_GPU_SPLIT=on` splits every `map` that may split, at any size, opening the devices it needs first; `KAVACH_GPU_SPLIT=off` never splits.

**A lost device's memory is gone** ([decision 0172](../../decisions/0172-lists-kept-on-the-gpu.md) keeps lists there, 15.7). A list the CPU has a copy of is sent again, to whichever device works on it next. A list whose items were only there, as a `map` or `gpu.run` left them, can't be read: reading it, or giving it to more GPU work, is a panic naming the loss. So a program keeps the data it makes such lists from, and makes them again, as it makes its screens and textures again (14.24.6):

```kavach
let swarm = start.map(settle)        // only in GPU memory until read
// ... the GPU is lost here ...
print(swarm[0])                      // a panic: the GPU holding this list's items was lost
```

A program that sees `GpuError.Lost` makes such lists again from what the CPU holds, before it reads them: `swarm = start.map(settle)`.

The interpreter runs GPU `map`s on the CPU, so there no list is only on a GPU.

**Devices of one kind are not ranked by memory.** The GPU interface Kavach uses, `wgpu`, doesn't report a device's memory: reading it needs calls of each system's own interface (Vulkan's memory heaps, DirectX's adapter description) that Kavach's safe code can't make. So within a kind the system's order stays, as `system.gpus()` lists it (14.25).

*Not built yet:* a matrix product split across GPUs. Kavach's matrix products run on the CPU for now (14.33).
