# 10.7 Interop

### C (Phase 2)

```kavach
extern c "m" {
    fn cbrt(x: Float) -> Float
}

fn cube_root(x: Float) -> Float {
    unsafe { cbrt(x) }
}
```

`extern c "name"` declares functions of a C library, by their C names and with their C types written as Kavach types. A call is `unsafe` (6.4): it goes inside `unsafe { … }`, so the package needs `unsafe = true`, and the usual way is a safe Kavach function around it, as `cube_root` is here. A C call needs no capability: C can do anything, so a dependency allowed `unsafe` is treated as granting every capability (10.12).

- **Types.** Numbers and booleans are passed the same way C passes them: `Int` and `UInt64` are 64-bit integers (`int64_t`, `uint64_t`), `Int32`, `Int16`, `Int8` and the other `UInt` types match their C sizes, `Float` is a `double` and `Bool` a C `bool`. `Ptr<T>` (6.4) is a C pointer `T*`, as a parameter or a result; a `Ptr` to a record is a pointer to a C `struct`. A record of those types (6.4) goes to C and comes back **by value**, as a C `struct` does: laid out as C lays it out, and passed as the system's C passes a `struct`, in registers, on the stack or through a hidden pointer. This works on x86-64 (Windows, Linux, macOS on Intel) and on Arm64 (Linux, Windows, macOS on Apple silicon), by Arm's rules (AAPCS64): a record of 1 to 4 `Float`s alone, or of 1 to 4 `Float32`s alone, goes with each number in a floating register of its own; another record of up to 16 bytes goes in whole-number registers; a larger one goes as the address of a copy, and comes back through a hidden pointer; a record that no longer fits in the registers left goes whole on the stack. Elsewhere it is a compile error. A `String` parameter is a `const char*`: C gets a copy of the text ending in a zero byte, valid only during the call; a text with a zero byte in it panics. A `Bytes` parameter is a `const uint8_t*`: C gets a copy of the bytes, valid only during the call, and is told how many by another argument, as C functions are. A function without `->` returns `void`. A C function can't give a `String`: it gives a `Ptr<UInt8>`, and `p.text()` copies the text (6.4); freeing the C memory, if the library says to, is up to the program. Other types are a compile error for now.
- **Callbacks.** A parameter of a function type, such as `fn(Ptr<Int32>, Ptr<Int32>) -> Int32`, is a C function pointer, with C types only. Its argument is the name of a Kavach function of exactly that type, which can't fail (no `!`): C calls it directly. A callback may take records by value too, as C passes them; one C would pass on the stack (over 16 bytes on x86-64 Linux and macOS, or once registers run out) is a compile error for now. A callback gives back a number, a boolean, a `Ptr` or nothing. A lambda or a closure can't be passed, because C has nowhere to keep what it captures. A panic inside the callback ends the program, as it does anywhere else. C may call it only on a thread of Kavach's (*Callbacks on C's own threads*, below).
- **More arguments.** A C function whose parameters end in `...`, as `printf`'s do, takes more arguments after its own. Each goes as its type is, after C's promotions: `Int8`, `Int16`, `UInt8` and `UInt16` become a C `int`, and a `Float32` a `double`. A number literal there is an `Int` (`int64_t`) or a `Float` (`double`), so write `Int32(42)` where C reads an `int` (`%d`). Only numbers, `Ptr`s and `String`s go after `...`. A Kavach function has no `...`: it takes more values in a list (3.1).
- **Libraries.** The library is linked by name: `"z"` is `libz` (`-lz`) on Linux and macOS and `z.lib` on Windows. `"c"` (the C library) and `"m"` (its math part) are always there.
- **Libraries loaded while running.** `extern c library Name { … }` declares the functions of a library the program loads itself, for plugins and for libraries that may be missing: it isn't linked. `Name` is a type: `Name.open(path)` loads the library at `path` (a file name alone is looked for as the system does) and finds each function of the block in it, giving a `Name`; or it fails with a `LibraryError`, whose text says which library couldn't be loaded, and why, or which function it lacks. Each function is then a method of that value, `lib.add(2, 3)`, and takes what a function of `extern c "name"` takes: text, records by value, callbacks, UTF-16 text and `Shared`s. Loading runs the library's own start-up code, so `open` and each call go inside `unsafe { … }`. A loaded library stays loaded until the program ends.
- **Native code only.** C functions run in native code (`kavach build`, `kavach run --native`). The interpreter stops at the first call of one, or at the first pointer read (6.4), with a panic (exit code 101, 5.8) whose message says to run the program with `kavach run --native` or `kavach build`. `kavach run --native` finds a C function in the libraries loaded while it runs. It links no library of the system's that the program names (`extern c "sqlite3"`), so a function no loaded library has is an error before the program runs, which names the function and its library. Windows' C library has some of `printf`'s family only in its headers, as `snprintf`: in memory they can't be called, and `kavach run --native` says so before running. `kavach build` links them (`sprintf`, `printf` and others are found in the system's `msvcrt.dll`). `kavach test` runs the examples and `test` blocks that reach C in native code, built as `kavach build` builds ([11.2](../11-testing/02-every-function-is-tested.md)).

```kavach
extern c "c" {
    fn llabs(n: Int) -> Int
}
```

```kavach
extern c "c" {
    fn strlen(s: String) -> UInt64
    fn memset(p: Ptr<UInt8>, value: Int32, n: UInt64) -> Ptr<UInt8>
}

fn c_length(s: String) -> UInt64 {
    unsafe { strlen(s) }
}

extern c "c" {
    fn getenv(name: String) -> Ptr<UInt8>
}

fn home() -> String? {
    unsafe { getenv("HOME").text() }      // `none` when C gives a null pointer
}

extern c "c" {
    fn qsort(items: Ptr<Int32>, count: UInt64, size: UInt64, compare: fn(Ptr<Int32>, Ptr<Int32>) -> Int32)
}

fn by_value(a: Ptr<Int32>, b: Ptr<Int32>) -> Int32 {
    unsafe { a.read(0) - b.read(0) }
}

fn sort(items: Ptr<Int32>, count: UInt64) {
    unsafe { qsort(items, count, 4, by_value) }     // C calls `by_value`
}
```

```kavach
extern c "c" {
    fn snprintf(out: Ptr<UInt8>, size: UInt64, format: String, ...) -> Int32
}

fn money(cents: Int) -> String {
    unsafe {
        const out: Ptr<UInt8> = alloc(32)
        const _ = snprintf(out, 32, "%lld.%02d", cents / 100, Int32(cents % 100))
        const text = out.text() ?? ""
        free(out)
        text                                          // money(1234) is "12.34"
    }
}
```

```kavach
type LongDiv {
    quot: Int
    rem: Int
}

extern c "c" {
    fn lldiv(n: Int, d: Int) -> LongDiv              // C's `lldiv_t lldiv(long long, long long)`
}

fn split(cents: Int) -> (Int, Int) {
    const d = unsafe { lldiv(cents, 100) }
    (d.quot, d.rem)                                   // split(1234) is (12, 34)
}
```

```kavach
extern c library Adder {
    fn add(a: Int32, b: Int32) -> Int32
}

fn main() ! LibraryError {
    const lib = unsafe { try Adder.open("plugins/libadder.so") }
    print(unsafe { lib.add(2, 3) })                   // 5
}
```

**Freeing memory across the line.** `alloc` and `free` (6.4) are the program's C library's `calloc` and `free`. So C code may free what Kavach allocated, and Kavach what C allocated, only when both use that one C library. On Linux and macOS a program has one. On Windows each library can bring its own: a C library built with the static C runtime (`/MT`) has a heap of its own, and memory freed in the wrong heap corrupts it, with no error at the time. Free memory with the library that allocated it: call the C library's own free function for what it gives, and give it only memory it may free, as its documentation says.

**Callbacks on C's own threads.** A callback runs only on a thread that runs Kavach code: the thread that called into C, or another thread of the program's, such as a task's (for a maintainer's review: any of the program's threads, not only the one inside the C call). Some C libraries call back from threads they start themselves, as a physics engine's job threads call its contact listeners, or an audio library's thread asks for sound. Kavach code never runs there: such a thread has none of what Kavach code needs (its memory pool, its task, its stack limit). When C calls a callback from a thread of its own, the program panics at once, before any of the callback's code runs: the message names the callback and says to hand the events to Kavach through a queue (exit code 101, 5.8). The check is one read of a thread-local flag on each call. In a library for other languages (10.10), a thread of the program that uses it runs Kavach code while it is inside a call of the library's functions.

A C function can't put a value into a Kavach `Channel`. So the C side keeps its own queue, behind its own lock: its threads add the events to it, and Kavach takes them out on its own thread, once a frame or after each call that may add some.

```kavach
type Contact {
    first: UInt32
    second: UInt32
}

// The C side's job threads add each contact to a queue the C side keeps.
extern c "physics" {
    fn world_step(world: Ptr<UInt8>, seconds: Float)
    fn world_next_contact(world: Ptr<UInt8>, out: Ptr<Contact>) -> Bool
}

fn step(world: Ptr<UInt8>) -> [Contact] {
    unsafe {
        world_step(world, 1.0 / 60.0)
        const out: Ptr<Contact> = alloc(1)
        let contacts: [Contact] = []
        while world_next_contact(world, out) {        // `false` once the queue is empty
            contacts.push(out.read(0))
        }
        free(out)
        contacts
    }
}
```

### System APIs from C

A system's own interfaces (Windows' functions, COM, Objective-C's run time, GTK) use a few more of C's forms. Each works as the rules above say, inside `unsafe`, in native code ([decision 0154](../../decisions/0154-c-for-system-apis.md)).

**UTF-16 text.** Windows' own functions take text as UTF-16, a `const wchar_t*` (the `W` functions). A `Ptr<UInt16>` parameter of a C function also takes a `String`: C gets a copy of the text in UTF-16, ending in a zero unit, valid only during the call; a text with a zero character in it panics. `p.text()` on a `Ptr<UInt16>` copies UTF-16 text back, up to the first zero unit (6.4). A `Ptr<UInt16>` parameter still takes a `Ptr<UInt16>` too, for memory the program keeps.

```kavach
extern c "user32" {
    fn MessageBoxW(owner: Ptr<UInt8>, text: Ptr<UInt16>, caption: Ptr<UInt16>, kind: UInt32) -> Int32
    fn GetWindowTextW(window: Ptr<UInt8>, out: Ptr<UInt16>, most: Int32) -> Int32
}

fn tell(text: String) {
    const _ = unsafe { MessageBoxW(Ptr.from_int(0), text, "Kavach", 0) }
}

fn title(window: Ptr<UInt8>) -> String {
    unsafe {
        const out: Ptr<UInt16> = alloc(256)
        const _ = GetWindowTextW(window, out, 256)
        const text = out.text() ?? ""
        free(out)
        text
    }
}
```

**ANSI text.** Windows' older `A` functions and its C library (`getenv`, `strerror`) give text in the system's ANSI code page, such as Windows-1252, not UTF-8: there `é` is one byte, and `p.text()` panics on it. `p.text_ansi()` on a `Ptr<UInt8>` copies such text, up to the first zero byte, as Windows converts it: a byte the code page has no character for becomes a stand-in character, never a panic; `none` for a null pointer. On Linux, macOS and other systems, whose C text is UTF-8, it is the same as `p.text()`.

```kavach
extern c "c" {
    fn getenv(name: String) -> Ptr<UInt8>
}

fn profile() -> String? {
    unsafe { getenv("USERPROFILE").text_ansi() }    // C:\Users\José
}
```

**Calls through a pointer.** `Ptr<fn(A, B) -> R>` is the address of a C function of those types, which are the types a C function may take and give. `p.call(a, b)` calls it, inside `unsafe`, as a C function declared with those types is called: text is copied, records go by value, callbacks are named functions. Such a `Ptr` is read from memory like any other, as a record's field or with `p.read(i)`, or made from an address with `Ptr.from_int(n)` and the type where it goes; `p.address()` gives the address. This is how a COM object is called, through its table of functions, and how Objective-C's `objc_msgSend` is called with each method's own types. Nothing checks that the function there has the stated types: as with `extern c`, the program says so.

```kavach
// The first three functions in the table of every COM object.
type IUnknown {
    query: Ptr<UInt8>
    add_ref: Ptr<fn(Ptr<Ptr<IUnknown>>) -> UInt32>
    release: Ptr<fn(Ptr<Ptr<IUnknown>>) -> UInt32>
}

// A COM object's first field points at its table.
fn release(object: Ptr<Ptr<IUnknown>>) -> UInt32 {
    unsafe { object.read(0).read(0).release.call(object) }
}
```

**State for a callback.** A C function that takes a callback usually takes a `void* user_data` too, and gives it to each call of the callback. A `Shared<T>` (6.2) goes there: as a parameter of a C function, of a function called through a pointer, or of a callback, a `Shared<T>` is a `void*`. C gets the shared value's address; the callback, declared with a `Shared<T>` parameter, gets the same `Shared` back, typed, and reads and changes it as any `Shared`. C holds no count of it: the program keeps the `Shared` alive, in a variable that lives on, as long as C may call back with it. A C function may also give one back, as `-> Shared<T>?`: `none` for a null pointer (Windows keeps a window's state so, with `SetWindowLongPtrW` and `GetWindowLongPtrW`). Nothing checks that C gives back the `Shared` it was given: as with `extern c`, the program says so.

