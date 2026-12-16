# 14.25 std.system

What machine the program runs on: its system, processor, memory and GPUs. A program uses it to size its work (how many threads, how big a batch, whether a GPU pays off), to write a bug report or a benchmark's header, and to record where a run happened ([decision 0110](../../decisions/0110-std-system.md)).

The basics are free to read, like the clock (8.1): the system's name and version, the architecture and the number of cores. They identify no one. The rest needs the `System` capability, since together they can tell one machine from another: `kavach audit` lists it, and an agent gets it only when a person approves (8.3).

```kavach
use std.system

fn threads() -> Int {
    system.cores().logical
}

fn header() -> String uses System {
    const os = system.os()
    const cpu = system.cpu()
    const memory = system.memory()
    `{os.name} {os.version} on {system.arch()}, {cpu.model}, {memory.total / 1_000_000_000} GB`
}
```

| Function | Gives | Needs |
|---|---|---|
| `system.os() -> Os` | `Os(name:, version:)`: `"windows"`, `"linux"`, `"macos"` or another system's name, and its version as the system writes it (`"10.0.26300"`, `"6.6.87"`) | nothing |
| `system.arch() -> String` | The processor's architecture: `"x86_64"`, `"aarch64"` or another | nothing |
| `system.cores() -> Cores` | `Cores(logical:, physical:)`: how many threads can run at once for this program, and the processor cores behind them; `physical` is `logical` where the system doesn't say, and never more than `logical`, so under a container's CPU limit both count what the program may use | nothing |
| `system.memory() -> Memory` | `Memory(total:, available:)` in bytes: the machine's memory, and how much a program could still take without the system swapping, never more than `total` | `System` |
| `system.cpu() -> Cpu` | `Cpu(model:, vendor:, mhz:)`: the processor's name (`"Intel(R) Core(TM) i7-13700HX"`), its maker (`"GenuineIntel"`, `"AuthenticAMD"`, `"Apple"`) and its rated speed; `""` and 0 where the system doesn't say | `System` |
| `system.gpus() -> [GpuInfo]` | Each GPU the program could use, discrete ones first, then integrated, the rest last, numbered from 0 in this order (15.6): `GpuInfo(name:, vendor:, kind:, backend:)`, `kind` a `GpuKind` (`Discrete`, `Integrated`, `Virtual`, `Other`, or `Software` for one that draws on the processor), `backend` the API it is reached through (`"vulkan"`, `"dx12"`, `"metal"`, `"gl"`). Listing them opens no GPU | `System` |
| `system.hostname() -> String` | The machine's name on its network | `System` |
| `system.uptime() -> Duration` | How long since the machine started (14.4) | `System` |

- Nothing here fails: what a system doesn't say comes back as `""` or 0.
- `system.gpus()` gives no memory size: the GPU interfaces Kavach uses don't report it.
- The GPUs are listed once, at the first call or the first GPU work, so a device's number stays the same while the program runs. A GPU reached through several interfaces is listed once, through the first; two GPUs of the same model are two devices.
- For tests, `KAVACH_FAKE_GPUS` replaces the machine's GPUs in `system.gpus()` with a list of its own, ranked the same way: `KAVACH_FAKE_GPUS="AMD Radeon RX 7900:0x1002:discrete:vulkan;Intel UHD 770:0x8086:integrated:dx12"` lists those two, AMD's first. Each entry is `name:vendor:kind:backend`, the vendor a PCI vendor ID. Choosing among them (15.6) works as with real GPUs: the work goes to the machine's GPU of the same name, and an entry the machine has no GPU for is skipped as a device that fails, so its work goes to the next device, or to the CPU. So `"AMD Radeon RX 7900:0x1002:discrete:vulkan;Microsoft Basic Render Driver:0x1414:software:dx12"` tests choosing between two devices on a Windows machine with no AMD GPU.
- The program's own processor time is `process.cpu_ms()` (14.23), beside `process.peak_bytes()`.

## Every part of the machine

Each part an engineer may need, read without admin rights where the system allows ([decision 0112](../../decisions/0112-every-detail-of-the-machine.md)). What a system doesn't give is `""`, 0 or an empty list, never an error; the last column says where each comes from.

