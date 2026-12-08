// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Tagged literals (spec 10.15): a `literal` declaration's type and
//! checker, and each `sql"…"` or `` sql`…` ``, typed as its tag's type and
//! kept, with its text, for the checker to run on once the program is
//! checked. A tagged template's `{…}` are in `tagged_templates.rs`.

use crate::checker::{Checker, Shape};
use crate::ty::{Prim, Ty};
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::{DefId, DefKind};

/// A tag: the type its literals make, and the function checking them.
#[derive(Clone, Debug)]
pub(crate) struct LiteralTag {
    pub(crate) ty: Ty,
    pub(crate) check: Option<DefId>,
    /// The function writing a parameter's placeholder (`param`).
    pub(crate) param: Option<DefId>,
    /// The file the checker reads too (`schema`), and where it is named.
    pub(crate) schema: Option<(String, Span)>,
    /// `schema?`: a missing file is `""`.
    pub(crate) schema_optional: bool,
}

/// One tagged literal, for its tag's checker to run on when the program
/// is compiled.
#[derive(Clone, Debug)]
pub struct LiteralUse {
    pub tag: String,
    /// The checking function.
    pub check: DefId,
    /// The text, without the placeholders of a template's parameters.
    pub text: String,
    /// The string after the tag, quotes included.
    pub span: Span,
    /// The tag's `param` function: the literal's text then has `param(n)`
    /// in place of the n-th `{…}`, and its record a field `params`.
    pub param: Option<DefId>,
    /// The text between the `{…}`: one more piece than there are.
    pub pieces: Vec<String>,
    /// Each `{…}`, in order.
    pub holes: Vec<crate::tagged_templates::Hole>,
    /// The checker gives the literal's value (decision 0163).
    pub gives: bool,
    /// The tag's `schema` file, as written, and where the tag names it.
    pub schema: Option<(String, Span)>,
    /// `schema?`: a missing file reaches the checker as `""`.
    pub schema_optional: bool,
    /// That file's text, read by the driver from the root of the package
    /// the literal is in; `None` while unread, or when it can't be read.
    pub schema_text: Option<std::sync::Arc<str>>,
}

impl Checker<'_> {
    pub(crate) fn collect_literal(&mut self, l: &LiteralDecl) {
        let Some(&def) = self.decl.get(&l.name.span.start) else {
            return;
        };
        let ty = self.lower(&l.ty, None);
        let check = self.res.uses.get(&l.check.span.start).copied();
        let param = l
            .param
            .as_ref()
            .and_then(|p| self.res.uses.get(&p.span.start).copied());
        let schema = l.schema.clone();
        self.literal_tags.insert(
            def,
            LiteralTag {
                ty,
                check,
                param,
                schema,
                schema_optional: l.schema_optional,
            },
        );
    }

    /// The type is a record whose first field is its text; the checker
    /// takes the text (and with `schema`, the file's text) and gives
    /// `[LiteralProblem]`, using nothing.
    pub(crate) fn check_literal(&mut self, l: &LiteralDecl) {
        let Some(tag) = self
            .decl
            .get(&l.name.span.start)
            .and_then(|d| self.literal_tags.get(d))
            .cloned()
        else {
            return;
        };
        let holds_text = match &tag.ty {
            Ty::Adt(def, _) => matches!(
                self.types.get(def).map(|t| &t.shape),
                Some(Shape::Record(fields)) if fields.first().is_some_and(|f| f.ty == Ty::Prim(Prim::String))
            ),
            _ => false,
        };
        // A checker that gives the value (decision 0163): any type a
        // constant can hold, which needn't hold the text.
        let gives = self.gives_value(tag.check);
        if gives {
            self.check_value_tag(l, &tag.ty);
        } else if !holds_text {
            self.error(l.ty.span, Code::Check, format!("the tag `{}` makes a record whose first field is its text, a `String` (spec 10.15)", l.name.name));
        }
        let problems = Ty::List(Box::new(self.builtin_ty("LiteralProblem")));
        let fits = tag.check.and_then(|c| {
            (self.res.defs[c].kind == DefKind::Fn)
                .then(|| self.fns.get(&c).cloned())
                .flatten()
        });
        let texts = 1 + usize::from(tag.schema.is_some());
        let fits = fits.is_some_and(|sig| {
            sig.params.len() == texts
                && sig.params.iter().all(|p| p.ty == Ty::Prim(Prim::String))
                && match &sig.errors {
                    None => sig.ret == problems,
                    Some(errors) => *errors == problems && sig.ret == tag.ty,
                }
                && sig.uses.is_empty()
                && sig.generics.is_empty()
        });
        if !fits {
            let takes = match tag.schema {
                Some(_) => "text: String, schema: String",
                None => "text: String",
            };
            self.error(l.check.span, Code::Capability, format!("`{}` checks the text of `{}` literals: it must be `fn {}({takes}) -> [LiteralProblem]`, or `-> {} ! [LiteralProblem]` to give the value, with no `uses`, as it runs while the program is compiled (spec 10.15)", l.check.name, l.name.name, l.check.name, self.show(&tag.ty)));
        }
        if let Some(p) = l.param.as_ref().filter(|_| !gives) {
            self.check_param(l, p, &tag);
        }
    }

    /// `sql"…"`: a value of the tag's type, its text kept for the check.
    pub(crate) fn tagged(&mut self, tag: &Path, args: &[Arg]) -> Ty {
        let Some(last) = tag.segments.last() else {
            return Ty::Error;
        };
        let def = self.res.uses.get(&last.span.start).copied();
        let Some((def, found)) =
            def.and_then(|d| self.literal_tags.get(&d).cloned().map(|t| (d, t)))
        else {
            if def.is_some() {
                self.error(last.span, Code::TypeMismatch, format!("`{}` isn't a tag for literals: a package declares one with `literal` (spec 10.15)", last.name));
            }
            return Ty::Error;
        };
        let Some(arg) = args.first() else {
            return Ty::Error;
        };
        let parts: &[StrPart] = match &arg.value.kind {
            ExprKind::Str(parts) => parts,
            _ => &[],
        };
        let holes = if parts.iter().any(|p| matches!(p, StrPart::Expr(_))) {
            // Typed, so code generation knows the text is a `String`.
            self.expr_types
                .push((arg.value.span, Ty::Prim(Prim::String)));
            self.holes(&last.name, &found, parts)
        } else {
            self.value(&arg.value, Some(&Ty::Prim(Prim::String)));
            Vec::new()
        };
        let mut pieces = vec![String::new()];
        for p in parts {
            match (p, pieces.last_mut()) {
                (StrPart::Text(t), Some(piece)) => piece.push_str(t),
                _ => pieces.push(String::new()),
            }
        }
        if let Some(check) = found.check {
            self.literal_uses.push(LiteralUse {
                tag: self.res.defs[def].name.clone(),
                check,
                text: pieces.concat(),
                span: arg.value.span,
                param: found.param,
                pieces,
                holes,
                gives: self.gives_value(Some(check)),
                schema: found.schema.clone(),
                schema_optional: found.schema_optional,
                schema_text: None,
            });
        }
        found.ty
    }
}
