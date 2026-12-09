// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A `gpu fn` that calls a plain `fn` says whether that function fits the
//! GPU's rules, or what keeps it off (spec 15.1); a `gpu fn` can't fail;
//! and the checker lists the pipelines a program makes (15.3).

fn first_error(src: &str) -> String {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    c.messages
        .iter()
        .find(|m| m.severity == kavach_driver::Severity::Error)
        .map(|m| m.text.clone())
        .unwrap_or_default()
}

#[test]
fn a_plain_fn_called_from_a_gpu_fn_says_whether_it_fits() {
    let call = |helper: &str| {
        format!(
            "{helper}\n\ngpu fn run(x: Float32) -> Float32 {{\n    helper(x)\n}}\n\nfn main() {{}}\n"
        )
    };
    let fits = first_error(&call("fn helper(x: Float32) -> Float32 {\n    x * 2.0\n}"));
    assert!(
        fits.contains("it fits the GPU's rules. Mark it `gpu fn helper`"),
        "{fits}"
    );
    let prints = first_error(&call(
        "fn helper(x: Float32) -> Float32 {\n    print(x)\n    x\n}",
    ));
    assert!(
        prints.contains("can't be one, since it uses `print`"),
        "{prints}"
    );
}

#[test]
fn a_gpu_fn_cant_fail() {
    // One message saying why, not the usual "add `! Error`".
    let src = "fn g(x: Int32) -> Int32 ! Error {\n    x\n}\n\ngpu fn f(x: Int32) -> Int32 {\n    try g(x)\n}\n\nfn main() {}\n";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let errors: Vec<&str> = c
        .messages
        .iter()
        .filter(|m| m.severity == kavach_driver::Severity::Error)
        .map(|m| m.text.as_str())
        .collect();
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert!(
        errors[0].contains("can't use `try`, `catch` or `fail`: it can't fail"),
        "{errors:?}"
    );
}

/// The checker lists each `gpu.pipeline` call (spec 15.3): `kavach run`
/// lowers a program for its shaders only when it makes one, not when the
/// words are only in a comment.
#[test]
fn the_checker_lists_each_pipeline() {
    let program = |line: &str| {
        format!(
            "use std.gpu\n\ntype Corner {{\n    x: Float32\n    y: Float32\n}}\n\ntype Spot {{\n    position: (Float32, Float32, Float32, Float32)\n}}\n\ngpu vertex fn place(c: Corner) -> Spot {{\n    Spot(position: (c.x, c.y, 0.0, 1.0))\n}}\n\ngpu fragment fn lit(s: Spot) -> (Float32, Float32, Float32, Float32) {{\n    (s.position.0, 1.0, 1.0, 1.0)\n}}\n\nfn main() {{\n    {line}\n}}\n"
        )
    };
    let compile =
        |line: &str| kavach_driver::compile(&program(line), "main.kav", Default::default());
    let made = compile("const _ = gpu.pipeline(place, lit)");
    assert!(!made.has_errors(), "{}", made.render());
    assert_eq!(made.gpu_pipelines.len(), 1);
    assert!(
        compile("// gpu.pipeline(place, lit)")
            .gpu_pipelines
            .is_empty()
    );
}

/// Each error of a `gpu kernel fn` and of `gpu.run` (spec 15.7): the
/// kernel's parameters, what its body does with its lists, and the run.
/// An empty text means the program compiles.
#[test]
fn kernels_say_what_is_wrong() {
    let cases = [
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    xs[i] = xs.len() + xs[0]\n}",
            "",
        ),
        (
            "gpu kernel fn k(i: Int, inout xs: [Int32]) {\n    xs[0] = 1\n}",
            "takes the item's number first",
        ),
        (
            "gpu kernel fn k(inout xs: [Int32], i: Int32) {\n    xs[i] = 1\n}",
            "takes the item's number first",
        ),
        (
            "gpu kernel fn k(i: Int32, xs: [Int32]) -> Int32 {\n    xs[i]\n}",
            "gives nothing",
        ),
        (
            "gpu kernel fn k(i: Int32, inout x: Float32) {\n    x = 1.0\n}",
            "changes only its lists' items",
        ),
        (
            "gpu kernel fn k(i: Int32, xs: [String]) {\n    const _ = i\n}",
            "a kernel's lists hold what a `gpu fn` takes",
        ),
        (
            "gpu kernel fn k(i: Int32, n: Int) {\n    const _ = i\n}",
            "a kernel takes lists and what a `gpu fn` takes",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    const ys = xs\n}",
            "is a list, and a kernel only reads its items",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    xs[0:1] = [1]\n}",
            "a `gpu fn` can't",
        ),
        (
            "gpu fn f(x: Int32) -> Int32 {\n    x\n}\n\nfn g() {\n    gpu.run(f, 1)\n}",
            "`gpu.run` takes a `gpu kernel fn` by name",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    xs[i] = 1\n}\n\nfn g() {\n    const xs: [Int32] = [0]\n    gpu.run(k, 1, xs)\n}",
            "must be able to change",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    xs[i] = 1\n}\n\nfn g() {\n    let xs: [Int32] = [0]\n    gpu.run(k, 1.5, xs)\n}",
            "Int",
        ),
    ];
    for (code, want) in cases {
        let src = format!("use std.gpu\n\n{code}\n\nfn main() {{}}\n");
        let found = first_error(&src);
        match want {
            "" => assert_eq!(found, "", "{code}"),
            want => assert!(found.contains(want), "{code}\n gives: {found}"),
        }
    }
    // An item set in a list that isn't `inout`: refused, as a change of
    // any parameter is (3.9).
    let src = "gpu kernel fn k(i: Int32, xs: [Int32]) {\n    xs[i] = 1\n}\n\nfn main() {}\n";
    let found = first_error(src);
    assert!(
        found.contains("is a parameter, so it can't change"),
        "{found}"
    );
}

