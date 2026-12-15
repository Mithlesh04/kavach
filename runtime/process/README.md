# runtime/process/

Other programs, run for `std.process` (spec 14.23) with no shell, as trees that end together ([decision 0105](../../docs/decisions/0105-std-process.md)). The interpreter and native code both use it, by the child's number. It also says what machine the program runs on, for `std.system` (spec 14.25, [decision 0110](../../docs/decisions/0110-std-system.md)), what the person chose for the desktop, for `window.preferences()` (spec 14.22.4), the system's own fonts, for `font.system_ui()` and `font.fixed_width()` (14.31.2), and the machine's time zone and the person's languages and region, for `time.local_zone()` (14.4) and `app.languages()` and `app.region()` (14.30), keeps the screen awake for `app.keep_awake` (14.30), opens a link or file with the system's program, for `app.open` (14.30), shows notifications, for `app.notify` (14.30, [decision 0199](../../docs/decisions/0199-notifications-by-hand.md)), keeps secrets in the system's store, for `app.secret_get`, `secret_set` and `secret_remove` (14.30), and shows tray icons, for `app.tray` (14.30, [decision 0205](../../docs/decisions/0205-tray-icon-by-hand.md)). Its system calls are the only `unsafe` code outside `runtime/native` and one call in `runtime/gpu`; each has a `SAFETY:` comment.

