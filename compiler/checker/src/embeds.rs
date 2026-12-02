// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `embed`, `embed_text` and `embed_dir` (spec 10.16): their types, and
//! each call's path, which must be written as text. The driver reads the
//! files, as only it knows where the program's files are.

use crate::checker::Checker;
use crate::ty::{Prim, Ty};
use kavach_ast::{Arg, Code, ExprKind, Span, StrPart};

/// What a call gives: `Bytes`, a `String`, or a folder's files.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EmbedKind {
    Bytes,
    Text,
    Dir,
}

/// One call of `embed`, `embed_text` or `embed_dir`.
#[derive(Clone, Debug)]
pub struct EmbedUse {
    pub kind: EmbedKind,
    /// The path, as written.
    pub path: String,
    /// The call's span, by which later stages find what was read.
    pub call: (u32, u32),
    /// The path's span, where a problem with the file is shown.
    pub at: Span,
}

impl Checker<'_> {
    /// `embed(path)`, `embed_text(path)` or `embed_dir(path)`.
    pub(crate) fn embed_call(&mut self, name: &str, args: &[Arg], span: Span) -> Ty {
        let (kind, ty) = match name {
            "embed" => (EmbedKind::Bytes, Ty::Prim(Prim::Bytes)),
            "embed_text" => (EmbedKind::Text, Ty::Prim(Prim::String)),
            _ => (
                EmbedKind::Dir,
                Ty::Map(
                    Box::new(Ty::Prim(Prim::String)),
                    Box::new(Ty::Prim(Prim::Bytes)),
                ),
            ),
        };
        let [arg] = args else {
            for a in args {
                self.value(&a.value, None);
            }
            self.error(
                span,
                Code::Arguments,
                format!("`{name}` takes one argument: the path (spec 10.16)"),
            );
            return ty;
        };
        if let Some(n) = &arg.name {
            self.error(
                n.span,
                Code::Arguments,
                format!("`{name}` takes the path alone, with no name (spec 10.16)"),
            );
        }
        let text = match &arg.value.kind {
            ExprKind::Str(parts) => (parts.iter())
                .map(|p| match p {
                    StrPart::Text(t) => Some(t.as_str()),
                    StrPart::Expr(_) => None,
                })
                .collect::<Option<String>>(),
            _ => None,
        };
        self.value(&arg.value, None);
        match text {
            Some(path) => self.embeds.push(EmbedUse {
                kind,
                path,
                call: (span.start, span.end),
                at: arg.value.span,
            }),
            None => self.error(
                arg.value.span,
                Code::EmbeddedFile, format!("`{name}` reads its file when the program is compiled: the path must be written as text, such as `{name}(\"assets/logo.png\")` (spec 10.16)"),
            ),
        }
        ty
    }
}