```kavach
fn report() uses System {
    for v in system.volumes() {
        print(`{v.path}: {v.available / 1_000_000_000} of {v.total / 1_000_000_000} GB free{if v.removable { ", removable" } else { "" }}`)
    }
    if let b = system.battery() {
        print(`battery {b.percent}%, {if b.charging { "charging" } else { "on battery" }}`)
    }
    for d in system.devices().filter(d => d.kind == "bluetooth") {
        print(`{d.name} ({d.maker})`)
    }
}
```

| Function | Gives | Where |
|---|---|---|
| `system.board() -> Board` | `Board(maker:, product:, version:)`: the motherboard | Windows, Linux |
| `system.bios() -> Bios` | `Bios(maker:, version:, date:)`: the firmware | Windows, Linux |
| `system.model() -> MachineModel` | `MachineModel(maker:, product:, family:)`: the machine itself (a laptop's name, a server's model) | Windows, Linux, macOS (`product` only) |
| `system.memory_modules() -> [MemoryModule]` | Each memory slot: `MemoryModule(slot:, size:, kind:, mhz:, maker:, part:)`; an empty slot has `size` 0. `kind` is `"DDR4"`, `"DDR5"` or another | Windows; Linux for root |
| `system.disks() -> [Disk]` | Each physical drive: `Disk(name:, model:, size:, kind:, removable:)`, `kind` a `DiskKind` (`Ssd`, `Hdd`, `Usb`, `Other`) | Windows, Linux |
| `system.volumes() -> [Volume]` | Each mounted volume: `Volume(path:, label:, file_system:, total:, available:, removable:)`, sizes in bytes; a pen drive is a removable volume | Windows, Linux, macOS |
| `system.network() -> [Adapter]` | Each network adapter: `Adapter(name:, description:, kind:, connected:, mbps:, addresses:)`, `kind` an `AdapterKind` (`Ethernet`, `WiFi`, `Bluetooth`, `Loopback`, `Other`), `addresses` its IP addresses | Windows, Linux |
| `system.displays() -> [Screen]` | Each display connected: `Screen(name:, width:, height:, hz:, connection:)`, `connection` the port it uses: `"HDMI"`, `"DisplayPort"`, `"internal"`, `"VGA"`, `"DVI"` or `""` | Windows, Linux |
| `system.battery() -> Battery?` | `Battery(percent:, charging:, on_power:, minutes_left:)`, or `none` with no battery; `minutes_left` is -1 while charging or not known | Windows, Linux, macOS |
| `system.sensors() -> [Sensor]` | Each sensor: `Sensor(name:, kind:, value:)`, `kind` a `SensorKind` (`Temperature` in °C, `Fan` in RPM, `Voltage` in volts, `Power` in watts) | Linux; Windows temperatures |
| `system.devices() -> [Device]` | Every device the system knows: `Device(kind:, name:, maker:, driver:, driver_version:, connected:)`, `kind` one of `"bluetooth"`, `"network"`, `"audio"`, `"display"`, `"gpu"`, `"keyboard"`, `"mouse"`, `"storage"`, `"usb"`, `"camera"`, `"printer"`, `"processor"`, `"other"` | Windows, Linux |
| `system.drivers() -> [Driver]` | The drivers loaded: `Driver(name:, version:)` | Windows, Linux |
| `system.apps() -> [App]` | The applications installed: `App(name:, version:, maker:)`. Needs `System.critical.read` | Windows, Linux (packages) |
| `system.ids() -> Ids` | `Ids(system_uuid:, board_serial:, macs:)`: what names this exact machine. Needs `System.critical.read` | Windows; Linux for root |

- Every function here needs `System`, except `apps` and `ids`, which need `System.critical.read` (8.1). `uses System` doesn't cover `System.critical` or its parts, `System.critical.read` and `System.critical.write`: they are written by name, `kavach audit` lists them apart, and an agent gets one only with a person's approval (8.3).
- The lists are in the system's order. Each call reads the machine again: a pen drive plugged in shows in the next call.

## Programs, ports and users

The programs running, the network ports they hold, and the system's users, for the engineers who look after a machine ([decision 0112](../../decisions/0112-every-detail-of-the-machine.md)). Changing any of them needs `System.critical.write`, and the system's own permission too: a program not run as an administrator, or as root, can end only its own user's programs and can't add or remove users. A change refused fails with `SystemError.Denied`.

```kavach
fn free_8080() ! SystemError uses System.critical.read, System.critical.write, Console {
    for p in system.ports().filter(p => p.port == 8080 and p.state == "listen") {
        print(`8080 is held by {p.program} ({p.pid})`)
    }
    const ended = try system.free_port(8080)
    print(`ended {ended.len()} programs`)
}
```

