// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `KAVACH_PASSES` turns off the speedups made while lowering too (spec
//! 10.11): each test lowers a program with every optional pass off and
//! with only its speedup on, and checks the code shows the plain
//! lowering in the first case and the speedup in the second.

use kavach_kir::RtOp;
use kavach_kir::ir::{Expr, ExprKind, Program, Type};
use kavach_passes::PassSet;

/// `src` lowered with the passes `passes` turns on.
fn lowered(src: &str, passes: &str) -> Program {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let set = PassSet::parse(passes).expect(passes);
    crate::lower::lower_passes(&c, &[], set).expect("lowers")
}

/// Whether any expression of `main` passes `test`.
fn in_main(p: &Program, test: impl Fn(&Expr) -> bool) -> bool {
    kavach_kir::walk::any_in_block(&p.functions[p.entry as usize].body, &mut |e| test(e))
}

/// Checks `sped_up` holds for `src` with only the speedup `name` on, and
/// not with every optional pass and speedup off.
fn switches(name: &str, src: &str, sped_up: impl Fn(&Program) -> bool) {
    assert!(
        sped_up(&lowered(src, &format!("none,+{name}"))),
        "{name} on"
    );
    assert!(!sped_up(&lowered(src, "none")), "{name} off");
}

fn main_of(body: &str) -> String {
    format!("fn main() {{\n{body}\n}}\n")
}

/// No call through a function value: the lambda was inlined.
fn inlined(p: &Program) -> bool {
    !in_main(p, |e| matches!(e.kind, ExprKind::CallValue(..)))
}

#[test]
fn lambdas_in_list_and_set_methods_are_called_when_off() {
    let failing = "type E = Big(n: Int)\n\nfn price(n: Int) -> Int ! E {\n    if n > 5 {\n        fail E.Big(n: n)\n    }\n    n * 10\n}\n\n";
    let named = "fn double(x: Int) -> Int {\n    x * 2\n}\n\n";
    for src in [
        main_of("    print([1, 2].map(x => x + 1))"),
        main_of("    print([\"ab\", \"abcd\"].filter(.len() > 3))"),
        main_of("    print(Set.of(3, 1).any(n => n > 2))"),
        format!(
            "{failing}{}",
            main_of("    print([1, 9].map(x => try price(x) + 1) catch _ => [])")
        ),
        format!("{named}{}", main_of("    print([1, 2].map(double))")),
    ] {
        switches("lambdas", &src, inlined);
    }
}

#[test]
fn a_map_put_back_in_its_variable_changes_it_in_place_only_when_on() {
    let src = main_of("    let ps = [1, 2]\n    ps = ps.map(x => x * 2)\n    print(ps)");
    switches("map_in_place", &src, |p| {
        in_main(p, |e| matches!(e.kind, ExprKind::Rt(RtOp::ListSet, _)))
    });
}

#[test]
fn sums_per_key_call_the_methods_when_off() {
    let src = main_of("    print([1, 2, 3].group_by(x => x % 2).map_values(g => g.sum(x => x)))");
    switches("group_sums", &src, |p| {
        !p.functions.iter().any(|f| f.name.contains("group_by"))
    });
}

#[test]
fn a_map_read_with_a_fallback_keeps_the_optional_when_off() {
    let src = main_of("    const m = {\"a\": 1}\n    print(m[\"a\"] ?? 0)");
    switches("get_or", &src, |p| {
        in_main(p, |e| matches!(e.kind, ExprKind::Rt(RtOp::MapGetOr, _)))
    });
}

#[test]
fn a_task_holds_the_whole_record_when_off() {
    let src = "type R {\n    flag: Bool\n    items: [Int]\n}\n\nfn work_on(f: Bool, n: Int) -> Int {\n    if f { n } else { 0 }\n}\n\nfn main() {\n    const r = R(flag: true, items: [1, 2])\n    const t = spawn cores {\n        work_on(r.flag, 5)\n    }\n    print(t.wait() catch 0)\n}\n";
    switches("task_fields", src, |p| {
        p.functions.iter().any(|f| {
            kavach_kir::walk::any_in_block(&f.body, &mut |e| {
                matches!(&e.kind, ExprKind::Rt(RtOp::TaskSpawn, args)
                    if matches!(&args[0].kind, ExprKind::Closure { captures, .. }
                        if captures.iter().map(|c| c.ty).eq([Type::Bool])))
            })
        })
    });
}

