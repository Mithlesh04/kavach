// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `cli.parse<T>()` (spec 14.6): command-line options read from the
//! fields of record type `T`, or a command and its options read from the
//! variants of union type `T`.

use crate::interp::Interp;
use crate::value::{Eval, Field, Flow, Value};
use kavach_ast::{Field as FieldDecl, Span, TypeBody, TypeExpr, TypeKind, Variant};
use kavach_checker::Prim;
use kavach_runtime_core::Decimal;
use std::rc::Rc;

/// The option for field `name`: `dry_run` is `--dry-run`.
pub(crate) fn option(name: &str) -> String {
    name.replace('_', "-")
}

/// The command for variant `name`: `DryRun` is `dry-run`.
pub(crate) fn command(name: &str) -> String {
    let mut out = String::new();
    for (i, c) in name.chars().enumerate() {
        if c.is_uppercase() && i > 0 {
            out.push('-');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// A `Bool` or a `Bool?`: a flag, which takes no value (spec 14.6).
fn is_flag(t: &TypeExpr) -> bool {
    match &t.kind {
        TypeKind::Optional(inner) => is_flag(inner),
        TypeKind::Named { path, .. } => path.segments[0].name == "Bool",
        _ => false,
    }
}

/// The program's name in its usage: its package's in a project, as its
/// executable is named, or its file's (spec 14.6).
fn program(i: &Interp<'_>) -> String {
    let package = &i.c.config.package.name;
    if !package.is_empty() {
        return package.clone();
    }
    std::path::Path::new(&i.c.path)
        .file_stem()
        .map_or("program".into(), |s| s.to_string_lossy().to_string())
}

/// One line per option, with its type and default, indented by `indent`.
fn option_lines(i: &Interp<'_>, fields: &[FieldDecl], indent: usize) -> Vec<String> {
    let width = 26 - indent;
    fields
        .iter()
        .map(|f| {
            let name = format!("--{}", option(&f.name.name));
            let shown = if is_flag(&f.ty) {
                name
            } else {
                format!("{name} <{}>", i.text(f.ty.span).trim_end_matches('?'))
            };
            // A flag shows its default, not its type (spec 14.6).
            let note = match (&f.default, &f.ty.kind) {
                (Some(_), _) if f.is_secret => "(default <secret>)".into(),
                (Some(d), _) => format!("(default {})", i.text(d.span)),
                (None, TypeKind::Optional(_)) => "(optional)".into(),
                (None, _) if is_flag(&f.ty) => "(default false)".into(),
                (None, _) => "(required)".into(),
            };
            format!("{:indent$}{shown:<width$} {note}", "")
                .trim_end()
                .to_string()
        })
        .collect()
}

/// The usage text of a record of options, or of command `cmd`'s options.
pub(crate) fn usage(i: &Interp<'_>, cmd: Option<&str>, fields: &[FieldDecl]) -> String {
    let words = match cmd {
        Some(cmd) => format!("{} {cmd}", program(i)),
        None => program(i),
    };
    let mut lines = vec![format!("usage: {words} [options]")];
    lines.extend(option_lines(i, fields, 2));
    lines.join("\n")
}

/// The usage text of a union of commands: every command with its options.
pub(crate) fn commands_usage(i: &Interp<'_>, variants: &[Variant]) -> String {
    let mut lines = vec![format!("usage: {} <command> [options]", program(i))];
    for v in variants {
        lines.push(format!("  {}", command(&v.name.name)));
        lines.extend(option_lines(i, &v.fields, 4));
    }
    lines.join("\n")
}

/// The text given for each field, in field order (`"true"` for a flag),
/// or the problem with the arguments.
pub(crate) fn read_args(
    args: &[String],
    fields: &[FieldDecl],
) -> Result<Vec<Option<String>>, String> {
    let mut given: Vec<Option<String>> = vec![None; fields.len()];
    let mut rest = args.iter();
    while let Some(arg) = rest.next() {
        if arg == "--help" || arg == "-h" {
            return Err("help:".into());
        }
        let Some(word) = arg.strip_prefix("--") else {
            return Err(format!(
                "unexpected argument `{arg}`: options start with `--`"
            ));
        };
        let (name, inline) = match word.split_once('=') {
            Some((n, v)) => (n, Some(v.to_string())),
            None => (word, None),
        };
        let Some(i) = fields.iter().position(|f| option(&f.name.name) == name) else {
            return Err(format!("unknown option `--{name}`"));
        };
        let value = match (inline, is_flag(&fields[i].ty)) {
            (Some(v), _) => v,
            (None, true) => "true".into(),
            (None, false) => rest
                .next()
                .cloned()
                .ok_or(format!("--{name} needs a value"))?,
        };
        given[i] = Some(value);
    }
    Ok(given)
}

/// The variant the first argument names, or the problem.
pub(crate) fn read_command(args: &[String], variants: &[Variant]) -> Result<usize, String> {
    match args.first().map(String::as_str) {
        None => Err("missing command".into()),
        Some("--help" | "-h") => Err("help:".into()),
        Some(word) => variants
            .iter()
            .position(|v| command(&v.name.name) == word)
            .ok_or(format!("unknown command `{word}`")),
    }
}

/// `text` as a value of written type `t`, or `None` if it isn't one.
pub(crate) fn convert<'a>(i: &Interp<'a>, text: &str, t: &TypeExpr) -> Option<Value<'a>> {
    let t = match &t.kind {
        TypeKind::Optional(inner) => inner,
        _ => t,
    };
    let TypeKind::Named { path, .. } = &t.kind else {
        return None;
    };
    // `Int<range: 1..=6>`, with its own limits (spec 2.1).
    let own = i.c.numbers.wholes.get(&(t.span.start, t.span.end)).copied();
    let name = path.segments[0].name.as_str();
    let named = || Prim::from_name(name).or((name == "UInt").then_some(Prim::UInt64));
    Some(match own.or_else(named)? {
        Prim::String => i.str_value(text),
        Prim::Bool => Value::Bool(text.parse().ok()?),
        Prim::Float32 => Value::Float32(text.parse().ok()?),
        Prim::Float => Value::Float(text.parse().ok()?),
        Prim::Decimal => Value::Decimal(Decimal::parse(text)?),
        Prim::BigInt => Value::BigInt(Rc::new(text.parse().ok()?)),
        p if p.is_wide() => crate::wide::from_text(text, p).filter(|_| text.trim() == text)?,
        p => Value::Int(crate::ops::fits(text.parse().ok()?, p)?, p),
    })
}

/// A failed parse: the problem, then the usage. `--help` gives the usage
/// alone.
fn fail<'a>(message: String, usage: &str) -> Flow<'a> {
    let text = if message == "help:" {
        usage.to_string()
    } else {
        format!("{message}\n{usage}")
    };
    Flow::Fail(Value::BuiltinError(text.into()))
}

impl<'a> Interp<'a> {
    /// `cli.parse<T>()`: the program's arguments as `T` (spec 14.6).
    pub(crate) fn cli_parse(&mut self, generics: &'a [TypeExpr], span: Span) -> Eval<'a> {
        let def = generics.first().and_then(|t| match &t.kind {
            TypeKind::Named { path, .. } => {
                self.c.resolution.uses.get(&path.segments[0].span.start)
            }
            _ => None,
        });
        let decl = def.and_then(|d| self.records.get(d).or(self.unions.get(d)));
        let (Some(&def), Some(decl)) = (def, decl.copied()) else {
            return Err(self.panic("`cli.parse` needs a record or union type", span));
        };
        let args = self.args.clone();
        let params = (self.type_args_at(span)).map(|t| self.type_params(def, &t));
        let params = params.unwrap_or_default();
        match &decl.body {
            TypeBody::Record(r) => {
                let usage = usage(self, None, &r.fields);
                let read = |i: &mut Self| i.cli_fields(&args, &r.fields, &usage);
                let fields = self.knowing(params, read)?;
                let name = Rc::from(decl.name.name.as_str());
                let args = self.type_args_at(span);
                let life = self.life_for(def, &name, &fields, &args);
                let value = Value::Record {
                    def,
                    name,
                    fields,
                    args,
                    life,
                };
                self.check_invariants(&value, span)?;
                Ok(value)
            }
            TypeBody::Alias(_) => Err(self.panic("`cli.parse` needs a record or union type", span)),
            TypeBody::Union(variants) => {
                let v = &variants[read_command(&args, variants)
                    .map_err(|m| fail(m, &commands_usage(self, variants)))?];
                let usage = usage(self, Some(&command(&v.name.name)), &v.fields);
                let read = |i: &mut Self| i.cli_fields(&args[1..], &v.fields, &usage);
                let fields = self.knowing(params, read)?;
                let name = Rc::from(v.name.name.as_str());
                let args = self.type_args_at(span);
                let life = self.variant_life(def, &name, &fields, &args);
                Ok(Value::Variant {
                    union: def,
                    name,
                    fields,
                    args,
                    life,
                })
            }
        }
    }

    /// The fields read from `args`, with defaults filled in.
    fn cli_fields(
        &mut self,
        args: &[String],
        decls: &'a [FieldDecl],
        usage: &str,
    ) -> Result<Vec<Field<'a>>, Flow<'a>> {
        let given = read_args(args, decls).map_err(|m| fail(m, usage))?;
        let mut fields = Vec::new();
        for (f, value) in decls.iter().zip(given) {
            let name = option(&f.name.name);
            let value = match (value, &f.default, &f.ty.kind) {
                (Some(text), _, _) => convert(self, &text, &f.ty).ok_or_else(|| {
                    let written = self.text(f.ty.span);
                    let found = match f.is_secret {
                        true => "<secret>".to_string(),
                        false => format!("`{text}`"),
                    };
                    fail(format!("--{name} needs {written}, not {found}"), usage)
                })?,
                (None, Some(d), _) => self.eval(d)?,
                (None, None, TypeKind::Optional(_)) => Value::None,
                // A flag not given is off (spec 14.6).
                (None, None, _) if is_flag(&f.ty) => Value::Bool(false),
                (None, None, _) => return Err(fail(format!("missing --{name}"), usage)),
            };
            fields.push(Field::declared(f, value));
        }
        Ok(fields)
    }
}

#[cfg(test)]
mod tests {
    use super::{read_args, read_command};
    use kavach_ast::{Field, Ident, Path, Span, TypeExpr, TypeKind, Variant};

    fn named(name: &str) -> Ident {
        let span = Span { start: 0, end: 0 };
        Ident {
            name: name.into(),
            span,
        }
    }

    fn field(name: &str, ty: &str) -> Field {
        let span = Span { start: 0, end: 0 };
        let path = Path {
            segments: vec![named(ty)],
            span,
        };
        Field {
            name: named(name),
            ty: TypeExpr {
                kind: TypeKind::Named { path, args: vec![] },
                span,
            },
            json: Vec::new(),
            default: None,
            is_pub: true,
            is_read: false,
            is_secret: false,
            docs: vec![],
        }
    }

    /// Hostile arguments never panic `cli.parse<T>` (to-do item 11): each
    /// is read or refused with a message. Deterministic xorshift;
    /// `KAVACH_FUZZ_CASES` raises the count for a long run.
    #[test]
    fn hostile_arguments_never_panic() {
        let cases = std::env::var("KAVACH_FUZZ_CASES")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(400usize);
        let mut seed = 0x00C1_1A65_u64;
        let mut next = move || {
            seed ^= seed >> 12;
            seed ^= seed << 25;
            seed ^= seed >> 27;
            seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
        };
        const PIECES: &[&str] = &[
            "--",
            "--name",
            "--name=",
            "=",
            "-h",
            "--help",
            "--dry-run",
            "--count",
            "add-item",
            "show",
            "-1",
            "x",
            "é",
            "",
            "\u{0}",
            "99999999999999999999",
            "1e-2147483648",
            "--=",
        ];
        let fields = [
            field("name", "String"),
            field("dry_run", "Bool"),
            field("count", "Int"),
        ];
        let variants = [
            Variant {
                name: named("AddItem"),
                fields: fields.to_vec(),
                value: None,
            },
            Variant {
                name: named("Show"),
                fields: vec![],
                value: None,
            },
        ];
        for _ in 0..cases {
            let args: Vec<String> = (0..next() % 6)
                .map(|_| {
                    let mut arg = String::new();
                    for _ in 0..1 + next() % 3 {
                        arg.push_str(PIECES[(next() % PIECES.len() as u64) as usize]);
                    }
                    arg
                })
                .collect();
            if let Ok(given) = read_args(&args, &fields) {
                assert_eq!(given.len(), fields.len());
            }
            if let Ok(i) = read_command(&args, &variants) {
                let _ = read_args(&args[1..], &variants[i].fields);
            }
        }
    }
}