```kavach
type Seen {
    windows: Int
}

extern c "user32" {
    fn EnumWindows(each: fn(Ptr<UInt8>, Shared<Seen>) -> Int32, seen: Shared<Seen>) -> Int32
}

fn one_window(window: Ptr<UInt8>, seen: Shared<Seen>) -> Int32 {
    seen.update(s => Seen(windows: s.windows + 1))
    1                                                 // go on
}

fn count_windows() -> Int {
    const seen = Shared(Seen(windows: 0))
    const _ = unsafe { EnumWindows(one_window, seen) }
    seen.get().windows
}
```

**C variables.** `const name: Ptr<T>` in an `extern c` block names a variable of the library: `name` is its address, a `Ptr<T>`, read and written as any `Ptr` is (6.4), inside `unsafe`. It is no function: `name()` is a compile error. Any symbol of the library works, a function's too, which gives its address. On Windows the address is read from the symbol's import slot (`__imp_name`), which the linker makes for a DLL's variable and for a static library's alike.

```kavach
extern c "c" {
    const environ: Ptr<Ptr<Ptr<UInt8>>>          // C's `char** environ` (Linux, macOS)
}

fn first_variable() -> String? {
    unsafe { environ.read(0).read(0).text() }
}

extern c "objc" {
    const objc_msgSend: Ptr<UInt8>
    fn sel_registerName(name: String) -> Ptr<UInt8>
}

// `objc_msgSend` is called with each method's own types.
fn count(array: Ptr<UInt8>) -> UInt64 {
    unsafe {
        const send: Ptr<fn(Ptr<UInt8>, Ptr<UInt8>) -> UInt64> = Ptr.from_int(objc_msgSend.address())
        send.call(array, sel_registerName("count"))
    }
}
```

