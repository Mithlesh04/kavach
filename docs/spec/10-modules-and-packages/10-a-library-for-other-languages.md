# 10.10 A library for other languages

`kavach build --lib` compiles a library package (`src/lib.kav`, 10.3) into a shared library that other languages load through C: Node.js (Node-API, `ffi`), Java (JNI, the FFM API), Go (cgo), C# (P/Invoke), Python (`ctypes`), C and C++ ([decision 0026](../../decisions/0026-a-library-for-other-languages.md)).

```kavach
// src/lib.kav of the package `geometry`
pub(out) fn area(width: Float, height: Float) -> Float {
    width * height
}
```

`kavach build --lib` writes `.kavach/lib/geometry.dll` on Windows, `libgeometry.so` on Linux or `libgeometry.dylib` on macOS, and the header `geometry.h`:

```c
#include "geometry.h"

double a = geometry_area(2.0, 3.5);     // 7.0
```

- **What is exported.** Every `pub(out) fn` of `src/lib.kav`, or of the single file given to `kavach build --lib file.kav`, which counts as a library (10.1), under the C name `<package>_<fn>`; a `-` in the package name becomes `_`. Numbers, `Bool`, `Ptr` (10.7) and `String` cross as C types; a record of numbers and `Bool`s crosses by value as a C `struct` (below); every other value crosses as JSON text (below). A function with type parameters, a hook, or one taking or giving a function or a `Ptr` inside another type is listed as not exported, with the reason. They stay usable from Kavach.
- **Text.** A `String` parameter is a `const char*`: UTF-8 ending in a zero byte, copied when the call starts; a null pointer or bytes that aren't UTF-8 panic. A `String` result is a new `char*` of the same form, which the caller frees with `<package>_free`, a function every library exports (C's `free` may belong to another C library than the one Kavach's library uses).
- **Errors.** A function that can fail (`-> T ! E`) returns an `int32_t` instead: 0 when it succeeded, and then its value is written to one more parameter, `T* result` (left out when there is no value; `result` may be null when the caller doesn't need it). When it failed, the number is the error's variant, counting from 1 in the order the union declares them, or 1 for an error that isn't a union. The header names each number, and `<package>_last_error()` gives the error as text, as Kavach prints it (`TooOld(age: 200)`), to free with `<package>_free` (null before any error).

  ```kavach
  pub type AgeError = Negative | TooOld(age: Int)

  pub(out) fn check_age(age: Int) -> Int ! AgeError {
      if age < 0 { fail AgeError.Negative }
      if age > 150 { fail AgeError.TooOld(age: age) }
      age
  }
  ```

  ```c
  #define PEOPLE_AGE_ERROR_NEGATIVE 1
  #define PEOPLE_AGE_ERROR_TOO_OLD 2
  int32_t people_check_age(int64_t age, int64_t* result);

  int64_t age;
  if (people_check_age(200, &age) == PEOPLE_AGE_ERROR_TOO_OLD) {
      char* why = people_last_error();     // "TooOld(age: 200)"
      people_free(why);
  }
  ```
- **The header** declares each exported function with C types: `int64_t` for `Int`, `double` for `Float`, `float` for `Float32`, `bool` for `Bool`, `T*` for `Ptr<T>`, `void*` for a pointer to a record, `<package>_<Record>` for a record by value, and `const char*` and `char*` for text going in and out.
- **Calls** may come from any thread, and from several at once ([decision 0035](../../decisions/0035-library-calls-overlap.md)). Each call computes at the same time as the others until its first effect another call could see (printing, logging, files, the network, tasks, channels, a panic); there it waits for the library's lock, and keeps it until it returns. So what different calls print and do never interleaves. A C callback that calls back in from the same call goes on instead of waiting. `<package>_last_error()` gives the last error of the calling thread. C functions the library calls (10.7) may run in several calls at once. The first call sets up Kavach's runtime; what an exported function prints is written out before it returns. A panic prints its message; in a function that can fail it stops only that call (below), and anywhere else it ends the process, as in a program (5.8).
- **Native code only:** the library is compiled code, like the executables of `kavach build`.

### Records as C structs

A record whose fields are numbers, `Bool`s and records of the same kind crosses by value, as a C `struct` ([decision 0228](../../decisions/0228-records-by-value-and-rust-bindings.md)). The header declares it as `<package>_<Record>`, its fields in their order, laid out as C lays out a `struct` and as `extern c` lays out a record (10.7). It goes in and comes back as the system's C passes a `struct`: in registers, on the stack or through a hidden pointer. A function that can fail writes it through its `result` pointer, as any other value.

```kavach
pub type Point {
    x: Float
    y: Float
}

pub(out) fn mid(a: Point, b: Point) -> Point {
    Point(x: (a.x + b.x) / 2.0, y: (a.y + b.y) / 2.0)
}
```

```c
typedef struct geometry_Point {
    double x;
    double y;
} geometry_Point;

geometry_Point geometry_mid(geometry_Point a, geometry_Point b);

geometry_Point m = geometry_mid((geometry_Point){1, 2}, (geometry_Point){3, 4});   // {2, 3}
```

A record with a generic type, a secret field (8.7), text, a list, an optional or a `Ptr` in it, or no fields, crosses as JSON instead, and so does a union. A record coming in is checked against its invariants (7.3), as one read through a `Ptr` is (6.4): a record that breaks one panics.

### Values as JSON

A parameter or result of any other type, a record, a list, a dict, an optional or a union, crosses as UTF-8 JSON text: a `const char*` coming in and a `char*` to free going out, in the form `json.stringify` writes and `json.decode` reads (2.12). Text that isn't JSON of the parameter's type panics. The header names the Kavach types in a comment ([decision 0221](../../decisions/0221-calling-kavach-from-other-languages.md)):

```kavach
pub type Item {
    name: String
    price: Int
}

pub(out) fn cheap(items: [Item], under: Int) -> [Item] {
    items.filter(i => i.price < under)
}
```

```c
/* JSON text: items: [Item], result: [Item] */
char* shop_cheap(const char* items, int64_t under);

char* c = shop_cheap("[{\"name\":\"tea\",\"price\":3}]", 4);   // [{"name":"tea","price":3}]
shop_free(c);
```

A type that has no JSON form, such as a `Task`, makes the function not exported, with the reason.

### A panic in a function that can fail

A panic in a function that can fail (`!`) stops only that call, as a panic stops only its task (9.1): the function returns `<PACKAGE>_PANICKED` (-1, named in the header), what the call held is let go of, and `<package>_last_error()` gives `panicked: <message> at <file>:<line>`. The panic is printed as a task's is. In a function that can't fail, and in a library built with Cranelift, a panic still ends the process.

```c
int64_t x;
if (shop_pick("[10, 20]", 5, &x) == SHOP_PANICKED) {
    char* why = shop_last_error();   // panicked: index 5 is out of range: … at lib.kav:4
    shop_free(why);
}
```

### Capabilities

An exported function may use what its `uses` clause lists (8.1): the program that loads the library is its owner, as `main` is. The header shows each function's capabilities in a comment above it, `/* uses Net */`, and the bindings in their doc comments.

### Bindings for each language

`kavach build --lib --bind python,csharp,java,go,node,rust` also writes, beside the library and its header, one source file per language named: `shop.py` (Python's `ctypes`), `Shop.cs` (C#'s `DllImport`, the class `Kavach.Shop`), `Shop.java` (Java's FFM API, Java 22 or later), `shop.go` (cgo, the package `shop`), `shop.js` (Node.js, through the npm package `koffi`) and `shop.rs` (a Rust module, with Rust's standard library only). Each loads the library, declares every export, copies text both ways, frees what the library gives with `<package>_free`, and turns JSON text into the language's own values (Java and Rust, which have none of their own, keep the text). A record by value becomes the language's own struct, laid out as C's: a `ctypes.Structure`, a C# `struct`, a Java `record`, a Go `struct`, a `koffi.struct` given and taken as a plain object, and a `#[repr(C)]` Rust `struct`, each named as the Kavach record and with its fields (in C# and Go with a capital first letter). An error becomes the language's own: an exception named after the error type, Go's `(T, error)`, or Rust's `Result<T, Error>`, holding the variant's name and `<package>_last_error()`'s text; a panic becomes `Panicked`.

```python
import shop                       # shop.py, written by --bind python

try:
    shop.check_age(200)
except shop.AgeError as e:        # e.variant == "TooOld"
    print(e)                      # TooOld(age: 200)
print(shop.cheap([{"name": "tea", "price": 3}], 4))   # [{'name': 'tea', 'price': 3}]
print(shop.mid(shop.Point(1, 2), shop.Point(3, 4)).x)  # 2.0
```

```rust
mod shop;                         // shop.rs, written by --bind rust

let e = shop::check_age(200).unwrap_err();   // e.kind == "AgeError", e.variant == "TooOld"
let m = shop::mid(shop::Point { x: 1.0, y: 2.0 }, shop::Point { x: 3.0, y: 4.0 });   // Point { x: 2.0, y: 3.0 }
```

Python and Node.js load the library from the bindings' own folder; C# and Java find it as the system finds libraries (beside the program, or on the library path); Go links it from the package's folder; Rust links it by name (`#[link(name = "shop")]`), from the folder the crate's `build.rs` names (`cargo:rustc-link-search`). Functions are named as each language names them: `check_age` in Python, `checkAge` in Java and JavaScript, `CheckAge` in C# and Go.

### Kavach calling other languages

Kavach calls a library with a C ABI through `extern c` (10.7), whatever language it was written in (C, C++, Rust, Zig, Go built with `-buildmode=c-shared`); a program in any language through `std.process` (14.23), with JSON over its input and output; and a service through HTTP or gRPC (14.11, 14.14). Python and JavaScript code in the same process is for packages built on `extern c library` (10.7), not the language ([decision 0221](../../decisions/0221-calling-kavach-from-other-languages.md)).
