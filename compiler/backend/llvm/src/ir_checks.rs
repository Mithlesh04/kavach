// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! IR checks (docs/architecture/optimizer-review.md, section 8): small
//! programs built to IR, run through `opt -O3`, and checked for what an
//! optimization leaves. Each check shows that an optimization happens;
//! the differential test (`tools/cli/tests/passes_off.rs`) shows that it
//! changes nothing a program does. Skipped, saying so, when LLVM's tools
//! aren't installed.

/// `src` built to IR and optimized by `opt -O3`.
fn optimized(src: &str) -> Option<String> {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    assert!(!c.has_errors(), "{:?}", c.messages);
    let program = kavach_lower::lower(&c).expect("lowers");
    let ir = crate::emit(&program);
    let Some(bin) = crate::tools() else {
        eprintln!("LLVM's tools aren't installed: the IR check is skipped");
        return None;
    };
    // The IR goes in through standard input: tests running at once share
    // no file.
    let mut child = std::process::Command::new(bin.join("opt"))
        .args(["-O3", "-S", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || std::io::Write::write_all(&mut input, ir.as_bytes()));
    let opt = child.wait_with_output().unwrap();
    writer.join().unwrap().unwrap();
    let stderr = String::from_utf8_lossy(&opt.stderr);
    assert!(opt.status.success(), "{stderr}");
    Some(String::from_utf8(opt.stdout).unwrap())
}

/// The basic blocks of every function in `ir`: each block's lines and
/// the blocks it can go to next, numbered within its function.
fn blocks(ir: &str) -> Vec<Vec<(Vec<&str>, Vec<usize>)>> {
    let mut functions = Vec::new();
    let mut lines = ir.lines();
    while let Some(line) = lines.next() {
        if !line.starts_with("define ") {
            continue;
        }
        // Each block: its label and its lines.
        let mut found: Vec<(String, Vec<&str>)> = vec![(String::new(), Vec::new())];
        for line in lines.by_ref() {
            if line == "}" {
                break;
            }
            match line.split_once(':') {
                Some((label, _)) if !line.starts_with(' ') && !label.is_empty() => {
                    found.push((format!("%{label}"), Vec::new()));
                }
                _ => found.last_mut().unwrap().1.push(line),
            }
        }
        let index = |name: &str| found.iter().position(|(l, _)| l == name);
        let parsed = (found.iter())
            .map(|(_, body)| {
                let next = (body.iter())
                    .flat_map(|l| l.split("label ").skip(1))
                    .filter_map(|t| index(t.split([',', ' ', ']']).next().unwrap_or("")))
                    .collect();
                (body.clone(), next)
            })
            .collect();
        functions.push(parsed);
    }
    functions
}

/// Whether a call to `name` is left in a loop: in a block that can reach
/// itself again.
fn called_in_loop(ir: &str, name: &str) -> bool {
    let call = format!("@{name}(");
    blocks(ir).iter().any(|f| {
        (0..f.len()).any(|b| {
            if !f[b].0.iter().any(|l| l.contains(&call)) {
                return false;
            }
            let mut seen = vec![false; f.len()];
            let mut work = f[b].1.clone();
            while let Some(x) = work.pop() {
                if x == b {
                    return true;
                }
                if !std::mem::replace(&mut seen[x], true) {
                    work.extend(&f[x].1);
                }
            }
            false
        })
    })
}

/// A record passed two calls down (`main → outer → inner`): both calls
/// are inlined in KIR, the record is split, and none is made per round.
#[test]
fn a_record_passed_down_a_chain_of_calls_is_never_made() {
    let src = "type P {\n    x: Int\n    y: Int\n}\n\nfn inner(p: P) -> Int {\n    p.x * 2 + p.y\n}\n\nfn outer(p: P) -> Int {\n    inner(p) + 1\n}\n\nfn main() {\n    let t = 0\n    for i in 0..1000 {\n        t += outer(P(x: i, y: 3))\n    }\n    print(t)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(!ir.contains("@kv_record("), "{ir}");
}

/// `xs[i % xs.len()]` borrows `xs`: no count changes, so no path to
/// `kv_free`, in the loop.
#[test]
fn an_index_that_reads_its_list_borrows_it() {
    let mut src = String::from("fn weigh(xs: [Int], i: Int) -> Int {\n");
    for (k, v) in ["a", "b", "c", "d", "e", "f"].iter().enumerate() {
        src += &format!("    let {v} = xs[(i + {k}) % xs.len()]\n");
    }
    src += "    a * 3 + b * 5 + c * 7 + d * 11 + e * 13 + f * 17\n}\n\nfn main() {\n    let xs: [Int] = []\n    for i in 0..100 {\n        xs.push(i % 13)\n    }\n    let t = 0\n    for i in 0..1000 {\n        t += weigh(xs, i)\n    }\n    print(t)\n}\n";
    let Some(ir) = optimized(&src) else { return };
    assert!(!called_in_loop(&ir, "kv_free"), "{ir}");
}

/// `for x in xs { ys.push(x * k) }`: room is reserved once, the pushes are
/// plain stores, and the loop is vectorized. (A copy of the loop as
/// written stays, for a list that is shared or has a limit.)
#[test]
fn a_for_loop_that_pushes_reserves_first() {
    let src = "fn main() {\n    let xs: [Float] = []\n    for i in 0..1000 {\n        xs.push(Float(i))\n    }\n    let k = 2.5\n    let ys: [Float] = []\n    for x in xs {\n        ys.push(x * k)\n    }\n    print(ys[999])\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert_eq!(ir.matches("call void @kv_list_reserve(").count(), 2, "{ir}");
    assert!(ir.contains("fmul <2 x double>"), "{ir}");
}

/// A text constant read in a loop is made once, before it.
#[test]
fn a_text_constant_in_a_loop_is_made_once() {
    let src = "type Named {\n    name: String\n    n: Int\n}\n\nfn main() {\n    let t = 0\n    for i in 0..1000 {\n        let r = Named(name: \"a\", n: i)\n        t += r.n\n    }\n    print(t)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(ir.contains("@kv_str_new("), "{ir}");
    assert!(!called_in_loop(&ir, "kv_str_new"), "{ir}");
}

/// Reading a text field of what an interface value holds takes a
/// reference to the value inside and lets go of it with only reads
/// between: the pair cancels, so the read adds no path to `kv_free`
/// (the same program counting instead of reading has as many).
#[test]
fn a_retain_and_its_release_with_nothing_between_cancel() {
    let src = "interface Named {
    fn name(self) -> String
}

type Circle: Named {
    label: String
    fn name(self) -> String { \"circle\" }
}

type Square: Named {
    side: Float
    fn name(self) -> String { \"square\" }
}

fn main() {
    const shapes: [Named] = [Circle(label: \"c\"), Square(side: 2.0)]
    let t = 0
    for i in 0..1000 {
        for s in shapes {
            if s is Circle {
                t += s.label.len()
            }
        }
    }
    print(t)
}
";
    let frees = |src: &str| optimized(src).map(|ir| ir.matches("@kv_free(").count());
    let Some(reads) = frees(src) else { return };
    let counts = frees(&src.replace("s.label.len()", "1")).unwrap();
    assert_eq!(reads, counts);
}

/// Whether some loop has a way round that calls nothing whose name
/// starts with `prefix`: a cycle of blocks with no such call.
fn loops_without(ir: &str, prefix: &str) -> bool {
    let call = format!("@{prefix}");
    blocks(ir).iter().any(|f| {
        let calls: Vec<bool> = f
            .iter()
            .map(|b| b.0.iter().any(|l| l.contains(&call)))
            .collect();
        (0..f.len()).filter(|&b| !calls[b]).any(|b| {
            let mut seen = vec![false; f.len()];
            let mut work: Vec<usize> = f[b].1.iter().copied().filter(|&x| !calls[x]).collect();
            while let Some(x) = work.pop() {
                if x == b {
                    return true;
                }
                if !std::mem::replace(&mut seen[x], true) {
                    work.extend(f[x].1.iter().copied().filter(|&y| !calls[y]));
                }
            }
            false
        })
    })
}

/// `cells[i % 2].push(i)` on a list of lists empties the item and sets
/// it back: the sets are stored in place, the old item released, with
/// no runtime call on the way round (98 against Cranelift's 15 ns a push).
#[test]
fn setting_an_item_of_a_list_of_lists_calls_no_runtime() {
    let src = "fn main() {\n    let cells: [[Int]] = [[], []]\n    for i in 0..1000 {\n        cells[i % 2].push(i)\n    }\n    print(cells[1].len())\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(loops_without(&ir, "kv_rt"), "{ir}");
}

/// `std.vec`'s `Mat4<Float32>` products in a loop (spec 14.28): the
/// matrices split into numbers, no object is made, and LLVM multiplies
/// four `Float32`s at once. No multiply is fused with an add, so each
/// part is rounded as the interpreter rounds it.
#[test]
fn mat4_float32_products_use_vector_registers() {
    let src = "use std.vec

fn main() {
    const a = Float32(0.6)
    const b = Float32(0.8)
    const step = Mat4(
        c0: Vec4(x: a, y: b, z: 0.0, w: 0.0),
        c1: Vec4(x: -b, y: a, z: 0.0, w: 0.0),
        c2: Vec4(x: 0.0, y: 0.0, z: 1.0, w: 0.0),
        c3: Vec4(x: 0.5, y: 0.25, z: 0.0, w: 1.0),
    )
    let m: Mat4<Float32> = Mat4.identity()
    for _ in 0..1000 {
        m = step.product(m)
    }
    print(m @ Vec4(x: 1.0, y: 2.0, z: 3.0, w: 1.0))
}
";
    let Some(ir) = optimized(src) else { return };
    assert!(!called_in_loop(&ir, "kv_record"), "{ir}");
    assert!(ir.contains("fmul <4 x float>"), "{ir}");
    assert!(!ir.contains("fmuladd") && !ir.contains("@llvm.fma"), "{ir}");
}

/// `m[k] ?? 0` for an integer key probes the map's buckets in the loop
/// itself: the view is asked for once, before the loop, and the runtime
/// is called only on its slow path. `m[k] = v` is set in the loop too:
/// where the map's table is is asked once, before the loop, and only the
/// slow path calls the runtime (benchmarks/loops `sizedmaps`).
#[test]
fn an_integer_key_is_looked_up_in_the_loop_itself() {
    let src = "fn main() {\n    let m: {Int: Int} = {:}\n    for i in 0..1000 {\n        m[i] = i % 7\n    }\n    let t = 0\n    for i in 0..1000 {\n        t += m[i] ?? 0\n    }\n    print(t)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(ir.contains("@kv_map_int_view("), "{ir}");
    assert!(!called_in_loop(&ir, "kv_map_int_view"), "{ir}");
    // The loop's body probes: no call is on the way of a key found at
    // once (the slow path's call stays, in a block of its own).
    let lookups = ir.matches("call i64 @kv_map_get_int(").count();
    assert!(lookups >= 1, "{ir}");
    assert!(ir.contains("@kv_map_set_int("), "{ir}");
    assert!(!ir.contains("@kv_map_insert("), "{ir}");
    assert!(!ir.contains("call i64 @kv_map_set_int_here("), "{ir}");
    assert!(ir.contains("@kv_map_table_at("), "{ir}");
    assert!(!called_in_loop(&ir, "kv_map_table_at"), "{ir}");
}

/// `line.split(" ")` passes its separator as bytes: no text object is made
/// for it each time round the loop (benchmarks/arenas `tokens`).
#[test]
fn a_written_separator_makes_no_text_object() {
    let src = "fn main() {\n    let lines = [\"a b\", \"c d e\"]\n    let n = 0\n    for line in lines {\n        n += line.split(\" \").len()\n    }\n    print(n)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(called_in_loop(&ir, "kv_str_split_text"), "{ir}");
    assert!(!called_in_loop(&ir, "kv_str_new"), "{ir}");
}

/// Nor is a constant a text is compared with, by `==` or by `match`.
#[test]
fn a_compared_constant_makes_no_text_object() {
    let src = "fn kind(s: String) -> Int {\n    match s {\n        \"one\" | \"two\" => 1,\n        _ => if s != \"three\" { 2 } else { 3 },\n    }\n}\n\nfn main() {\n    let n = 0\n    for i in 0..1000 {\n        n += kind(`{i}`)\n    }\n    print(n)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(called_in_loop(&ir, "kv_str_same"), "{ir}");
    assert!(!called_in_loop(&ir, "kv_str_new"), "{ir}");
}