**C unions.** `union Name { … }` in an `extern c` block declares C's `union`: a type whose fields all start at the same place, so it holds one of them at a time. Its fields are C's types: numbers, `Bool`, `Ptr`s, records of those and unions. Its size is its largest field's, rounded up to a multiple of its largest alignment. `Name(field: value)` makes one from one field; bytes the other fields cover past it are zero. Reading a field reads the union's bytes as that field's type, so `u.field` goes inside `unsafe`. A union isn't changed in place or copied `with` a new field: make a new one. A union goes wherever a C record goes: inside a record, through a `Ptr`, and by value, passed by C's rules for the numbers inside it. A record for C may hold records and unions, laid out as C lays out a `struct` inside a `struct` (6.4).

```kavach
type KeyInput {
    key: UInt16
    scan: UInt16
    flags: UInt32
    time: UInt32
    extra: Ptr<UInt8>
}

type MouseInput {
    dx: Int32
    dy: Int32
    data: UInt32
    flags: UInt32
    time: UInt32
    extra: Ptr<UInt8>
}

extern c "user32" {
    union InputData {
        mouse: MouseInput
        key: KeyInput
    }
    fn SendInput(count: UInt32, inputs: Ptr<KeyEvent>, size: Int32) -> UInt32
}

type KeyEvent {
    kind: UInt32                                      // 1: a key
    data: InputData
}

fn press(key: UInt16) {
    unsafe {
        const down = KeyInput(key: key, scan: 0, flags: 0, time: 0, extra: Ptr.from_int(0))
        const inputs: Ptr<KeyEvent> = alloc(1)
        inputs[0] = KeyEvent(kind: 1, data: InputData(key: down))
        const _ = SendInput(1, inputs, 40)            // C's sizeof(INPUT) on 64-bit Windows
        free(inputs)
    }
}
```

