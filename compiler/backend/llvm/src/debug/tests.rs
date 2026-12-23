// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;

fn program(src: &str) -> Program {
    let c = kavach_driver::compile(src, "lines.kav", Default::default());
    assert!(!c.has_errors(), "{:?}", c.messages);
    kavach_lower::lower(&c).expect("lowers")
}

/// Every instruction of every function gets a location, each function
/// a subprogram named as a crash report names it, and the locations
/// carry the program's lines.
#[test]
fn every_instruction_has_a_line() {
    let src = "fn fib(n: Int) -> Int {\n    if n < 2 {\n        return n\n    }\n    fib(n - 1) + fib(n - 2)\n}\n\nfn main() {\n    print(fib(20))\n}\n";
    let p = program(src);
    let ir = attach(&crate::emit(&p), &p);
    let mut inside = false;
    for line in ir.lines() {
        if line.starts_with("define ") {
            assert!(line.contains(" !dbg !"), "{line}");
            inside = true;
        } else if line == "}" {
            inside = false;
        } else if inside && line.starts_with("  ") {
            assert!(line.contains(", !dbg !"), "{line}");
        }
        assert!(!line.starts_with(MARK), "a marker is left: {line}");
    }
    assert!(ir.contains("!DISubprogram(name: \"fib\""), "{ir}");
    assert!(ir.contains("define internal i64 @\"fib\"("), "{ir}");
    assert!(!ir.contains("@kv_fn_"), "{ir}");
    // Kavach's `main` can't take the C `main`'s name.
    assert!(ir.contains("define i32 @main("), "{ir}");
    assert!(!ir.contains("@\"main\""), "{ir}");
    assert!(ir.contains("filename: \"lines.kav\""), "{ir}");
    assert!(ir.contains("!DILocation(line: 2,"), "{ir}");
    assert!(ir.contains("!llvm.dbg.cu = !{"), "{ir}");
}

/// The numbers already used (`!0` to `!6`, `!100`… for loops) are
/// left alone.
#[test]
fn the_metadata_numbers_follow_the_ones_used() {
    assert_eq!(
        first_free("!0 = !{}\n!5 = !{}\n!101 = distinct !{!101, !6}\n"),
        102
    );
    assert_eq!(first_free("define void @f() {\n}\n"), 0);
}

/// A combined line maps to its file and its line there.
#[test]
fn a_line_maps_to_its_file() {
    let file = |first, name: &str| File {
        first,
        dir: String::new(),
        name: name.into(),
        std: false,
    };
    let m = Meta {
        files: vec![file(1, "main.kav"), file(40, "orders.kav")],
        next: 0,
        text: String::new(),
        nodes: HashMap::new(),
        inlined: &[],
        subprograms: HashMap::new(),
        ty: 0,
        unit: 0,
        types: HashMap::new(),
        debug: false,
    };
    assert_eq!(m.place(3), (0, 3));
    assert_eq!(m.place(40), (1, 1));
    assert_eq!(m.place(45), (1, 6));
}
