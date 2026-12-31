// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Record patterns (spec 4.3): `Customer(name, age)` takes a record of
//! that type apart, binding its fields as a variant pattern does. Every
//! value of the type fits its shape; `coverage.rs` counts that.

use crate::checker::{Checker, Shape};
use crate::decl_info::FieldInfo;
use crate::ty::Ty;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_resolver::DefId;

impl Checker<'_> {
    /// `String => …`: a type alone where a pattern goes. A member of a
    /// union is named by its type after a name or `_` (spec 2.6).
    fn type_as_pattern(&mut self, p: &Pattern, name: &Ident, ty: &Ty) {
        let (name, shown) = (&name.name, self.show(ty));
        let holds = matches!(
            self.inf.resolve(ty),
            Ty::Union(..) | Ty::Builtin("Unknown", _)
        );
        let message = match holds {
            true => format!(
                "`{name}` is a type: as a member of `{shown}` it is written `_: {name}`, or `x: {name}` to give it a name (spec 2.6)"
            ),
            false => format!(
                "`{name}` is a type, not a pattern for this `{shown}`: write `_` for any value, or a name in small letters (spec 4.3)"
            ),
        };
        self.error(p.span, Code::WrongPlace, message);
    }

    /// Gives the names in record pattern `p` their types. `name` is the
    /// type's name as written, `def` the type, and `ty` the value matched
    /// (inside an optional, its present value).
    pub(crate) fn bind_record(
        &mut self,
        p: &Pattern,
        name: &Ident,
        def: DefId,
        fields: Option<&[FieldPattern]>,
        ty: &Ty,
    ) {
        let Some(Shape::Record(infos)) = self.types.get(&def).map(|t| t.shape.clone()) else {
            return self.type_as_pattern(p, name, ty);
        };
        let (instance, subst) = self.instance(def);
        if !self.inf.unify(ty, &instance) {
            let shown = self.show(ty);
            self.error(
                p.span,
                Code::Check,
                format!(
                    "`{0}(…)` matches only values of type `{0}`, but this value is `{shown}`",
                    name.name
                ),
            );
            return;
        }
        self.mixed_fields(fields.unwrap_or_default(), &infos);
        for (i, fp) in fields.unwrap_or_default().iter().enumerate() {
            // A bare name takes the field it names, else the one at its
            // place, as in a variant pattern.
            let by_name = |n: &str| infos.iter().find(|f| f.name == n);
            let info = match (&fp.name, &fp.pattern.kind) {
                (Some(n), _) => by_name(&n.name),
                (None, PatternKind::Binding(b)) => by_name(&b.name).or(infos.get(i)),
                (None, _) => infos.get(i),
            };
            let Some(info) = info else {
                let (code, message) = match &fp.name {
                    Some(n) => (
                        Code::NoField,
                        format!("`{}` has no field `{}`", name.name, n.name),
                    ),
                    None => (
                        Code::UnknownName,
                        format!("`{}` has no such field", name.name),
                    ),
                };
                let at = fp.name.as_ref().map_or(fp.pattern.span, |n| n.span);
                self.error(at, code, message);
                self.bind(&fp.pattern, &Ty::Error);
                continue;
            };
            // A field private to another module can't be named (10.1),
            // by its name or by its place.
            let named = fp.name.clone().unwrap_or_else(|| Ident {
                name: info.name.clone(),
                span: fp.pattern.span,
            });
            self.check_field_access(def, info, &named);
            let t = self.inf.subst(&info.ty, &subst);
            self.bind(&fp.pattern, &t);
            // Taken from a secret field, a name holds a secret (spec 8.7).
            if info.secret {
                for d in self.bound(&fp.pattern) {
                    self.secret_defs.insert(d);
                }
            }
        }
    }

    /// A pattern takes its fields by name or by place, not both (spec
    /// 4.3): a bare name that is one of `infos`' names takes that field,
    /// so beside a name taken by place it reads as either. An error when
    /// `fields` mix them; `_` and a literal name no field, so they may
    /// stand beside field names.
    pub(crate) fn mixed_fields(&mut self, fields: &[FieldPattern], infos: &[FieldInfo]) {
        let by_name = |fp: &FieldPattern| matches!(&fp.pattern.kind, PatternKind::Binding(b) if infos.iter().any(|f| f.name == b.name));
        let bare = || fields.iter().enumerate().filter(|(_, f)| f.name.is_none());
        let named = bare().find_map(|(_, f)| match &f.pattern.kind {
            PatternKind::Binding(b) if by_name(f) => Some(b.name.clone()),
            _ => None,
        });
        let placed =
            bare().find(|&(_, f)| !by_name(f) && matches!(f.pattern.kind, PatternKind::Binding(_)));
        if let (Some(name), Some((i, placed))) = (named, placed) {
            let place = i + 1;
            self.error(
                placed.pattern.span,
                Code::Arguments,
                format!("`{name}` takes the field of that name, and this takes field {place} by its place: write each field's name, as in `field: x`, or take them all by place (spec 4.3)"),
            );
        }
    }
}
