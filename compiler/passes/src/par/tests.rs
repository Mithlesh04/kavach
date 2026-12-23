// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::outline;
use kavach_kir::ir::*;
use std::collections::HashSet;

fn e(kind: ExprKind, ty: Type, line: u32) -> Expr {
    Expr { kind, ty, line }
}

/// `fn sum(xs: [Int]) -> Int { var total = 0; for x in xs { total += x }; total }`,
/// with the `for` on line 3.
fn sum() -> (Vec<Function>, Vec<Shape>) {
    let list = Type::Ref(0);
    let add = e(
        ExprKind::Binary(
            BinOp::Add,
            Box::new(e(ExprKind::Local(1), Type::I64, 3)),
            Box::new(e(ExprKind::Local(3), Type::I64, 3)),
        ),
        Type::I64,
        3,
    );
    let body = Block {
        stmts: vec![
            Stmt::Let(1, e(ExprKind::Int(0), Type::I64, 2)),
            Stmt::Let(2, e(ExprKind::Local(0), list, 3)),
            Stmt::ForEach {
                var: 3,
                index: 4,
                list: 2,
                body: Block {
                    stmts: vec![Stmt::Expr(e(
                        ExprKind::Assign(1, Box::new(add)),
                        Type::Unit,
                        3,
                    ))],
                    value: None,
                },
            },
        ],
        value: Some(Box::new(e(ExprKind::Local(1), Type::I64, 4))),
    };
    let f = Function {
        name: "sum".into(),
        params: vec![0],
        ret: Type::I64,
        locals: vec![list, Type::I64, list, Type::I64, Type::I64],
        names: Vec::new(),
        body,
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    (vec![f], vec![Shape::List(Type::I64)])
}

#[test]
fn a_walk_over_a_list_is_spread_only_when_written_on_cores() {
    // Another loop is `on cores`; this one, unmarked, stays on one core.
    for (lines, chunks) in [(vec![9], 0), (vec![3], 1)] {
        let (mut functions, mut shapes) = sum();
        outline(&mut functions, &mut shapes, &HashSet::from_iter(lines));
        assert_eq!(functions.len(), 1 + chunks);
    }
}

/// Whether lowering `src` spreads a loop over a grid's rows.
fn spreads_rows(src: &str) -> bool {
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    let p = kavach_lower::lower(&c).expect("lowers");
    p.functions.iter().any(|f| {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            matches!(e.kind, ExprKind::Rt(kavach_kir::RtOp::ParForRows, _))
        })
    })
}

/// `grid[row * w + col]` in `on cores for row` goes on all cores, the
/// rows counted by their items; a loop not written `on cores` doesn't.
#[test]
fn a_grids_rows_are_spread_when_written_on_cores() {
    let src = |place: &str, w: &str| {
        format!(
            "fn shade(w: Int, h: Int) -> [Int] {{
    let grid: [Int] = List.capacity(w * h)
    for _ in 0..w * h {{
        grid.push(0)
    }}
    {place}for row in 0..h {{
        for col in 0..{w} {{
            grid[row * {w} + col] = row + col
        }}
    }}
    return grid
}}

fn main() {{
    print(shade(300, 300).len())
}}
"
        )
    };
    assert!(spreads_rows(&src("on cores ", "w")));
    assert!(!spreads_rows(&src("", "w")));
}

/// `on cores for (i, x) in xs.enumerate()` writing `out[i]` goes on all
/// cores as the counted loop it is; a loop not written `on cores` doesn't.
#[test]
fn an_enumerate_loop_writing_its_slot_is_spread_when_written_on_cores() {
    let spreads = |place: &str| {
        let src = format!(
            "fn scale(xs: [Int]) -> [Int] {{\n    let out: [Int] = List.capacity(xs.len())\n    for _ in 0..xs.len() {{\n        out.push(0)\n    }}\n    {place}for (i, x) in xs.enumerate() {{\n        out[i] = x * 3 + i\n    }}\n    return out\n}}\n\nfn main() {{\n    print(scale([1, 2, 3]).len())\n}}\n"
        );
        let c = kavach_driver::compile(&src, "t.kav", Default::default());
        let p = kavach_lower::lower(&c).expect("lowers");
        p.functions.iter().any(|f| {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                matches!(e.kind, ExprKind::Rt(kavach_kir::RtOp::ParFor, _))
            })
        })
    };
    assert!(spreads("on cores "));
    assert!(!spreads(""));
}

