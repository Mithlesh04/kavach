# 0154. C for system APIs: UTF-16 text, calls through pointers, state for callbacks, C variables, unions, records to callbacks and on Arm64

- **Status:** Accepted (chosen while a maintainer was away, 2026-11-30; for review)
- **Date:** 2026-11-30
- **Changes:** spec [10.7](../spec/10-modules-and-packages/07-interop.md#system-apis-from-c) and [6.4](../spec/06-memory.md#64-level-4-unsafe); the checker, the KIR, both native backends and the native runtime

## Context

The UI framework a maintainer plans calls each system's own interfaces: Windows' `W` functions and COM, Objective-C's run time on macOS, GTK and D-Bus on Linux (to-do step 7, item 2, ask 18). Spec 10.7 covers plain C: numbers, pointers, text, records by value and named callbacks. System interfaces need a few more of C's forms:

- text in UTF-16 (Windows);
- calls through a function pointer whose type the program states (a COM object's table of functions, `objc_msgSend` with each method's own types);
- callbacks that get the program's state back through C's `void* user_data`;
- the address of a C variable;
- C unions (`INPUT` on Windows, `XEvent` on X11);
- records by value given to callbacks, and on Arm64.

A maintainer was away and asked for each to be decided and recorded. Each choice below is the smallest that covers the ask, uses the types Kavach already has where it can, and works only inside `unsafe`, as all of C does (6.4). The options not taken are listed for review.

## Decision

### UTF-16 text

A `Ptr<UInt16>` parameter of a C function also takes a `String`: C gets a UTF-16 copy ending in a zero unit, valid during the call, as a `String` parameter gets a UTF-8 one. `p.text()` on a `Ptr<UInt16>` reads UTF-16 text back.

```kavach
extern c "user32" {
    fn MessageBoxW(owner: Ptr<UInt8>, text: Ptr<UInt16>, caption: Ptr<UInt16>, kind: UInt32) -> Int32
}

const _ = unsafe { MessageBoxW(Ptr.from_int(0), "Saved", "Kavach", 0) }
```

- No new type and no new word: the C declaration says `const wchar_t*` the way C does, as a pointer to 16-bit units.
- One declaration takes both a `String` (copied for the call) and a `Ptr<UInt16>` the program keeps (a buffer the function fills, or text a record points at).
- Not yet for a library loaded while running (`extern c library`): its functions take a `Ptr<UInt16>` only.

### Calls through a function pointer

`Ptr<fn(A, B) -> R>` is the address of a C function of those types; `p.call(a, b)` calls it, inside `unsafe`, as a declared C function is called.

```kavach
type Unknown {
    query: Ptr<UInt8>
    add_ref: Ptr<fn(Ptr<Ptr<Unknown>>) -> UInt32>
    release: Ptr<fn(Ptr<Ptr<Unknown>>) -> UInt32>
}

fn release(object: Ptr<Ptr<Unknown>>) -> UInt32 {
    unsafe { object.read(0).read(0).release.call(object) }
}
```

- `Ptr<T>` already means "the address of a `T` in memory Kavach doesn't manage", and a C function pointer is exactly that. No new type: a `Ptr` to a function type is allowed when its types are C's.
- A table of such `Ptr`s is a record (6.4), so a COM interface is a record type, read from memory like any other.
- `.call` is a method, not `p(args)`: a call through raw memory stands out, as `.read` and `.write` do.
- A function's address from another `Ptr` is `Ptr.from_int(q.address())`, typed by where it goes, as for any `Ptr`.

### State for a callback

A `Shared<T>` is a C `void*`, as a parameter of a C function, of a function called through a pointer, or of a callback; a C function may give back `Shared<T>?`.

```kavach
extern c "user32" {
    fn EnumWindows(each: fn(Ptr<UInt8>, Shared<Seen>) -> Int32, seen: Shared<Seen>) -> Int32
}

fn one_window(window: Ptr<UInt8>, seen: Shared<Seen>) -> Int32 {
    seen.update(s => Seen(windows: s.windows + 1))
    1
}
```

- Typed both ways: the callback gets a `Shared<Seen>`, not a pointer it must cast. The declaration states that C gives back what it was given, as declarations state everything else about C.
- `Shared` is already Kavach's one kind of value that many holders change, so state C keeps and a callback changes is a `Shared` with no new idea. It is reference-counted, so its address is stable while it lives.
- Passing one to C adds no count, so nothing leaks; the program keeps the `Shared` alive while C may call back. In native code, a callback with a `Shared` parameter is called through a small function the compiler makes, which takes a count for the call, since a Kavach function owns what it is given.
- A closure is still not a callback: C has no place for what it captures except `user_data`, and pairing the two would need the compiler to know which parameter is which.

### C variables

`const name: Ptr<T>` in an `extern c` block: `name` is the address of the library's symbol `name`, a `Ptr<T>`.

```kavach
extern c "c" {
    const environ: Ptr<Ptr<Ptr<UInt8>>>
}
```

- `const` is already a keyword, and the name is a constant: the address never changes. Its type is written as the `Ptr` it is, so `name` reads as what it holds, and every `Ptr` operation works on it.
- Used inside `unsafe`, as everything from C is; calling it is a compile error.
- Any symbol works, a function's too: `objc_msgSend`'s address, then called with each method's own types.
- On Windows the address is read from the symbol's import slot (`__imp_name`): a DLL's variable has no other address a program can link to, and Microsoft's linker makes the slot for a static library's symbol too. `kavach run --native` makes the slot itself.

### C unions

`union Name { … }` in an `extern c` block is C's `union`; records for C may hold records and unions.

```kavach
extern c "user32" {
    union InputData {
        mouse: MouseInput
        key: KeyInput
    }
}

type Input {
    kind: UInt32
    data: InputData
}
```

- In the `extern c` block, where every name is C's: `union` is a word only there, so it adds no keyword, and Kavach's own unions (`type Shape = Circle | Square`, which know their variant) keep the name.
- Made from one field, `InputData(key: k)`; reading a field is a reinterpretation of bytes, so it is `unsafe`. It is never changed in place, so every field always reads the same bytes.
- In native code a union is a record of all its fields, each the union's bytes read as its type: a union read from memory reads them all, one written writes them all, and they agree. Making one writes the given field into zeroed memory and reads the union back. Passing one by value follows C's rules for the numbers inside it.
- Records for C may now hold records and unions, as C structs do: without that a union can't be where C puts it (`INPUT`, `VARIANT`, `XEvent`).

### Records given to callbacks, and Arm64

A callback may take records by value. C calls a function the compiler makes, which takes each record as C passes it (its parts in registers, or the address of C's copy), reads it into a Kavach record and calls the callback. A callback still gives back only C's plain types, and a record C would pass on the stack (over 16 bytes on System V, or once registers run out) is a compile error for now: a Kavach function can't name the stack place C uses.

Records by value follow Arm's rules (AAPCS64) on Arm64: up to 16 bytes in one or two whole-number registers; up to four `Float`s alone, each in a float register; larger ones as the address of a copy, and given back through `x8`. A record of `Float32`s alone, which Arm passes in one register per number, is a compile error for now. Kavach builds no Arm64 code on an x86-64 machine yet (no `--target`, and the LLVM backend writes x86-64 only), so these rules are checked by unit tests of `c_abi.rs` and not run.

### Not done here

- **Records given back by callbacks**, and records C passes to them on the stack.
- **C calls in the interpreter.** `kavach test` already runs the tests that reach C in native code (spec 11.2), so the interpreter still stops at the first C call, C variable or C union, and says to run natively.
- **Unix sockets with descriptor passing** (ask 18, for D-Bus) belong to `std.net`, not to C interop.

## Consequences

- Windows' own functions can be called with Kavach text directly.
- COM objects and Objective-C's run time can be called from Kavach, through records of function pointers and `objc_msgSend`.
- C's structures with unions and structures inside (`INPUT`, `VARIANT`) are declared as they are in C.
- C libraries that call back with `user_data` (GTK's signals, `EnumWindows`, `qsort_s`) can reach the program's state, typed.
- Each new form is checked only as far as the declaration goes: a wrong type in a declaration is undefined behaviour, as any `unsafe` mistake is.

## Alternatives considered

- **A `Utf16` type for C signatures** (`text: Utf16`). Clear at the declaration, but a new type that exists only there, and it can't take a buffer the program keeps.
- **A block-wide word** (`extern c "user32" utf16 { … }`): every `String` in the block is UTF-16. A new word in the syntax, and a block can't mix the two.
- **`s.utf16()` giving a `Ptr<UInt16>` the program frees.** Works everywhere, but every call needs an `alloc`-style `free`, and a forgotten one leaks.
- **`f.call<fn(Int32) -> Int32>(5)`**, the type at the call. Each call would restate the type, and Kavach writes a value's type where the value is made, not where it is used.
- **A function type that is itself a C function pointer** (`release: fn(Ptr<UInt8>) -> UInt32` in a record). A Kavach function value is a closure; one type with two layouts would make every call through a function value ask which it is.
- **`keep(value)` giving a `Ptr<UInt8>`, and `value_at<T>(p)` taking it back.** Works for any value, but the type is lost on the way and stated again at the end; a wrong `T` would read memory as the wrong type with no `unsafe` declaration to blame.
- **Closures as callbacks, with the compiler passing the closure as `user_data`.** Needs a rule for which parameter is the `user_data`, which C states only in documentation.
- **A C union as a Kavach type with a word after its name** (`type Value union { … }`) or `type Value = c union { … }`. Usable outside `extern c`, but "union" already names Kavach's tagged unions, and a C union has no use outside C.
- **No union type: several `Ptr` types at one address** (`Ptr.from_int(p.address())`). Works for a union met only through pointers, but can't put one inside a record, give its size, or pass it by value.
- **`extern c "c" { static environ: … }`**, a new word, or the variable's own type (`const environ: Ptr<Ptr<UInt8>>` meaning the value, read with `environ.get()`). The first adds a keyword; the second hides that every read goes to C's memory.
