// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `print` of values kept by value (`by_value.rs`), as spec 1.11 shows
//! them: `Point(x: 1, y: 2)`, `(3, true)`, `Odd`, `Line(len: 4)`,
//! `none`. A record's parts are printed one after another; a union or an
//! optional chooses its form while the program runs, so the `print` is
//! written once for each form, under an `if` on its variant.

use super::Rewriter;
use crate::{BinOp, Block, Expr, ExprKind as K, PrintPart, Shape, Stmt, Type};

/// The most `print` statements one `print` may become.
const FORMS: usize = 64;

enum Piece {
    Text(String),
    Value(Expr),
    /// Each form with the condition that chooses it; the last has none.
    Choice(Vec<(Option<Expr>, Vec<Piece>)>),
}

impl Rewriter<'_, '_> {
    pub(super) fn print(&mut self, parts: &[PrintPart], out: &mut Vec<Stmt>) {
        let mut pieces = Vec::new();
        for p in parts {
            match p {
                PrintPart::Text(t) => pieces.push(Piece::Text(t.clone())),
                PrintPart::Value(e) if self.layouts.split(e.ty) => {
                    let leaves = self.agg(e, out);
                    pieces.extend(self.pieces(e.ty, &leaves, false));
                }
                PrintPart::Value(e) => pieces.push(Piece::Value(self.scalar(e))),
            }
        }
        let line = self.line;
        let mut forms = 0;
        let stmts = emit(Vec::new(), &pieces, &mut forms);
        if forms > FORMS {
            self.problem(
                line,
                "a `print` of more forms of unions and optionals than a board prints yet",
            );
        }
        out.extend(stmts);
    }

    /// How a value of type `t`, with these leaves, prints; `inside` a
    /// record or tuple, a `Char` is quoted.
    fn pieces(&mut self, t: Type, leaves: &[Expr], inside: bool) -> Vec<Piece> {
        let Some(shape) = self.layouts.shape(t) else {
            let value = Piece::Value(leaves[0].clone());
            return match (t, inside) {
                (Type::Char, true) => vec![text("'"), value, text("'")],
                _ => vec![value],
            };
        };
        match shape {
            Shape::Record { name, fields, .. } => {
                let parts = fields
                    .iter()
                    .map(|f| (f.name.clone(), f.ty, f.secret))
                    .collect();
                self.fields(t, name, parts, leaves)
            }
            Shape::Tuple(items) => {
                let mut out = vec![text("(")];
                for (i, item) in items.iter().enumerate() {
                    if i > 0 {
                        out.push(text(", "));
                    }
                    let (at, n) = self.layouts.field(t, i as u32, *item).unwrap_or((0, 0));
                    out.extend(self.pieces(*item, &leaves[at..at + n], true));
                }
                out.push(text(")"));
                out
            }
            Shape::Optional(inner) => {
                let present = leaves[0].clone();
                let value = self.pieces(*inner, &leaves[1..], inside);
                vec![Piece::Choice(vec![
                    (Some(present), value),
                    (None, vec![text("none")]),
                ])]
            }
            Shape::Union { variants, .. } => {
                let mut forms = Vec::new();
                for (v, variant) in variants.iter().enumerate() {
                    let parts = (variant.fields.iter())
                        .map(|f| (f.name.clone(), f.ty, f.secret))
                        .collect();
                    let form = self.fields(t, &variant.name, parts, leaves);
                    let line = leaves[0].line;
                    let v = Expr {
                        kind: K::Int(v as i128),
                        ty: Type::I64,
                        line,
                    };
                    let tag = Box::new(leaves[0].clone());
                    let is = Expr {
                        kind: K::Binary(BinOp::Eq, tag, Box::new(v)),
                        ty: Type::Bool,
                        line,
                    };
                    forms.push((Some(is), form));
                }
                if let Some(last) = forms.last_mut() {
                    last.0 = None;
                }
                vec![Piece::Choice(forms)]
            }
            _ => vec![text("?")],
        }
    }

    /// `Name(a: 1, b: 2)`, or `Name` for none.
    fn fields(
        &mut self,
        t: Type,
        name: &str,
        fields: Vec<(String, Type, bool)>,
        leaves: &[Expr],
    ) -> Vec<Piece> {
        if fields.is_empty() {
            return vec![text(name)];
        }
        let mut out = vec![text(&format!("{name}("))];
        for (i, (field, ty, secret)) in fields.into_iter().enumerate() {
            let sep = if i > 0 { ", " } else { "" };
            out.push(text(&format!("{sep}{field}: ")));
            if secret {
                out.push(text("<secret>"));
                continue;
            }
            let (at, n) = self.layouts.field(t, i as u32, ty).unwrap_or((0, 0));
            out.extend(self.pieces(ty, &leaves[at..at + n], true));
        }
        out.push(text(")"));
        out
    }
}

fn text(t: &str) -> Piece {
    Piece::Text(t.to_string())
}

/// The `print` statements for `done`, then `rest`: one `print`, or an
/// `if` for each choice.
fn emit(mut done: Vec<PrintPart>, rest: &[Piece], forms: &mut usize) -> Vec<Stmt> {
    for (i, piece) in rest.iter().enumerate() {
        match piece {
            Piece::Text(t) => match done.last_mut() {
                Some(PrintPart::Text(last)) => last.push_str(t),
                _ => done.push(PrintPart::Text(t.clone())),
            },
            Piece::Value(e) => done.push(PrintPart::Value(e.clone())),
            Piece::Choice(alts) => {
                if *forms > FORMS {
                    return Vec::new();
                }
                return choose(&done, alts, &rest[i + 1..], forms);
            }
        }
    }
    *forms += 1;
    vec![Stmt::Print(done)]
}

fn choose(
    done: &[PrintPart],
    alts: &[(Option<Expr>, Vec<Piece>)],
    rest: &[Piece],
    forms: &mut usize,
) -> Vec<Stmt> {
    let Some(((cond, form), others)) = alts.split_first() else {
        return Vec::new();
    };
    let mut then = Vec::new();
    for p in form {
        then.push(copy(p));
    }
    then.extend(rest.iter().map(copy));
    let stmts = emit(done.to_vec(), &then, forms);
    let Some(cond) = cond else {
        return stmts;
    };
    let line = cond.line;
    let otherwise = choose(done, others, rest, forms);
    vec![Stmt::Expr(Expr {
        kind: K::If(
            Box::new(cond.clone()),
            Block { stmts, value: None },
            Block {
                stmts: otherwise,
                value: None,
            },
        ),
        ty: Type::Unit,
        line,
    })]
}

fn copy(p: &Piece) -> Piece {
    match p {
        Piece::Text(t) => Piece::Text(t.clone()),
        Piece::Value(e) => Piece::Value(e.clone()),
        Piece::Choice(alts) => Piece::Choice(
            alts.iter()
                .map(|(c, ps)| (c.clone(), ps.iter().map(copy).collect()))
                .collect(),
        ),
    }
}