| File | Job |
|---|---|
| `Cargo.toml` | The crate `kavach-runtime-process`, over `windows-sys` and `libc` |
| `src/lib.rs` | Starting a program with its arguments, folder and environment; each child's output read line by line into its inbox, and its end last; `next`, `kill`, `close`, and the program's own peak memory and processor time |
| `src/machine.rs` | What machine the program runs on (spec 14.25, [decision 0110](../../docs/decisions/0110-std-system.md)): each fact by its number, as text or a number |
| `src/machine_linux.rs` | Linux: the facts from `/proc`, with no `unsafe` |
| `src/machine_windows.rs` | Windows: the version and processor from the registry, memory, cores, hostname and uptime from system calls |
| `src/machine_macos.rs` | macOS: the facts from `sysctl` (not yet checked on a Mac) |
| `src/parts.rs` | Every part of the machine (spec 14.25, [decision 0112](../../docs/decisions/0112-every-detail-of-the-machine.md)): each kind as rows of text |
| `src/parts_linux.rs`, `src/parts_linux_more.rs` | Linux: the parts from `/sys`, `/proc` and dpkg's list; volume sizes from `statvfs`, addresses from `getifaddrs` |
| `src/parts_windows.rs`, `src/parts_windows_more.rs`, `src/parts_windows_net.rs` | Windows: the registry, the SMBIOS tables, storage queries, the IP helper, the display configuration, performance counters and SetupAPI |
| `src/registry.rs` | Reading the Windows registry |
| `src/desktop.rs`, `src/desktop_windows.rs` | The desktop's preferences, only read (spec 14.22.4, [decision 0155](../../docs/decisions/0155-desktop-preferences.md)): dark or light, the accent, high contrast, reduced motion, text scale, the caret's blink, the wheel's step and the double click; Windows from the registry, `SystemParametersInfoW` and the caret and double-click calls, Linux from GTK's settings |
| `src/fonts.rs` | The system's interface and fixed-width fonts, only read (spec 14.31.2): Windows' message-box font (`desktop_windows.rs`), Linux's `gtk-font-name` |
| `src/locale.rs`, `src/locale_windows.rs` | The machine's zone and the person's languages and region, only read (spec 14.4, 14.30): `TZ` on every system; Linux and macOS from `/etc/localtime`, `/etc/timezone` and the locale variables; Windows from its zone setting (through `jiff`), `GetUserPreferredUILanguages` and `GetUserDefaultLocaleName` |
| `src/locale_tests.rs` | How `TZ`, the zone files and the locale variables are read, with the variables given, never the machine's |
| `src/open.rs`, `src/open_windows.rs` | Opening a link or file with the system's program (spec 14.30): which targets are handed on (`http`, `https`, `mailto` and paths), tested on every system; `xdg-open` or `open` started as a program on Linux and macOS, `ShellExecuteW` on Windows |
| `src/notify.rs`, `src/notify_windows.rs` | Notifications (spec 14.30): the toast's text and the id Windows knows the program by, tested on every system; on Windows a toast through WinRT called by hand, the id registered under `HKEY_CURRENT_USER` at the first one; Linux (D-Bus) and macOS not built yet |
| `src/keychain.rs`, `src/keychain_windows.rs` | The system's secret store (spec 14.30, [decision 0202](../../docs/decisions/0202-keychain-capability.md)): which services, names and values may be kept, and the arguments Windows gets, tested on every system; Credential Manager's `CredReadW`, `CredWriteW` and `CredDeleteW` on Windows, never called by a test; Linux (the Secret Service, after D-Bus) and macOS not built yet |
| `src/tray.rs`, `src/tray_windows.rs` | Tray icons (spec 14.30, [decision 0205](../../docs/decisions/0205-tray-icon-by-hand.md)): each tray's number and the inbox of its clicks, the pixels, mask and tooltip Windows gets and the messages that are clicks, tested on every system; on Windows `Shell_NotifyIconW` and `CreateIcon`, with one window never shown, on a thread of its own, hearing every tray, never called by a test; Linux (a StatusNotifierItem, after D-Bus) and macOS not built yet |
| `src/plugins.rs` | Plugins' processes from the game's side (spec 8.10, [decision 0219](../../docs/decisions/0219-safe-mod-scripts.md)): `kavach-plugin-host` started beside the program, its lines in and out, a call's time limit, why it ended, and starting it again with its first line |
| `src/plugins_windows.rs` | The plugin host started on Windows: an AppContainer with no capabilities, no console, `win32k` off, no code made while running, no children, in a job object (one process, memory, one core's share, no UI), pipes only it inherits, each call with a `SAFETY:` comment; hosts make the AppContainer one at a time, in a turn kept by a lock file in `%LOCALAPPDATA%\Kavach` (tests in `src/plugins_windows/tests.rs`) |
| `src/sandbox.rs`, `src/sandbox_linux.rs`, `src/sandbox_windows.rs` | The sandbox the plugin host locks itself into: on Linux rlimits, `no_new_privs`, Landlock and a seccomp-bpf filter written by hand; on Windows a check that it runs in an AppContainer; each call with a `SAFETY:` comment; macOS later |
| `src/parts_linux_procs.rs`, `src/parts_windows_procs.rs` | Programs running, the ports they hold, the user and the accounts |
| `src/awake.rs` | Keeping the screen awake (spec 14.30): on Windows `SetThreadExecutionState`, from one thread of its own; nothing yet on Linux and macOS |
| `src/acts.rs`, `src/acts_unix.rs`, `src/acts_windows.rs` | What changes the machine: ending programs, freeing ports, adding and removing users, locking the session |
| `src/acts_tests.rs` | Those changes, tested so this machine never changes (see below) |
| `src/smbios.rs` | The SMBIOS tables: memory modules and ids |
| `src/windows.rs` | Windows: the program starts suspended and joins a job object that ends everything in it; the job's processor time and peak committed memory |
| `src/unix.rs` | Linux and macOS: a process group ended with `killpg` until its first program is reaped; on Linux that is when the tree is dropped, after `close`, with the end, processor time and largest resident set taken earlier from `waitid` without reaping; on macOS `wait4` reaps at the end |
| `src/reaped.rs` | The lock that keeps `killpg` from reaching a group once its first program is reaped: its id may be a stranger's then |
| `src/tests.rs` | Output and errors as lines, the folder and environment, killing a tree, a missing program or folder, the end coming again; the machine's facts |

## Testing what changes the machine

`src/acts_tests.rs` ends only programs it started, and checks that adding and removing users is refused without the rights; it never locks the session. A real user is added and removed only where `KAVACH_ISOLATED=1` says the machine is a throwaway container run as root. On Windows with Docker Desktop, after building the Linux tests in WSL (`cargo test -p kavach-runtime-process --no-run`):

```
docker run --rm --network none -e KAVACH_ISOLATED=1 -v "<linux target>/debug/deps:/t:ro" ubuntu:24.04 /t/kavach_runtime_process-<hash> acts_tests --test-threads=1
```

The container has no network and is removed when the tests end. Windows has no such container on Windows 11 Home, so adding a Windows user is not yet tested with the rights (spec 14.25).
