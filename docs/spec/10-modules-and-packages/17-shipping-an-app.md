# 10.17 Shipping an app

A program people start from their desktop needs more than an executable. The system shows its name, version, company and icon, and on Linux and macOS a menu entry or an app folder puts it where people find it. `kavach build` writes all of them from `kavach.toml` ([decision 0156](../../decisions/0156-app-bundles-and-version-information.md)):

```toml
[package]
name = "notes"
version = "1.2.0"
description = "Write and find notes"

[build]
icon = "assets/icon.png"        # 10.5
console = false                 # 10.5
display_name = "Notes"
company = "Example Ltd"
copyright = "Copyright 2026 Example Ltd"
categories = ["Office", "Utility"]
identifier = "com.example.notes"
```

| Setting | What it is | Default |
|---|---|---|
| `[package] description` | One line saying what the program does | none |
| `[build] display_name` | The name people see: in Explorer, a menu, the Applications folder | the package's `name` |
| `[build] company` | Who makes it | none |
| `[build] copyright` | The copyright line | none |
| `[build] categories` | Where a Linux menu lists it: names from the freedesktop menu list, such as `Game`, `Office`, `Utility`, `Development`, `Graphics` | none |
| `[build] identifier` | The macOS bundle identifier, written as a reversed domain | `local.<name>` |
| `[build] url_schemes` | The schemes of the links the app opens ([below](#links-and-files-the-app-opens)) | none |
| `[build] file_types` | The kinds of file the app opens ([below](#links-and-files-the-app-opens)) | none |

A program built from one file (10.9) has no `kavach.toml`: its name, and so its display name, is the file's name.

The settings, and `[build] icon` (10.5), are checked by every command that reads the project (`check`, `run`, `test` and `build`), on every system, so a project that builds on one system builds on the others, and a mistake shows before the first build:

- `display_name` isn't empty and holds no `/`, `\` or control character, as it names a folder on macOS.
- Each of `categories` is letters, digits, `-` and `_`.
- `identifier` is letters, digits, `-` and `.`, and doesn't start or end with `.`.
- Each number of `version` is at most 65535, which is what Windows keeps (below).
- `url_schemes` and `file_types` follow the rules of [their section](#links-and-files-the-app-opens).

A setting that breaks one of these is an error that names it, and nothing is built or run.

## Version information on Windows

Every executable `kavach build` writes on Windows carries version information. Explorer shows it under Properties, Details, and Task Manager names the program by its description:

| Explorer shows | From |
|---|---|
| File description | `description`, or `display_name` when there is none |
| Product name | `display_name` |
| File version, product version | `version` |
| Company | `company` |
| Copyright | `copyright` |
| Original file name, internal name | the executable's file name |

- A field whose setting has no value is left out.
- Windows also keeps a version as four numbers. They are the leading numbers of `version`, split by `.`: `1.2.0-beta` is 1.2.0.0, and the text `1.2.0-beta` is shown as it is. A version with no leading number, or none at all, is 0.0.0.0.
- Kavach writes the version information in the same resource file as the icon and the manifest (10.5), so no Windows SDK is needed.

## Bundles: `kavach build --bundle`

`kavach build --bundle` writes the program as an app for the system it is built on. Everything goes in one folder: the current folder for one file, `.kavach/bundle/` for a project, or the folder `-o` names.

| System | The folder holds |
|---|---|
| Linux | `notes` (the program), `notes.desktop`, `notes.png` (the icon) and, with file types, `notes.xml` (below) |
| macOS | `Notes.app`: `Contents/MacOS/notes` (the program), `Contents/Info.plist` and `Contents/Resources/notes.icns` (the icon) |
| Windows | `notes.exe`: its icon and version information are inside it |

```
$ kavach build --bundle
built .kavach/bundle/Notes.app
```

- File names come from the package's `name`; the macOS app folder is named after `display_name`.
- Without `[build] icon`, there is no icon file, and nothing names one.
- A bundle is for the system it is built on, because the program inside it is: `kavach build` makes executables only for the system it runs on. A Linux or macOS bundle is built on Linux or macOS.
- `--compress` (10.5) packs the program inside the bundle.

### Linux: a `.desktop` file

The desktop's menus list programs from `.desktop` files. For the settings above, `notes.desktop` is:

```
[Desktop Entry]
Type=Application
Name=Notes
Comment=Write and find notes
Exec=notes
Icon=notes
Terminal=false
Categories=Office;Utility;
```

- `Comment`, `Icon` and `Categories` are left out when there is no description, icon or category.
- `Terminal` is `true` unless `console = false` (10.5): a console program opens in a terminal.
- `Exec` and `Icon` name the program and the icon without a folder, as the desktop looks for them where they are installed. To install the app for one user, copy `notes` to a folder on `PATH` (such as `~/.local/bin`), `notes.desktop` to `~/.local/share/applications`, and `notes.png` to `~/.local/share/icons`.
- Text is written with the escapes a `.desktop` file uses (`\n` for a new line, `\\` for `\`), and a program name with a space or a quote is put in quotes in `Exec`.

### macOS: an `.app` folder

macOS shows a folder whose name ends in `.app` as one app. Its `Info.plist` says what the app is:

| Key | From |
|---|---|
| `CFBundleName`, `CFBundleDisplayName` | `display_name` |
| `CFBundleExecutable` | the package's `name` |
| `CFBundleIdentifier` | `identifier` |
| `CFBundleShortVersionString`, `CFBundleVersion` | the first three numbers of `version`: `1.2.0`; left out with no version |
| `NSHumanReadableCopyright` | `copyright`, left out when there is none |
| `CFBundleIconFile` | `notes.icns`, with an icon |
| `CFBundlePackageType`, `CFBundleInfoDictionaryVersion`, `NSHighResolutionCapable` | always `APPL`, `6.0` and true |
| `CFBundleURLTypes`, `CFBundleDocumentTypes` | `url_schemes` and `file_types` ([below](#links-and-files-the-app-opens)), left out when there are none |

- macOS takes an app's icon from an `.icns` file. Kavach writes one that holds the PNG as it is, so for a macOS bundle the icon must be square, with a side of 16, 32, 64, 128 or 256 pixels. Another size is an error when the macOS bundle is built.
- The default identifier, `local.notes`, can't clash with a real company's, as no one owns the domain `local`. Set your own before you ship.
- Kavach doesn't sign the app. macOS asks people to confirm before they first open an app that isn't signed.

## Exploit mitigations

Every program and library `kavach build` writes is linked with the system's cheap defenses against exploits, with no setting to turn them off ([decision 0194](../../decisions/0194-exploit-mitigations-on-by-default.md)). They cost no measurable speed and almost no size, and a program shipped without them is easier to attack through a bug in C code it calls.

| Defense | What it does | Windows | Linux |
|---|---|---|---|
| ASLR | The program loads at a new address each run, so an attacker can't know where its code is | `/DYNAMICBASE`, `/HIGHENTROPYVA` | a position-independent executable (`-pie`) |
| DEP | Memory holding data, the stack included, can't run as code | `/NXCOMPAT` | `-z noexecstack` |
| Full RELRO | The table of library addresses is filled at start, then made read-only | (not needed: Windows binds at load) | `-z relro -z now` |

```
$ kavach build hello.kav
built hello
$ readelf -h -d hello | grep -E 'Type|FLAGS'
  Type:                              DYN (Position-Independent Executable file)
 0x000000000000001e (FLAGS)              BIND_NOW
 0x000000006ffffffb (FLAGS_1)            Flags: NOW PIE
```

- Both backends make code that can load at any address: on Linux, Cranelift's and LLVM's objects are position-independent; on Windows, an executable is moved through its table of relocations, which `/DYNAMICBASE` keeps.
- A library (`kavach build --lib`, 10.10) gets the same, except `-pie`: a shared library is position-independent already.
- On macOS, the system's linker already makes every program position-independent, with a stack that can't run as code; Kavach adds nothing there. macOS has no RELRO.
- A C library a package links (10.7) must be built position-independent on Linux, as the system's own libraries are. One that isn't is a link error that names it (for a maintainer's review).
- Not yet: Control Flow Guard on Windows and CET (shadow stacks) on x86-64, which each need a probe first, and signing (Open questions of [10](README.md#open-questions)).

## Links and files the app opens

An app can say which links and which kinds of file it opens. The desktop then starts it when someone clicks a `notes:` link or opens a `.note` file, and gives it the link, or the file's path, as an argument. The program reads it with `cli.args()` (14.6), as any other argument:

```toml
[build]
identifier = "com.example.notes"
url_schemes = ["notes"]
file_types = [{ name = "Notes document", extensions = ["note"] }]
```

```kavach
use std.cli

fn main() uses Env, Console {
    for arg in cli.args() {
        print(`opening {arg}`)    // notes://today, or /home/anna/plan.note
    }
}
```

| Setting | What it is | Default |
|---|---|---|
| `url_schemes` | The schemes of the links the app opens: `notes` for `notes:today` and `notes://open/42` | `[]` |
| `file_types` | The kinds of file the app opens. Each has a `name` people see and its `extensions` without the dot, as a dialog's `Filter` has (14.30) | `[]` |

They are checked with the other settings, on every system:

- A scheme is a lowercase letter, then lowercase letters, digits, `+`, `-` and `.`, as a URL's scheme is. Systems compare schemes without case, so each is written one way: in lowercase (for a maintainer's review).
- A file type's `name` is not empty and holds no control character, and the type has at least one extension.
- An extension is letters, digits, `-`, `_` and `.`, and doesn't start or end with `.`: `note`, `tar.gz`. An extension is in at most one file type.

Each system is told in its own way:

| System | How |
|---|---|
| Linux | `notes.desktop` lists them in `MimeType`, and `notes.xml` says which files have each file type |
| macOS | `Info.plist` lists them in `CFBundleURLTypes` and `CFBundleDocumentTypes` |
| Windows | Nothing yet: Windows keeps them in the registry, which an installer writes, and Kavach has no installer yet (Open questions of [10](README.md#open-questions)). The settings are still checked |

### On Linux

For the settings above, `notes.desktop` gains a `MimeType` line, and `Exec` says where the link or file goes:

```
Exec=notes %u
MimeType=x-scheme-handler/notes;application/x-com.example.notes-note;
```

- The scheme `notes` is the type `x-scheme-handler/notes`.
- Each file type is a new type of the app's own, `application/x-<identifier>-<extension>`, named after its first extension (for a maintainer's review). `notes.xml` tells the system which files have it, by their extensions, with one `<glob>` line for each extension:

```xml
<?xml version="1.0" encoding="UTF-8"?>
<mime-info xmlns="http://www.freedesktop.org/standards/shared-mime-info">
  <mime-type type="application/x-com.example.notes-note">
    <comment>Notes document</comment>
    <glob pattern="*.note"/>
  </mime-type>
</mime-info>
```

- `Exec` ends in `%u` when the app opens links, and in `%f` when it opens only files. The desktop puts one link or file there, and starts the program once for each (for a maintainer's review). With `%u`, a desktop may give a file as a `file:` URL (`file:///home/anna/plan.note`) instead of its path, so an app that opens both reads both.
- To install the types with the app, also copy `notes.xml` to `~/.local/share/mime/packages`, then run `update-mime-database ~/.local/share/mime` and `update-desktop-database ~/.local/share/applications`.
- A file type is a new type, so an extension the system already has a type for, such as `png`, keeps the system's type, and the app isn't offered for those files (for a maintainer's review; Open questions of [10](README.md#open-questions)).

### On macOS

| Key of `Info.plist` | Holds |
|---|---|
| `CFBundleURLTypes` | One URL type: `CFBundleURLName` is `identifier`, and `CFBundleURLSchemes` lists `url_schemes` |
| `CFBundleDocumentTypes` | One document type for each file type: `CFBundleTypeName` is its `name`, `CFBundleTypeExtensions` lists its extensions, and `CFBundleTypeRole` is `Editor`, as the app opens and changes such files (for a maintainer's review) |

- Not yet: macOS gives an app a link or a file it opens as an event, not as an argument. Kavach doesn't read that event yet, so the app starts without it (Open questions of [10](README.md#open-questions)).

## Building for Linux

`kavach build` makes a program for the system it runs on (above), so a Linux program is built on Linux. From Windows or macOS, build it in a Linux container (Docker or Podman), in a virtual machine, or in WSL on Windows. The build needs Kavach and a C linker there (`cc`, from `build-essential` on Debian and Ubuntu):

```
$ docker run --rm -v "$PWD:/app" -w /app <a Linux image with Kavach and cc> kavach build --bundle
built .kavach/bundle/notes
```

- **The program needs only the C library.** It links the C library's own parts (`libc`, `libm`, `libgcc_s`, and on systems older than glibc 2.34 `libpthread` and `libdl`), which every Linux system with glibc has. What windows, drawing, sound and gamepads need is loaded the first time the program uses it: X11 or Wayland for windows (14.22), Vulkan and its driver for the GPU (14.24), ALSA for sound (14.27, [decision 0151](../../decisions/0151-alsa-loaded-on-first-use.md)), and the system's device files for gamepads (14.26). So the same file starts on a server with none of them, and a missing one is that module's `Unavailable` error, not a program that fails to start.
- **Build on the oldest Linux it should run on.** A program runs on a system whose C library (glibc) is as new as the one it was built with, or newer. An image of an older release (such as Debian 12) builds a program that runs on more systems (for a maintainer's review).
- **Checked in a container.** Kavach's own tests open a window under Xvfb, draw 60 frames on Mesa's software Vulkan (lavapipe), play a sound into ALSA's null device and start watching gamepads, interpreted, with `run --native` and as a built program (`tools/cli/tests/linux_screen.rs`). Not checked: real gamepads on Linux and a Steam Deck, which need the hardware.
- Not yet: `kavach build --target` to build a Linux program on Windows or macOS (Open questions of [10](README.md#open-questions)).

## What a built program needs

An executable from `kavach build` holds the program and Kavach's run time, so a person who runs it needs no Kavach, no Rust and no C compiler. It needs only libraries the system already has (to-do step 7 item 2, ask 36).

| | Windows | Linux |
|---|---|---|
| Processor | x86-64 | x86-64 |
| Lowest system | Windows 10 | glibc 2.34 when built on Ubuntu 22.04: the version of the machine that built the program, or a little older (below) |
| Libraries it is linked with | only Windows' own DLLs | `libc.so.6`, `libm.so.6`, `libgcc_s.so.1` and the loader `ld-linux-x86-64.so.2`, which every system with glibc has |
| Libraries a window program also opens | Windows' own DLLs, and the GPU driver's | X11 or Wayland, Vulkan or OpenGL, and the others in the table below, each only when it is used |

### Windows

The Windows numbers were read with `dumpbin` from programs Kavach built on 2026-12-09 (Kavach at commit `15541468`), on Windows 11.

- **No Visual C++ redistributable.** The start-up code of the C run time and `vcruntime` are linked into the program, so it doesn't need `VCRUNTIME140.dll`, which a fresh Windows may lack. The Universal C Run Time (`api-ms-win-crt-*.dll`) stays a DLL: it is part of every Windows from 10 on.
- **Windows 10 or newer.** The program calls functions older Windows lack, `WaitOnAddress`, `ProcessPrng` and `CreateWaitableTimerExW` among them, and its manifest (10.5) names Windows 10. The executable's header says 6.00 (Windows Vista), but that is only the linker's default: Windows 7, 8 and 8.1 aren't supported (accepted by a maintainer, 2026-12-09).
- **The DLLs it imports** (`dumpbin /dependents`) all come with Windows. A program imports only what it calls. Every program imports `kernel32.dll`, `ntdll.dll`, `bcryptprimitives.dll`, `api-ms-win-core-synch-l1-2-0.dll` and the Universal C Run Time; a program that uses more imports more:

| A program that… | Also imports |
|---|---|
| prints and ends | nothing more |
| connects over the network (14.10) | `ws2_32.dll`, `mswsock.dll`, `bcrypt.dll`, `crypt32.dll`, `advapi32.dll` |
| shows a window and draws its own pixels (14.22.5) | `user32.dll`, `gdi32.dll`, `imm32.dll`, `uxtheme.dll`, `dwmapi.dll`, `ole32.dll`, `oleaut32.dll`, `combase.dll`, `shell32.dll`, `advapi32.dll`, and `uiautomationcore.dll` for screen readers (14.22.8) |
| draws with the GPU (14.24) | the above, and `dxgi.dll`, `opengl32.dll`, `setupapi.dll`, `psapi.dll`, `pdh.dll`, `netapi32.dll`, `iphlpapi.dll`, `api-ms-win-core-winrt-l1-1-0.dll` |
| plays sound (14.27) | `ole32.dll`, `oleaut32.dll`, `combase.dll`, `mmdevapi.dll`, `api-ms-win-core-winrt-error-l1-1-0.dll` |
| reads game controllers (14.26) | `user32.dll`, `gdi32.dll`, `ole32.dll`, `oleaut32.dll`, `shell32.dll`, `advapi32.dll`, `winmm.dll`, `cfgmgr32.dll`, and two more C run time DLLs |
| opens a file dialog (14.30) | the same as a program that draws with the GPU |

- **What a program that draws loads as it runs.** Drawing loads Direct3D 12 (`d3d12.dll`, `d3d12core.dll`, and `d3dcompiler_47.dll` for its shaders), Vulkan (`vulkan-1.dll`) and the GPU driver's own DLLs when it starts. All of them come with Windows 10, apart from Vulkan and the driver's DLLs, which come with the GPU's driver. With no usable GPU, drawing falls back to WARP, Windows' own software GPU (`d3d10warp.dll`, 14.24.2). A `dxcompiler.dll` the program finds beside it or on `PATH` is used instead of `d3dcompiler_47.dll`; it is never needed. This list was read from a running program on Windows 11 with an NVIDIA and an Intel GPU, not yet on a fresh Windows.

### Linux

The Linux numbers were read on 2026-12-09 from programs Kavach built on Ubuntu 22.04 (glibc 2.35), and run in Docker images of other systems.

- **Its libraries** (`readelf -d`) are the same for every program: `libc.so.6`, `libm.so.6`, `libgcc_s.so.1` and the loader `ld-linux-x86-64.so.2`. Nothing else is linked, whatever the program uses.
- **glibc.** A Linux program needs the GNU C library, at least the newest `GLIBC_` version among its symbols (`objdump -T`). That depends on the glibc of the machine `kavach build` runs on, not on the program. Built on Ubuntu 22.04 (glibc 2.35), a program needs glibc 2.34 or newer: `pthread_create`, `dlsym` and `__libc_start_main` carry 2.34, the version that moved the thread library into the C library.
- **Checked on other systems.** The program built on Ubuntu 22.04 runs on Debian 12 (glibc 2.36), Ubuntu 22.04 (2.35) and Fedora 41 (2.40). It doesn't start on Debian 11 or Ubuntu 20.04 (glibc 2.31); the loader says `version 'GLIBC_2.34' not found (required by ./hello)`, and the same for 2.32 and 2.33. To run on an older system, build the program on the oldest system it must run on.
- **musl** (Alpine Linux) runs no Kavach program: they all need glibc. On Alpine 3.20 the system can't start one at all, as the glibc loader it names isn't there.
- **Libraries opened when used.** A program doesn't link the desktop's libraries. It opens them with `dlopen` the first time it uses them, so the same program runs on a server with no desktop, and only the call that needs a missing library fails, with an ordinary error. On Debian 12 and Fedora 41 with none of them installed, `window.open` gives `Unavailable` ("Failed to load one of xlib's shared libraries") and `audio.voice()` gives `Unavailable` (`libasound.so.2` can't be loaded), and the program goes on:

| Used for | Libraries it opens |
|---|---|
| A window on X11 (14.22) | `libX11.so.6`, `libX11-xcb.so.1`, `libXcursor.so.1`, `libXi.so.6`, `libxkbcommon-x11.so.0` |
| A window on Wayland | `libwayland-client.so.0` and `libxkbcommon.so.0`, and `libwayland-egl.so.1` when it draws with OpenGL. Read from the code of `winit` and `wgpu`, not yet from a running program |
| Drawing with the GPU (14.24) | `libvulkan.so.1`, which loads the GPU driver's own library, and `libEGL.so.1` for OpenGL. It also looks for `librenderdoc.so`, a debugging tool, and goes on without it |
| Sound (14.27) | `libasound.so.2` (decision 0151) |
| A file dialog (14.30) | `libdbus-1.so.3`, for the desktop portal; without it or the portal, the dialog runs the `zenity` program |
| Game controllers (14.26) | `libudev.so.1` |

  The table lists the libraries each program opened itself, read with `LD_DEBUG=files` on Ubuntu 22.04 with an X server (Xvfb) and Mesa's software Vulkan; the libraries those load in turn are left out. A window's pixels (`win.present`, 14.22.5) load no library on X11: they go to the X server through `x11rb`, in Rust (decision 0324).