#[test]
fn a_list_added_to_a_variable_is_joined_and_put_back_when_off() {
    let src = main_of("    let xs = [1]\n    xs += [2, 3]\n    print(xs)");
    // Off, `xs = xs + [2, 3]`: the joined list, a block, is put back.
    switches("extend", &src, |p| {
        !in_main(
            p,
            |e| matches!(&e.kind, ExprKind::Assign(_, v) if matches!(v.kind, ExprKind::Block(_))),
        )
    });
}

/// A chain over a range joins whatever passes are on (spec 6.1): with
/// every one off, `map` over the range pushes onto no list.
#[test]
fn a_chain_over_a_range_builds_no_list_with_the_passes_off() {
    let src = main_of("    print((1..10_000_000_000).map(i => i % 7).find(x => x == 3))");
    let p = lowered(&src, "none");
    assert!(!in_main(&p, |e| matches!(
        e.kind,
        ExprKind::Rt(RtOp::ListPush, _)
    )));
}

/// The version check is the entry's first op (spec 10.5), whatever the
/// passes add at its start: `[log]` settings, the wrapper that waits for
/// tasks, stop points. A runtime library from another Kavach crashed on
/// the `[log]` settings before it (2026-12-10).
#[test]
fn the_version_check_comes_before_any_other_op() {
    let src = "use std.log\n\ntype Hit: LogEvent {\n    n: Int\n}\n\nfn work() {\n    for i in 0..3 {\n        log.info(Hit(n: i))\n    }\n}\n\nfn main() {\n    const t = spawn work()\n    t.cancel()\n    log.info(Hit(n: 9))\n}\n";
    for passes in ["", "none"] {
        let p = lowered(src, passes);
        let first = p.functions[p.entry as usize].body.stmts.first();
        let first = first.and_then(|s| match s {
            kavach_kir::ir::Stmt::Expr(e) => Some(&e.kind),
            _ => None,
        });
        assert!(
            matches!(first, Some(ExprKind::Rt(RtOp::CliVersion, _))),
            "{passes:?}: {first:?}"
        );
    }
}

#[test]
fn a_field_of_a_shared_value_is_read_whole_when_off() {
    let src = "type Pos {\n    x: Int\n}\n\ntype State {\n    pos: Pos\n    names: [String]\n}\n\nfn main() {\n    const s = Shared(State(pos: Pos(x: 4), names: [\"Anna\"]))\n    print(s.get().pos.x)\n}\n";
    // On, one op reads `pos.x` under the lock: path 1 then 1, plus one.
    let path = 1 | (1 << 16);
    switches("shared_fields", src, |p| {
        in_main(p, |e| {
            matches!(&e.kind, ExprKind::Rt(RtOp::SharedField, args)
                if matches!(args[1].kind, ExprKind::Int(n) if n == path))
        }) && !in_main(p, |e| matches!(e.kind, ExprKind::Rt(RtOp::SharedGet, _)))
    });
}

/// `update` gives the value it stored, with no `get` after it: with tasks
/// on several cores, a `get` copies the whole value once more (spec 6.2).
#[test]
fn update_reads_no_value_back_after_storing_it() {
    let src = main_of(
        "    const s = Shared([1])\n    s.update(xs => xs + [2])\n    print(s.update(xs => xs + [3]))",
    );
    for passes in ["", "none"] {
        let p = lowered(&src, passes);
        let gets = |e: &Expr| matches!(e.kind, ExprKind::Rt(RtOp::SharedGet, _));
        let mut n = 0;
        kavach_kir::walk::any_in_block(&p.functions[p.entry as usize].body, &mut |e| {
            n += usize::from(gets(e));
            false
        });
        assert_eq!(n, 2, "{passes:?}: one `get` for each `update`'s function");
    }
}