/// A `gpu fn` uses `m.inverse() ?? fallback` on a `Mat3` or `Mat4`, and no
/// other optional (spec 15.1).
#[test]
fn a_gpu_fn_takes_an_inverse_only_with_a_fallback() {
    let body = |line: &str| {
        format!(
            "use std.vec\n\ngpu fn f(v: Vec4<Float32>) -> Vec4<Float32> {{\n    const m = Mat4.translation(Vec3(x: Float32(1.0), y: 2.0, z: 3.0))\n    {line}\n}}\n\nfn main() {{}}\n"
        )
    };
    for (line, error) in [
        ("(m.inverse() ?? Mat4.identity()) @ v", ""),
        (
            "const n = m.mat3().inverse() ?? Mat3.identity()\n    v * n.c0.x",
            "",
        ),
        (
            "const u = m.inverse()\n    v",
            "a `Mat4<Float32>?`, and a `gpu fn` uses `m.inverse()` only with `?? fallback`, the value when the matrix has no inverse: write `m.inverse() ?? Mat4.identity()`",
        ),
        (
            "const u = m.mat3().inverse()\n    v",
            "write `m.inverse() ?? Mat3.identity()`",
        ),
        (
            "const k: Float32? = none\n    v * (k ?? 1.0)",
            "a `Float32?`",
        ),
    ] {
        let found = first_error(&body(line));
        assert!(
            if error.is_empty() {
                found.is_empty()
            } else {
                found.contains(error)
            },
            "{line}: {found}"
        );
    }
}

/// Each error of a kernel's atomics (spec 15.7): only in a kernel, on an
/// item of an `inout` list of `Int32`s or `UInt32`s, with values of its
/// type. An empty text means the program compiles.
#[test]
fn atomics_say_what_is_wrong() {
    let cases = [
        (
            "gpu kernel fn k(i: Int32, inout xs: [UInt32]) {\n    const old = gpu.atomic_add(xs[0], 1)\n    const r = gpu.compare_exchange(xs[1], old, 2)\n    xs[2] = r.0\n}",
            "",
        ),
        (
            "fn g() {\n    let xs: [Int32] = [0]\n    const _ = gpu.atomic_add(xs[0], 1)\n}",
            "works only in a `gpu kernel fn`",
        ),
        (
            "gpu fn f(x: Int32) -> Int32 {\n    gpu.atomic_max(x, 1)\n}",
            "works only in a `gpu kernel fn`",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Float32]) {\n    const _ = gpu.atomic_add(xs[0], 1.0)\n}",
            "works on `Int32`s and `UInt32`s",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32], ys: [Int32]) {\n    const _ = gpu.atomic_min(ys[0], 1)\n}",
            "isn't `inout`",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    const _ = gpu.compare_exchange(xs[0], 1)\n}",
            "takes 3 values",
        ),
    ];
    for (code, want) in cases {
        let src = format!("use std.gpu\n\n{code}\n\nfn main() {{}}\n");
        let found = first_error(&src);
        match want {
            "" => assert_eq!(found, "", "{code}"),
            want => assert!(found.contains(want), "{code}\n gives: {found}"),
        }
    }
}

