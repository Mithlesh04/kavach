// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `match` patterns compiled: names, `_`, and variants with patterns for
//! their fields, `Look.Paint(fill)`, with what `match_into` asks of each
//! answered once: which name a binding declares, whether a name is a
//! variant, of which type. A value is first tested, with nothing copied,
//! then bound in the order `match_into` binds it. Any other pattern is
//! `match_into`'s.

use crate::fields::Field;
use crate::interp::Interp;
use crate::value::Value;
use kavach_ast::{Pattern, PatternKind};
use kavach_resolver::{DefId, DefKind};

/// A pattern compiled.
pub(super) enum Pat<'a> {
    /// `_`.
    Any,
    /// A name, and what it declares.
    Bind(Option<DefId>),
    /// A variant named `name`, only of type `of` when it was written with
    /// its type (`FsError.Denied`), and its fields' patterns.
    Variant {
        name: &'a str,
        of: Option<DefId>,
        fields: Vec<FieldPat<'a>>,
    },
    /// An arm's several patterns (spec 4.3).
    AnyOf(Vec<Pat<'a>>),
}

/// A field's pattern: the field it names, or a bare name that may name
/// one, else the field at its place.
pub(super) struct FieldPat<'a> {
    named: Option<&'a str>,
    bare: Option<&'a str>,
    pat: Pat<'a>,
}

impl<'a> Interp<'a> {
    /// `p` compiled, or `None` for a pattern `match_into` matches.
    pub(super) fn pat(&self, p: &'a Pattern) -> Option<Pat<'a>> {
        Some(match &p.kind {
            PatternKind::Wildcard => Pat::Any,
            PatternKind::Binding(id) => Pat::Bind(self.decl.get(&id.span.start).copied()),
            PatternKind::Variant { path, fields } => {
                let last = path.segments.last()?;
                let res = &self.c.resolution;
                let kind = self.use_at(last.span.start).map(|d| res.defs[d].kind);
                let is_variant = matches!(kind, Some(DefKind::Variant { .. }))
                    || res.ambiguous.contains_key(&last.span.start);
                if !is_variant {
                    return None;
                }
                let of = match kind {
                    Some(DefKind::Variant { of }) if path.segments.len() > 1 => Some(of),
                    _ => None,
                };
                let fields = (fields.as_deref().unwrap_or_default().iter())
                    .map(|f| {
                        let bare = match &f.pattern.kind {
                            PatternKind::Binding(b) => Some(b.name.as_str()),
                            _ => None,
                        };
                        Some(FieldPat {
                            named: f.name.as_ref().map(|n| n.name.as_str()),
                            bare,
                            pat: self.pat(&f.pattern)?,
                        })
                    })
                    .collect::<Option<_>>()?;
                Pat::Variant {
                    name: last.name.as_str(),
                    of,
                    fields,
                }
            }
            PatternKind::AnyOf(all) => {
                Pat::AnyOf(all.iter().map(|p| self.pat(p)).collect::<Option<_>>()?)
            }
            _ => return None,
        })
    }

    /// Binds what `p`, which matches `v`, takes from it, adding each
    /// name to `bound`, as `bind_all` binds them.
    pub(super) fn bind_pat(&mut self, p: &Pat<'a>, v: &Value<'a>, bound: &mut Vec<DefId>) {
        match (p, v) {
            (Pat::Any, _) | (Pat::Bind(None), _) => {}
            (Pat::Bind(Some(def)), v) => {
                self.frame().vars.insert(*def, v.copied());
                bound.push(*def);
            }
            (Pat::AnyOf(all), v) => {
                if let Some(p) = all.iter().find(|p| p.test(v)) {
                    self.bind_pat(p, v, bound);
                }
            }
            (Pat::Variant { .. }, Value::Context(_, inner)) => self.bind_pat(p, inner, bound),
            (Pat::Variant { .. }, Value::Member(_, inner)) => self.bind_pat(p, inner, bound),
            (Pat::Variant { fields, .. }, Value::Variant { fields: values, .. }) => {
                for (at, f) in fields.iter().enumerate() {
                    if let Some(field) = f.field(values, at) {
                        self.bind_pat(&f.pat, &field.value, bound);
                    }
                }
            }
            _ => {}
        }
    }
}

impl<'a> Pat<'a> {
    /// Whether `v` matches, as `match_into` finds it.
    pub(super) fn test(&self, v: &Value<'a>) -> bool {
        match (self, v) {
            (Pat::Any | Pat::Bind(_), _) => true,
            (Pat::AnyOf(all), v) => all.iter().any(|p| p.test(v)),
            (Pat::Variant { .. }, Value::Context(_, inner)) => self.test(inner),
            (Pat::Variant { .. }, Value::Member(_, inner)) => self.test(inner),
            (
                Pat::Variant { name, of, fields },
                Value::Variant {
                    union,
                    name: made,
                    fields: values,
                },
            ) => {
                of.is_none_or(|of| of == *union)
                    && **made == **name
                    && (fields.iter().enumerate())
                        .all(|(at, f)| f.field(values, at).is_some_and(|x| f.pat.test(&x.value)))
            }
            _ => false,
        }
    }
}

impl<'a> FieldPat<'a> {
    /// The field this pattern takes, as `match_fields` finds it.
    fn field<'v>(&self, values: &'v [Field<'a>], at: usize) -> Option<&'v Field<'a>> {
        let name = match (self.named, self.bare) {
            (Some(n), _) => Some(n),
            (None, Some(b)) if values.iter().any(|f| *f.name == *b) => Some(b),
            _ => None,
        };
        match name {
            Some(n) => values.iter().find(|f| *f.name == *n),
            None => values.get(at),
        }
    }
}

#[cfg(test)]
mod tests {
    /// Variants matched by compiled patterns: a field by its name, by a
    /// bare name that names it, by its place, nested, and with a guard.
    #[test]
    fn compiled_patterns_match_as_match_into_does() {
        let src = "type Fill = Solid(color: String) | Mix(from: String, to: String)\n\ntype Look = Paint(fill: Fill) | Edge(width: Float) | Shadow(blur: Float, inset: Bool)\n\nfn describe(look: Look) -> String {\n    match look {\n        Look.Paint(fill: Fill.Solid(color)) => `solid {color}`,\n        Look.Paint(Fill.Mix(from, to: end)) => `mix {from} to {end}`,\n        Look.Edge(width) if width > 2.0 => \"wide edge\",\n        Look.Edge(_) => \"edge\",\n        Look.Shadow(inset, blur) => `shadow {blur} {inset}`,\n    }\n}\n\nfn main() {\n    const looks = [\n        Look.Paint(fill: Fill.Solid(color: \"red\")),\n        Look.Paint(fill: Fill.Mix(from: \"Paris\", to: \"Lisbon\")),\n        Look.Edge(width: 3.0),\n        Look.Edge(width: 1.0),\n        Look.Shadow(blur: 4.0, inset: true),\n    ]\n    for _ in 0..2 {\n        for look in looks {\n            print(describe(look))\n        }\n    }\n}\n";
        let program = kavach_driver::compile(src, "pats.kav", Default::default());
        let once = "solid red\nmix Paris to Lisbon\nwide edge\nedge\nshadow 4.0 true\n";
        assert_eq!(crate::run(&program).stdout, once.repeat(2));
    }
}