/// `on cores` loops whose range ends at an expression (`0..n * 2`,
/// `0..xs.len()`) are spread as `0..n` is, a fill and a sum alike: the
/// end is worked out once, before the loop (spec 4.9).
#[test]
fn a_loop_ending_at_an_expression_is_spread() {
    let functions = |end: &str, place: &str| {
        let src = format!(
            "fn fill(n: Int, xs: [Int]) -> Int {{\n    let out: [Int] = []\n    for _ in 0..n * 2 {{\n        out.push(0)\n    }}\n    {place}for i in 0..{end} {{\n        out[i] = i * 3 % 7\n    }}\n    let total = 0\n    {place}for i in 0..{end} {{\n        total += i * 3 % 7\n    }}\n    return out[0] + total\n}}\n\nfn main() {{\n    const xs = [1, 2, 3]\n    print(fill(xs.len(), xs))\n}}\n"
        );
        let c = kavach_driver::compile(&src, "t.kav", Default::default());
        kavach_lower::lower(&c).expect("lowers").functions.len()
    };
    for end in ["n", "n * 2", "xs.len()"] {
        assert_eq!(functions(end, "on cores ") - functions(end, ""), 2, "{end}");
    }
}

/// Whether lowering `src` spreads a list's exact float sum (`exact.rs`):
/// a chunk with an exact sum of its own, merged at the call site.
fn spreads_exact(src: &str) -> bool {
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    let p = kavach_lower::lower(&c).expect("lowers");
    let chunk = p.functions.iter().any(|f| {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            matches!(e.kind, ExprKind::Rt(kavach_kir::RtOp::ExactNew, _))
        }) && f.name.ends_with("exact sum chunk")
    });
    let merged = p.functions.iter().any(|f| {
        kavach_kir::walk::any_in_block(&f.body, &mut |e| {
            matches!(e.kind, ExprKind::Rt(kavach_kir::RtOp::ExactMerge, _))
        })
    });
    assert_eq!(chunk, merged, "{src}");
    chunk
}

/// `on cores xs.sum(f)` of floats goes on all cores, each chunk with an
/// exact sum of its own (`exact.rs`), also when the lambda reads floats
/// from outside; a sum not written `on cores` doesn't.
#[test]
fn a_float_sum_is_spread_when_written_on_cores() {
    let spreads = |sum: &str| {
        spreads_exact(&format!(
            "fn total(xs: [Float], w: Float32) -> Float {{
    const k = xs[0]
    const j = xs[1]
    return {sum}
}}

fn main() {{
    print(total([0.1, 0.2, 0.3], 0.5))
}}
"
        ))
    };
    assert!(spreads("on cores xs.sum(x => x * 2.0)"));
    assert!(spreads("on cores(2) xs.sum(x => x)"));
    assert!(!spreads("xs.sum(x => x * 2.0)"));
    assert!(spreads("on cores xs.sum(x => x * k)"));
    assert!(spreads("on cores xs.sum(x => x * k + j - Float(w))"));
}

/// The items of a list of records, flat (only numbers) or not, are read
/// field by field: a float sum and a whole-number sum both spread, but
/// not a lambda that uses the item whole.
#[test]
fn a_sum_over_records_is_spread_when_written_on_cores() {
    let src = |fields: &str, sum: &str| {
        format!(
            "type Order {{
    price: Float
    qty: Int
{fields}}}

fn total(xs: [Order], rate: Float) -> Float {{
    return {sum}
}}

fn count(xs: [Order]) -> Int {{
    return on cores xs.sum(o => o.qty * 2)
}}

fn main() {{
    const xs = [Order(price: 1.5, qty: 2{extra})]
    print(total(xs, 0.5))
    print(count(xs))
}}
",
            extra = if fields.is_empty() {
                ""
            } else {
                ", name: \"a\""
            }
        )
    };
    let whole_spread = |src: &str| {
        let c = kavach_driver::compile(src, "t.kav", Default::default());
        let p = kavach_lower::lower(&c).expect("lowers");
        let whole =
            |f: &Function| f.name.ends_with("sum chunk") && !f.name.ends_with("exact sum chunk");
        p.functions.iter().any(whole)
    };
    for fields in ["", "    name: String\n"] {
        let s = src(
            fields,
            "on cores xs.sum(o => o.price * Float(o.qty) * rate)",
        );
        assert!(spreads_exact(&s), "{s}");
        assert!(whole_spread(&s), "{s}");
        let whole = src(fields, "on cores xs.sum(o => Float([o].len()))");
        assert!(!spreads_exact(&whole), "{whole}");
    }
}