| Function | Gives | Needs |
|---|---|---|
| `system.running() -> [RunningApp]` | Each program running: `RunningApp(pid:, name:, path:, memory:)`, `memory` its resident bytes; `path` is `""` where the system doesn't show it | `System.critical.read` |
| `system.ports() -> [PortUse]` | Each port in use: `PortUse(protocol:, address:, port:, state:, pid:, program:)`, `protocol` `"tcp"` or `"udp"`, `state` `"listen"`, `"established"` or another (`""` for UDP) | `System.critical.read` |
| `system.terminate(pid, force: false) ! SystemError` | Ends program `pid`: asked to stop (`SIGTERM`), or, with `force`, stopped at once (`SIGKILL`); Windows always stops it at once. A pid no program has, or one not above 0, is `NotFound(what: "program 4242")` | `System.critical.write` |
| `system.free_port(port, force: false) -> [Int] ! SystemError` | Ends every program listening on `port`, and gives their pids. A port held by a program this user can't see (another user's, shown in `ports()` with pid 0) is `Denied`; a port nobody holds gives `[]` | `System.critical.write` |
| `system.user() -> User` | The user this program runs as: `User(name:, home:, admin:)`, `admin` whether it runs with administrator or root rights now | `System` |
| `system.users() -> [Account]` | Every account a person logs in with: `Account(name:, full_name:, admin:)` | `System.critical.read` |
| `system.add_user(name, password, admin: false) ! SystemError` | Makes a user account; `password` may be a secret (8.7) | `System.critical.write` |
| `system.remove_user(name) ! SystemError` | Deletes a user account and its home folder | `System.critical.write` |
| `system.lock() ! SystemError` | Locks the session, so another user can log in | `System.critical.write` |
| `net.free_port() -> Int ! NetError` | A TCP port nothing listens on now, chosen by the system; it fails when the system gives none, as with every port in use | `Net` |
| `net.is_free(port) -> Bool` | Whether this program could listen on `port` now. `port` is 1 to 65535 (a `require`) | `Net` |

- `SystemError` is `NotFound(what:)`, `Denied(reason:)` or `Failed(reason:)`.
- `add_user` fails with `Failed` before changing anything when the password holds a line break or a NUL character: the system's tools read them as the end of the line, so such a password could set another account's.
- A new user's name is 1 to 20 characters: ASCII letters, digits, `_`, `-` and `.`, the first a letter or `_`. Every system takes such a name (20 is Windows' limit), so a program that makes users works the same everywhere. Any other name fails with `Failed` before anything changes:

  ```kavach
  try system.add_user("web-01", pw)        // a name every system takes
  try system.add_user("Web Team", pw)      // fails with Failed: a space
  try system.add_user("2nd", pw)           // fails with Failed: starts with a digit
  ```
- A port found free can be taken by another program before this one listens on it: a server that can should listen on port 0 and read the port it got (14.10).
- Their tests change the machine, so they run only in a throwaway container: the tests in the repository check what is refused without the rights.

## Events

A program can hear what changes on the machine while it runs: a device plugged in or taken out, a volume mounted or unmounted, the power source or the battery's level changing, the machine going to sleep or waking, and the session ending ([decision 0112](../../decisions/0112-every-detail-of-the-machine.md), its stage 2). `system.events(send)` puts each change into `send`, the sending end of a channel (9.4), as it happens. It runs until its task is cancelled, so a program spawns it and takes the events from the other end:

```kavach
use std.system

fn watch() uses System, Console {
    const (send, events) = Channel<SystemEvent>(capacity: 16)
    spawn system.events(send)
    for e in events {
        match e {
            SystemEvent.VolumeMounted(path) => print(`{path} is ready`),
            SystemEvent.OnBattery => print("on battery: saving the work"),
            SystemEvent.BatteryLevel(percent) => print(`battery {percent}%`),
            SystemEvent.EndingSession(_) => print("the session ends: saving the work"),
            _ => {}
        }
    }
}
```

| Function | Does | Needs |
|---|---|---|
| `system.events(send: Sender<SystemEvent>) ! SystemError` | Puts each change on the machine into `send`, in the order the system tells them, until its task is cancelled. Where this system's events aren't available, it closes `send` and fails with `Failed`, so a loop over the channel ends | `System` |