/// A draw's shared value holds lists its vertex and fragment fns read by
/// index, with `Int32` keys and lengths, and only read (spec 15.3).
#[test]
fn draws_read_their_shared_lists() {
    let draw = |look: &str, body: &str| {
        format!(
            "use std.gpu\n\ntype Spot {{\n    position: (Float32, Float32, Float32, Float32)\n}}\n\ntype Look {{\n{look}\n}}\n\ngpu fragment fn paint(s: Spot, look: Look) -> (Float32, Float32, Float32, Float32) {{\n{body}\n}}\n\nfn main() {{}}\n"
        )
    };
    let cases = [
        (
            "    gain: Float32\n    xs: [Float32]",
            "    const i: Int32 = look.xs.len() - 1\n    (look.xs[i] * look.gain, 0.0, 0.0, 1.0)",
            "",
        ),
        (
            "    xs: [String]",
            "    (0.0, 0.0, 0.0, 1.0)",
            "at most 6 lists",
        ),
        (
            "    xs: [Float32]",
            "    const ys = look.xs\n    (0.0, 0.0, 0.0, 1.0)",
            "only reads its items",
        ),
    ];
    for (look, body, want) in cases {
        let found = first_error(&draw(look, body));
        match want {
            "" => assert_eq!(found, "", "{body}"),
            want => assert!(found.contains(want), "{body}\n gives: {found}"),
        }
    }
}

/// Each error of a kernel's subgroup calls (spec 15.8): only in a
/// kernel's own body, on an `Int32` or `UInt32` (a `Bool` for
/// `subgroup_all` and `subgroup_any`), one value. An empty text means
/// the program compiles.
#[test]
fn subgroup_calls_say_what_is_wrong() {
    let cases = [
        (
            "gpu kernel fn k(i: Int32, inout xs: [UInt32]) {\n    const s = gpu.subgroup_add(xs[i])\n    const m = gpu.subgroup_min(i) + gpu.subgroup_exclusive_add(1)\n    if gpu.subgroup_all(s > 0) and gpu.subgroup_any(m == 0) {\n        xs[i] = gpu.subgroup_max(s)\n    }\n}",
            "",
        ),
        (
            "gpu fn f(x: Int32) -> Int32 {\n    gpu.subgroup_add(x)\n}",
            "works only in a `gpu kernel fn`'s own body",
        ),
        (
            "fn g() -> Int32 {\n    gpu.subgroup_max(Int32(1))\n}",
            "works only in a `gpu kernel fn`'s own body",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Float32]) {\n    xs[i] = gpu.subgroup_add(xs[i])\n}",
            "works on `Int32`s and `UInt32`s",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    const b = gpu.subgroup_all(i)\n}",
            "expected",
        ),
        (
            "gpu kernel fn k(i: Int32, inout xs: [Int32]) {\n    xs[i] = gpu.subgroup_add(i, i)\n}",
            "takes one value",
        ),
    ];
    for (code, want) in cases {
        let src = format!("use std.gpu\n\n{code}\n\nfn main() {{}}\n");
        let found = first_error(&src);
        match want {
            "" => assert_eq!(found, "", "{code}"),
            want => assert!(found.contains(want), "{code}\n gives: {found}"),
        }
    }
}

/// Each error of a kernel's 64-bit atomics (spec 15.8): an `inout` list
/// of `Int`s or `UInt64`s that only atomics change, and 64-bit values made
/// only from literals, conversions of 32-bit numbers, shifts, `|` and `&`.
/// An empty text means the program compiles.
#[test]
fn atomics64_say_what_is_wrong() {
    let cases = [
        (
            "gpu kernel fn k(i: Int32, inout xs: [UInt64], inout ts: [Int]) {\n    const key = (UInt64(UInt32(i)) << 32) | 7\n    const old = gpu.atomic_max(xs[0], key)\n    const r = gpu.compare_exchange(ts[0], Int(i), 1)\n    if r.1 and old == 0 {\n        const _ = gpu.atomic_add(ts[1], Int(i) & 3)\n    }\n}",
            "",
        ),
        (
            "gpu kernel fn k(i: Int32, ts: [Int]) {\n    const _ = i\n}",
            "only `inout`",
        ),
        (
            "gpu kernel fn k(i: Int32, inout ts: [Int]) {\n    const t = ts[i]\n}",
            "an `Int` or a `UInt64` in a kernel is",
        ),
        (
            "gpu kernel fn k(i: Int32, inout ts: [Int]) {\n    ts[i] = 1\n}",
            "changed only by atomics",
        ),
        (
            "gpu kernel fn k(i: Int32, inout ts: [Int]) {\n    const _ = gpu.atomic_add(ts[0], Int(i) + 1)\n}",
            "an `Int` or a `UInt64` in a kernel is",
        ),
        (
            "gpu kernel fn k(i: Int32, inout ts: [UInt64]) {\n    const _ = gpu.atomic_add(ts[0], UInt64(i))\n}",
            "an `Int` or a `UInt64` in a kernel is",
        ),
    ];
    for (code, want) in cases {
        let src = format!("use std.gpu\n\n{code}\n\nfn main() {{}}\n");
        let found = first_error(&src);
        match want {
            "" => assert_eq!(found, "", "{code}"),
            want => assert!(found.contains(want), "{code}\n gives: {found}"),
        }
    }
}
