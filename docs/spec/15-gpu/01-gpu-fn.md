# 15.1 gpu fn

A function marked `gpu fn` may run on the GPU, so it uses only what a GPU can do. It **must**:

- take and give only `Float32`, `Int32`, `UInt32` and `Bool` (2.1), and records and tuples of 1 to 16 fields of those types, as many as a draw's vertex has (15.3). GPUs compute 32-bit numbers fast; `Float` and `Int` (64 bits) are slow or missing there;
- use in its body only: `const` and `let` of those types, assignment, `if` and `else`, `while`, `for` over a range (`0..n`), `return`, the operators of 1.8 (`**` on `Float32` only), conversions between those types (`Float32(n)`, `Int32(x)`), the methods `abs`, `min`, `max` and `clamp` and their `math` forms (`math.abs(x)`, 14.5), `math.sqrt`, `floor`, `ceil`, `round`, `pow`, `sin`, `cos`, `tan`, `asin`, `acos`, `atan`, `atan2`, `exp`, `ln`, `log2`, `exp2`, `sinh`, `cosh`, `tanh`, `asinh`, `acosh`, `atanh`, `trunc`, `sign`, `fma`, `to_radians`, `to_degrees`, `smoothstep` and `mix` (14.5), `math.fwidth` in a `gpu fragment fn` (15.3), `std.vec`'s types of `Float32` with their operators and methods (14.28), on a `random.Key` (14.15), `fold` with a `UInt32` and `uniform` and `normal` of `Float32`, which give the CPU's bits, calls to other `gpu fn`s, and the fields of its records and tuples: reading one (`p.x`, `t.0`), and making a new record or tuple (`Particle(x: x, y: y)`, `(a, b)`).

A `gpu fn` that gives a record moves a whole item at a time, so a game's frame is one `map` of the list of the last frame (15.2):

```kavach
type Ball {
    y: Float32
    vy: Float32
}

gpu fn fall(b: Ball) -> Ball {
    const vy = b.vy - 9.8 * 0.016
    Ball(y: b.y + vy * 0.016, vy: vy)
}

for _ in 0..300 {
    balls = balls.map(fall)        // stays in GPU memory between frames
}
```

Inside a `gpu fn`, a number with no other type is an `Int32` or a `Float32`, not an `Int` or a `Float`: `for _ in 0..100` counts in `Int32`, and `const k = 0.5` is a `Float32`.

Anything else (lists, text, dicts, `print`, capabilities, a function that isn't a `gpu fn`, recursion) is a compile error that names what isn't allowed; a `gpu kernel fn` may also take lists (15.7). So a `gpu fn` never fails on the GPU in a way it couldn't on the CPU. It can't fail on purpose either: `!` in its signature, and `try`, `catch` and `fail` in its body, are compile errors, since the GPU has no error to give back; it checks values with `if` and gives a result for every item.

A `gpu fn` gives its result back: `inout` parameters (3.9) are a compile error, with a message showing the function that returns the new value instead (`gpu fn bump(x: Float32) -> Float32`). This holds for a `gpu fn` called from another too, so every `gpu fn` follows one rule. Only a `gpu kernel fn` takes `inout` lists, to write them (15.7).

A `gpu fn` is also an ordinary function: it can be called anywhere, and runs on the CPU when called directly.

A `gpu fn` has no optional values, with one exception: `m.inverse() ?? fallback` on a `Mat3` or `Mat4` of `Float32` (14.28). The GPU works out `m`'s determinant: when it isn't 0, the result is the inverse; when it is, the result is `fallback`, which is computed only then. `m.inverse()` alone, or any other `??`, is a compile error. **(For a maintainer's review, 2026-12-09.)** The alternative, any optional of the GPU's types in a `gpu fn` (a value and a flag, with `??` and `== none`), is a bigger change and waits until a program needs it.

```kavach
gpu fn normal(n: Vec3<Float32>, model: Mat4<Float32>) -> Vec3<Float32> {
    const undo = model.mat3().inverse() ?? Mat3.identity()
    (undo.transposed() @ n).normalized()
}
```
