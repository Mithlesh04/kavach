// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;

fn e(kind: ExprKind, ty: Type) -> Expr {
    Expr { kind, ty, line: 1 }
}

/// `let p = P(1, 2); let q = p; q.x = 7; keep = q.x + p.y` splits
/// both records away: no `Record`, `GetField` or `SetField` remains.
#[test]
fn unshared_records_become_locals() {
    let shapes = vec![Shape::Record {
        drop: false,
        columns: false,
        name: "P".into(),
        fields: vec![
            FieldShape {
                name: "x".into(),
                ty: Type::I64,
                secret: false,
                json: Vec::new(),
            },
            FieldShape {
                name: "y".into(),
                ty: Type::I64,
                secret: false,
                json: Vec::new(),
            },
        ],
    }];
    let rec = Type::Ref(0);
    let record = |a: i128, b: i128| {
        e(
            ExprKind::Record {
                variant: 0,
                fields: vec![
                    e(ExprKind::Int(a), Type::I64),
                    e(ExprKind::Int(b), Type::I64),
                ],
            },
            rec,
        )
    };
    let body = Block {
        stmts: vec![
            Stmt::Let(0, record(1, 2)),
            Stmt::Let(1, e(ExprKind::Local(0), rec)),
            Stmt::Expr(e(
                ExprKind::Assign(
                    1,
                    Box::new(e(
                        ExprKind::SetField(
                            Box::new(e(ExprKind::Local(1), rec)),
                            0,
                            Box::new(e(ExprKind::Int(7), Type::I64)),
                        ),
                        rec,
                    )),
                ),
                Type::Unit,
            )),
            Stmt::Let(
                2,
                e(
                    ExprKind::Binary(
                        BinOp::Add,
                        Box::new(e(
                            ExprKind::GetField(Box::new(e(ExprKind::Local(1), rec)), 0),
                            Type::I64,
                        )),
                        Box::new(e(
                            ExprKind::GetField(Box::new(e(ExprKind::Local(0), rec)), 1),
                            Type::I64,
                        )),
                    ),
                    Type::I64,
                ),
            ),
        ],
        value: None,
    };
    let mut f = Function {
        name: "t".into(),
        params: Vec::new(),
        ret: Type::Unit,
        locals: vec![rec, rec, Type::I64],
        names: Vec::new(),
        body,
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    scalarize(&mut f, &shapes, &std::collections::HashSet::new());
    // 3 originals, 2 field locals per record, and a temporary per
    // stored field (two building p, one for the `SetField` value).
    assert_eq!(f.locals.len(), 3 + 4 + 3);
    let heapy = kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        matches!(
            x.kind,
            ExprKind::Record { .. } | ExprKind::GetField(..) | ExprKind::SetField(..)
        )
    });
    assert!(!heapy, "no record operations stay behind");
}