### C files in a package

A package can carry C source files, which the build compiles and links into the program ([decision 0182](../../decisions/0182-packages-carry-c-sources.md)), or a compiled library for each system ([decision 0208](../../decisions/0208-prebuilt-and-cpp-c-files.md)). So a package can wrap a C library that systems don't have, such as SQLite on Windows, and choose its compile settings. `[c]` in `kavach.toml` lists them:

```toml
[package]
name = "sqlite"
unsafe = true

[c]
sources = ["c/sqlite3.c"]
defines = ["SQLITE_ENABLE_COLUMN_METADATA", "SQLITE_THREADSAFE=1"]
```

```kavach
extern c "sqlite" {
    fn sqlite3_libversion_number() -> Int32
}

pub(out) fn version() -> Int32 {
    unsafe { sqlite3_libversion_number() }       // 3047000 for SQLite 3.47.0
}
```

- **Files.** `sources` are `.c` files, and C++ files (`.cpp`, `.cc`, below), relative to `kavach.toml` and inside the package's folder. A `#include "…"` finds a header beside the file, as C does.
- **Include folders.** `includes` lists folders, relative to `kavach.toml` and inside the package's folder, where a `#include` of every file of the package also looks (`-I`, or `/I` for MSVC): `includes = ["include"]` finds `#include <jolt/jolt.h>` in `include/jolt/`.
- **The library's name.** An `extern c` block named after the package, its `[package] name`, declares functions of its C files. They are linked into the program; no system library of that name is looked for.
- **Unsafe.** C code is unchecked, so a package with `[c] sources` or `libraries` needs `unsafe = true`, and a package that uses it allows that in its dependency entry (10.12). Nothing checks what the C does against the entry's `can`: allowing `unsafe` grants every capability (10.12).
- **Defines.** Each of `defines` is `NAME` or `NAME=value`, as C's `-D` takes it, for every C file of the package. `NAME` is a C name: letters, digits and `_`, not starting with a digit.
- **Flags for one file.** `flags = { "c/fast.c" = ["-O3"] }` gives more compiler flags to one file of `sources`, written as it is there. They come after the build's own flags, the defines and the include folders, so they win. They go to the compiler as written: `cl.exe` takes `/` flags and many `-` ones, the others `-` ones, and a flag the compiler doesn't know is its warning or error (for a maintainer's review: no flags per system yet). A key that isn't one of `sources` is an error.
- **The compiler.** On Windows, MSVC's `cl.exe`, from the Build Tools that linking needs anyway, with `/O2 /MT`. Elsewhere, `CC` when it is set, then `cc`, then `clang`, then `zig cc`: the first that runs, with `-O2 -fPIC`. With none, the build stops and says what to install.
- **C++.** A `.cpp` or `.cc` file is compiled as C++17, by the same `cl.exe` with `/EHsc` on Windows, and elsewhere by `CXX` when it is set, then `c++`, then `clang++`, then `zig c++`. The program calls only its C functions, declared `extern "C"` in the C++ code, and the build links the C++ runtime, as `cpp = true` does (below).
- **Compiled once.** The objects go in the project's `.kavach/tmp/c/` (10.3) and stay there. A later build compiles a file again only when it, a header in its folder (`.h`, `.hpp`, `.hh`), a file in an include folder, its defines, its flags or the compiler changed.
- **Where it works.** `kavach build`, `kavach build --lib`, and the program `kavach test` builds for the tests that reach C (11.2) link the objects into the program. The interpreter stops at the first C call, as for any C function.
- **`kavach run --native`.** It links no program, so when the program calls a package's C functions or reads its C variables, it links the objects and the packages' libraries (below) into one shared library (a `.dll`, `.so` or `.dylib`) and loads it before running, as `extern c library` loads one (above). The library is kept in `.kavach/tmp/c/` beside the objects, named by a hash of them, of the libraries and of the functions and variables the program uses: a later run loads it again, with nothing compiled or linked, until a C file, a header, a setting, a library or the compiler changes. On Windows the shared library has its own C library (`/MT`), so memory its C code allocates is freed by its own functions (*Freeing memory across the line*, above), and it exports only the functions the program calls and the C variables (`const`) it reads, the variables as data.

**Prebuilt libraries.** A package can carry a static library for each system instead, for C code that is hard to compile with the build, or C++ behind C functions (`extern "C"`), as JoltC is for the Jolt physics engine:

```toml
[package]
name = "jolt"
unsafe = true

[c]
libraries = { "x86_64-windows" = "lib/joltc.lib", "x86_64-linux" = "lib/libjoltc.a" }
cpp = true
```

- **The systems.** Each key of `libraries` is a system as `kavach version` names it (10.5), `<processor>-<system>`: `x86_64-windows`, `x86_64-linux`, `aarch64-macos`. Its value is a static library, relative to `kavach.toml` and inside the package's folder: a `.lib` file on Windows, a `.a` file elsewhere. One file per system (for a maintainer's review): a library made of several is merged into one first (`lib /OUT:` on Windows, `ar` elsewhere).
- **Linking.** `extern c "<package name>"` declares the library's functions, as it does the package's C files. The build links the library for the system it builds on: `kavach build`, `kavach build --lib`, the program `kavach test` builds, and `kavach run --native`'s shared library, as for the C files. On a system the table lacks, the build stops and names the system and the ones the package has. `kavach check` and the interpreter need no library.
- **How it is compiled.** As the build compiles C files: on Windows with `/MT`; elsewhere position-independent (`-fPIC`), as programs are. On Windows, C++ compiled with `/MD` fails to link, as MSVC's linker refuses to mix its two C++ runtimes; elsewhere, code compiled without `-fPIC` fails to link, or to load.
- **The C runtime on Windows.** A program links the C runtime's start, `vcruntime` and the C++ runtime statically (`libcmt`, `libvcruntime`, `libcpmt`), so it needs no Visual C++ DLL, and the Universal CRT as the DLL every Windows from 10 on has (`ucrt`). Every C and C++ object in it takes its C functions from that DLL: the packages' `/MT` ones and the runtime library's own.
- **C++.** `cpp = true` links the C++ runtime too, which a library written in C++ needs: the system's `libstdc++` on Linux and `libc++` on macOS (for a maintainer's review: a Linux program then needs `libstdc++.so.6`, which every desktop has). On Windows every program links MSVC's static one (`libcpmt`) already (above), and `kavach run --native`'s shared library links it for `cpp = true`.

### Python and JavaScript

There is no `extern python` or `extern js` (removed 2026-12-10, [decision 0221](../../decisions/0221-calling-kavach-from-other-languages.md)). Python and JavaScript code in the same process is for packages built on `extern c library` (above), through CPython's C API or Node-API; such a package needs `unsafe` (10.12), and its functions say `uses Foreign` (8.1) so callers see that they run code Kavach can't check. A program in another language is reached through `std.process` (14.23) or the network, and other languages call Kavach through `kavach build --lib` (10.10).