| `SystemEvent` | Means |
|---|---|
| `DeviceAdded(id:)`, `DeviceRemoved(id:)` | A device was plugged in or taken out. `id` is the system's own name for it: the device instance on Windows (`USB\VID_0781&PID_5567\4C530001`), its path in `/sys` on Linux (`/devices/pci0000:00/0000:00:14.0/usb1/1-2`) |
| `VolumeMounted(path:)`, `VolumeUnmounted(path:)` | A volume came or went, its `path` as `system.volumes()` gives it (`E:\`, `/media/anna/PEN`) |
| `OnBattery`, `PluggedIn` | The machine now runs on its battery, or on mains power |
| `BatteryLevel(percent:)` | The battery's charge changed: 0 to 100 |
| `Sleeping` | The machine is going to sleep or hibernating. A program has about two seconds to save its work before it stops |
| `Woke` | The machine woke from sleep or hibernation. Time went by: timers, connections and the clock may need a fresh look |
| `EndingSession(logoff:)` | The session is ending: the user logs off (`logoff` is `true`), or the machine shuts down or restarts (`false`). Save the work now: the program may be ended soon after |

- Only changes are events. How the machine is when listening starts is not one: read it with `system.volumes()` and `system.battery()` first.
- One thing plugged in can be several events: a pen drive is a USB device, then a disk, then a volume. The same event twice in a row is given once, as Windows tells each of a device's interfaces apart.
- The devices told: on Windows every device that has an interface; on Linux USB devices and disks.
- `Sleeping`, `Woke` and `EndingSession` are told on Windows. On Linux they wait for D-Bus (logind's `PrepareForSleep` and `PrepareForShutdown`): until then a program on Linux doesn't get them.
- `EndingSession` comes when Windows first asks whether the session may end, as the program may be ended soon after Windows says it is ending (accepted as built by a maintainer, 2026-12-09). Listening never stops the session from ending. If another program stops it, the session goes on, and nothing more is told; a later try is told again. When Windows closes the program to update it, `logoff` is `false`.
- Each `Sleeping`, `Woke` and `EndingSession` is told as it comes, even right after the same one.
- No event is lost: while `send` is full, `put` waits (9.4), and the changes wait in order.
- Listening changes nothing on the machine. On Windows it opens a window that is never shown, as Windows tells device, power and session changes only to windows. On Linux it reads the kernel's device messages (netlink), the mounts (`/proc/self/mounts`), and the battery when a power supply changes, or every 30 seconds.
- Windows and Linux; on macOS `system.events` fails with `Failed` for now.
- In a generated test (11.5), and in a `test` block that says `with System = fake` (11.8), nothing changes: `system.events` closes `send` at once and returns. A `test` block chooses its events with `with System = fake(events: [...])`, a list of `SystemEvent`s: they come in order, then `send` is closed and `system.events` returns. The rest of `std.system` reads the real machine all the same.

```kavach
test "a pen drive is noticed" uses System with System = fake(events: [SystemEvent.VolumeMounted(path: "E:\\")]) {
    const (send, events) = Channel<SystemEvent>(capacity: 4)
    spawn system.events(send)
    assert events.take() == Taken.Item(value: SystemEvent.VolumeMounted(path: "E:\\"))
    assert events.take() == Taken.Closed
}
```

## Open questions

- Running a program as another user (`process.start` with a user and password), and switching the logged-in user without locking first.
- Events (see Events above): on macOS (IOKit and the disk arbitration framework); a device's name and kind in its event, beside its `id`; on Linux, the devices other than USB devices and disks, and sleep, waking and the session ending (with D-Bus).
- Holding the session's end until the program says its work is saved (Windows' `ShutdownBlockReasonCreate`), and on Windows machines with Modern Standby, whether `Sleeping` and `Woke` come for every sleep (not yet checked).
- Stage 3: controls, behind `System.critical.write`: volume and the default speaker, brightness, Wi-Fi and Bluetooth on or off, ejecting a drive, sleep and shutdown.
- The Wi-Fi networks in range, and each USB port with what is plugged into it.
- macOS through IOKit: disks, displays, devices and sensors.
- Each GPU's memory, and the memory a GPU has free.
- Changes while the program runs: memory available now, the processor's current speed, its temperature.
- A new user's name (chosen 2026-11-22, for a maintainer's review): the characters every system takes, at most 20 of them, rather than whatever this system's own tools take. `remove_user` takes any name, as old accounts may have others, except one holding a NUL character, which fails with `Failed` before any system call (a NUL would cut the name short).