/// A record passed to a call is kept whole, and a copy of it rebuilt
/// where needed.
#[test]
fn a_shared_record_stays_whole() {
    let shapes = vec![Shape::Record {
        drop: false,
        columns: false,
        name: "P".into(),
        fields: vec![FieldShape {
            name: "x".into(),
            ty: Type::I64,
            secret: false,
            json: Vec::new(),
        }],
    }];
    let rec = Type::Ref(0);
    let body = Block {
        stmts: vec![
            Stmt::Let(
                0,
                e(
                    ExprKind::Record {
                        variant: 0,
                        fields: vec![e(ExprKind::Int(1), Type::I64)],
                    },
                    rec,
                ),
            ),
            Stmt::Expr(e(
                ExprKind::Call(0, vec![e(ExprKind::Local(0), rec)]),
                Type::Unit,
            )),
        ],
        value: None,
    };
    let mut f = Function {
        name: "t".into(),
        params: Vec::new(),
        ret: Type::Unit,
        locals: vec![rec],
        names: Vec::new(),
        body,
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    scalarize(&mut f, &shapes, &std::collections::HashSet::new());
    assert_eq!(f.locals.len(), 1, "nothing split");
}

/// Locals 0 `total`; 1 the list; the loop writes `total += xs[0] + xs[2]`.
#[test]
fn a_fixed_list_read_at_constant_indexes_becomes_locals() {
    let lst = Type::Ref(0);
    let items = |line: u32| {
        (0..3)
            .map(|k| Expr {
                kind: ExprKind::Int(k),
                ty: Type::I64,
                line,
            })
            .collect::<Vec<_>>()
    };
    let read = |k: i128| Expr {
        kind: ExprKind::Index(
            Box::new(Expr {
                kind: ExprKind::Local(1),
                ty: lst,
                line: 1,
            }),
            Box::new(Expr {
                kind: ExprKind::Int(k),
                ty: Type::I64,
                line: 1,
            }),
        ),
        ty: Type::I64,
        line: 1,
    };
    let sum = Expr {
        kind: ExprKind::Binary(BinOp::Add, Box::new(read(0)), Box::new(read(2))),
        ty: Type::I64,
        line: 1,
    };
    let mut f = Function {
        name: "main".into(),
        params: vec![],
        ret: Type::Unit,
        locals: vec![Type::I64, lst],
        names: Vec::new(),
        body: Block {
            stmts: vec![
                Stmt::Let(
                    1,
                    Expr {
                        kind: ExprKind::List(items(1)),
                        ty: lst,
                        line: 1,
                    },
                ),
                Stmt::Expr(Expr {
                    kind: ExprKind::Assign(0, Box::new(sum)),
                    ty: Type::Unit,
                    line: 1,
                }),
            ],
            value: None,
        },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    };
    scalarize(
        &mut f,
        &[Shape::List(Type::I64)],
        &std::collections::HashSet::new(),
    );
    // 2 + 3 elements + 3 store temporaries.
    assert_eq!(f.locals.len(), 8);
    assert!(!kavach_kir::walk::any_in_block(&f.body, &mut |e| {
        matches!(e.kind, ExprKind::List(_) | ExprKind::Index(..))
    }));
}

/// Shapes: 0 `P { x, y: Int }`, 1 `[P]` (flat).
fn point_shapes() -> Vec<Shape> {
    let field = |name: &str| FieldShape {
        name: name.into(),
        ty: Type::I64,
        secret: false,
        json: Vec::new(),
    };
    vec![
        Shape::Record {
            drop: false,
            columns: false,
            name: "P".into(),
            fields: vec![field("x"), field("y")],
        },
        Shape::List(Type::Ref(0)),
    ]
}

fn local(l: Local, ty: Type) -> Expr {
    e(ExprKind::Local(l), ty)
}

fn x_plus_y(l: Local) -> Expr {
    let get = |k| {
        e(
            ExprKind::GetField(Box::new(local(l, Type::Ref(0))), k),
            Type::I64,
        )
    };
    e(
        ExprKind::Binary(BinOp::Add, Box::new(get(0)), Box::new(get(1))),
        Type::I64,
    )
}

fn function(locals: Vec<Type>, stmts: Vec<Stmt>) -> Function {
    Function {
        name: "t".into(),
        params: Vec::new(),
        ret: Type::Unit,
        locals,
        names: Vec::new(),
        body: Block { stmts, value: None },
        line: 1,
        fails: false,
        external: None,
        variadic: false,
    }
}

/// Whether any read of the locals in `ls` is left in `f`.
fn reads_any(f: &Function, ls: &[Local]) -> bool {
    kavach_kir::walk::any_in_block(
        &f.body,
        &mut |x| matches!(x.kind, ExprKind::Local(l) | ExprKind::Move(l) if ls.contains(&l)),
    )
}

/// `let p = xs[i]; let t = p.x + p.y` with `xs` a flat list: `p` is
/// split, each field read in the list's buffer (`xs[i].x`), so no
/// object is made for the item.
#[test]
fn an_item_of_a_flat_list_is_read_field_by_field() {
    let (rec, list) = (Type::Ref(0), Type::Ref(1));
    let item = e(
        ExprKind::Index(Box::new(local(0, list)), Box::new(local(2, Type::I64))),
        rec,
    );
    let mut f = function(
        vec![list, rec, Type::I64, Type::I64],
        vec![Stmt::Let(1, item), Stmt::Let(3, x_plus_y(1))],
    );
    scalarize(&mut f, &point_shapes(), &std::collections::HashSet::new());
    assert_eq!(f.locals.len(), 4 + 2);
    assert!(!reads_any(&f, &[1]));
    let mut fields = 0;
    kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        if let ExprKind::GetField(b, _) = &x.kind {
            assert!(matches!(b.kind, ExprKind::Index(..)), "a field of the item");
            fields += 1;
        }
        false
    });
    assert_eq!(fields, 2);
}

/// `let c = if flag { a } else { b }` between two split records splits
/// `c` too: each branch copies its fields.
#[test]
fn a_record_chosen_by_if_is_split() {
    let rec = Type::Ref(0);
    let build = |x, y| {
        let int = |v| e(ExprKind::Int(v), Type::I64);
        e(
            ExprKind::Record {
                variant: 0,
                fields: vec![int(x), int(y)],
            },
            rec,
        )
    };
    let arm = |l| Block {
        stmts: Vec::new(),
        value: Some(Box::new(local(l, rec))),
    };
    let chosen = e(
        ExprKind::If(Box::new(local(3, Type::Bool)), arm(0), arm(1)),
        rec,
    );
    let mut f = function(
        vec![rec, rec, rec, Type::Bool, Type::I64],
        vec![
            Stmt::Let(0, build(1, 2)),
            Stmt::Let(1, build(3, 4)),
            Stmt::Let(2, chosen),
            Stmt::Let(4, x_plus_y(2)),
        ],
    );
    scalarize(&mut f, &point_shapes(), &std::collections::HashSet::new());
    assert!(!reads_any(&f, &[0, 1, 2]));
    assert!(!kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        matches!(x.kind, ExprKind::Record { .. } | ExprKind::GetField(..))
    }));
}

/// `xs[i].x = 7` on a flat list: the item is taken into a local, split,
/// changed and stored back field by field; no `SetField` (a boxed copy)
/// is left.
#[test]
fn a_field_of_a_flat_item_is_set_without_a_copy() {
    let (rec, list) = (Type::Ref(0), Type::Ref(1));
    let item = e(
        ExprKind::Index(Box::new(local(0, list)), Box::new(local(1, Type::I64))),
        rec,
    );
    let changed = e(
        ExprKind::SetField(Box::new(item), 0, Box::new(e(ExprKind::Int(7), Type::I64))),
        rec,
    );
    let args = vec![local(0, list), local(1, Type::I64), changed];
    let set = e(ExprKind::Rt(RtOp::ListSet, args), list);
    let mut f = function(
        vec![list, Type::I64],
        vec![Stmt::Expr(e(
            ExprKind::Assign(0, Box::new(set)),
            Type::Unit,
        ))],
    );
    scalarize(&mut f, &point_shapes(), &std::collections::HashSet::new());
    assert!(f.locals.len() > 3, "the item's local is split");
    assert!(!kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        matches!(x.kind, ExprKind::SetField(..))
    }));
}

/// `let s = Seg(a: P(1, 2), b: P(3, 4)); let n = s.b.x + Seg(…).a.y`:
/// a record of records splits a level a round, down to numbers, and the
/// field of a record made in place gets a local that splits too.
#[test]
fn a_record_of_records_splits_into_numbers() {
    let mut shapes = point_shapes();
    let part = |name: &str| FieldShape {
        name: name.into(),
        ty: Type::Ref(0),
        secret: false,
        json: Vec::new(),
    };
    shapes.push(Shape::Record {
        drop: false,
        columns: false,
        name: "Seg".into(),
        fields: vec![part("a"), part("b")],
    });
    let (p, seg) = (Type::Ref(0), Type::Ref(2));
    let int = |n| e(ExprKind::Int(n), Type::I64);
    let point = |a, b| {
        e(
            ExprKind::Record {
                variant: 0,
                fields: vec![int(a), int(b)],
            },
            p,
        )
    };
    let segment = |k| {
        e(
            ExprKind::Record {
                variant: 0,
                fields: vec![point(k, 2), point(3, 4)],
            },
            seg,
        )
    };
    let get = |x: Expr, k, ty| e(ExprKind::GetField(Box::new(x), k), ty);
    let sum = e(
        ExprKind::Binary(
            BinOp::Add,
            Box::new(get(get(local(0, seg), 1, p), 0, Type::I64)),
            Box::new(get(get(segment(5), 0, p), 1, Type::I64)),
        ),
        Type::I64,
    );
    let mut f = function(
        vec![seg, Type::I64],
        vec![Stmt::Let(0, segment(1)), Stmt::Let(1, sum)],
    );
    scalarize(&mut f, &shapes, &std::collections::HashSet::new());
    assert!(!reads_any(&f, &[0]));
    assert!(!kavach_kir::walk::any_in_block(&f.body, &mut |x| {
        matches!(x.kind, ExprKind::Record { .. } | ExprKind::GetField(..))
    }));
}
