// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! KIR, the Kavach IR: a small, typed, structured form of a checked
//! program. Code generators read KIR, not the syntax tree. This crate
//! holds what lowering, the passes, the backends and the runtime share,
//! and depends on no other Kavach crate (decision 0164).

pub mod borrows;
pub mod by_value;
pub mod c_abi;
pub mod catalog;
mod encode;
pub mod inlined;
pub mod ir;
mod list_layout;
pub mod no_heap;
mod rt_op;
mod shape;
pub mod walk;

pub use encode::{decode_shapes, encode_shapes};
pub use ir::*;
pub use rt_op::RtOp;

/// The text, the constant and whether it asks for equality, when `l op r`
/// is `text == "constant"` or `!=`, either way round: native code reads
/// the constant where it is, with no text object made for it.
pub fn against_text<'e>(op: BinOp, l: &'e Expr, r: &'e Expr) -> Option<(&'e Expr, &'e str, bool)> {
    let yes = match op {
        BinOp::Eq => true,
        BinOp::Ne => false,
        _ => return None,
    };
    match (&l.kind, &r.kind) {
        _ if l.ty != r.ty => None,
        (_, ExprKind::Str(s)) => Some((l, s, yes)),
        (ExprKind::Str(s), _) => Some((r, s, yes)),
        _ => None,
    }
}

/// Whether a union shape named `name` is an inline union (spec 2.6): a
/// name no declared union has.
pub fn is_inline_union(name: &str) -> bool {
    name.contains(" | ")
}

/// The name of the record a sealed value is while running (spec 2.20,
/// decision 0169): its `value`, then its `key`. No declared type has it.
pub const SEALED: &str = "<sealed>";

/// The name of the record a range held in a value is while running
/// (spec 2.2): its `start`, its `end` and whether it is `inclusive`, as
/// written. The runtime prints it as `start..end` with the end left out,
/// as the interpreter does, and compares and hashes it so. No declared
/// type has the name.
pub const RANGE: &str = "<range>";

/// The name of a `partial` record's value while running (spec 2.24).
/// In native code the name goes on with the mask of the fields that can
/// be cleared, `<partial>5`, and the record's last field, `GIVEN`, is
/// the mask of the fields given or cleared. No declared type has it.
pub const PARTIAL: &str = "<partial>";

/// The last field of a `partial` record in native code (`PARTIAL`).
pub const GIVEN: &str = "<given>";

/// Whether `name` is a `partial` record's (`PARTIAL`).
pub fn is_partial(name: &str) -> bool {
    name.starts_with(PARTIAL)
}

/// The mask of the fields a `partial` record named `name` can clear.
pub fn clearable(name: &str) -> u64 {
    name.get(PARTIAL.len()..)
        .and_then(|m| m.parse().ok())
        .unwrap_or(0)
}

/// The type of the value inside a sealed value of shape `shape`, when it
/// is one: printing, `==`, ordering, hashing and JSON use only the value.
pub fn sealed_value(shape: &Shape) -> Option<Type> {
    match shape {
        Shape::Record { name, fields, .. } if name == SEALED => fields.first().map(|f| f.ty),
        _ => None,
    }
}

/// Set in a line number where a panic is about a secret: the running
/// program shows its values as `<secret>` (spec 8.7). The board's runtime
/// has the same number (`runtime/bare/src/show.rs`).
pub const SECRET_LINE: u32 = 1 << 30;

impl Program {
    /// The file, and the line in it, of line `line` of the whole program.
    pub fn location(&self, line: u32) -> (&str, u32) {
        let line = self.written(line);
        let mut files = self.path.lines().filter_map(|l| {
            let mut parts = l.split('\t');
            Some((parts.next()?.parse::<u32>().ok()?, parts.next()?))
        });
        match files.rfind(|(first, _)| *first <= line) {
            Some((first, path)) => (path, line - first + 1),
            None => ("?", line),
        }
    }

    /// `in_std` for many lines: the files are read once.
    pub fn std_lines(&self) -> impl Fn(u32) -> bool + use<> {
        let files: Vec<(u32, bool)> = (self.path.lines())
            .filter_map(|l| {
                let first = l.split('\t').next()?.parse().ok()?;
                Some((first, l.ends_with("\tstd")))
            })
            .collect();
        move |line| {
            let file = files.iter().rfind(|(first, _)| *first <= line);
            file.is_some_and(|(_, std)| *std)
        }
    }

    /// Whether line `line` of the whole program is in a standard library
    /// module (marked `std` in `path`).
    pub fn in_std(&self, line: u32) -> bool {
        let line = self.written(line);
        let mut files = self.path.lines().filter_map(|l| {
            let mut parts = l.split('\t');
            Some((
                parts.next()?.parse::<u32>().ok()?,
                parts.nth(1) == Some("std"),
            ))
        });
        files
            .rfind(|(first, _)| *first <= line)
            .is_some_and(|(_, std)| std)
    }
}

/// The functions of `std.crypto` (spec 14.19), in the order their number
/// (`RtOp::Crypto`'s operand `c`) gives.
pub const CRYPTO: [&str; 18] = [
    "sha256",
    "sha512",
    "hmac_sha256",
    "equal",
    "random_bytes",
    "token",
    "hash_password",
    "check_password",
    "ed25519_secret",
    "ed25519_public",
    "ed25519_sign",
    "p256_secret",
    "p256_public",
    "p256_sign",
    "aes_key",
    "encrypt",
    "decrypt",
    "sha384",
];

/// The system libraries a program links for the runtime parts it uses,
/// beyond those every program links: on Linux, `libudev` for gamepads
/// (decision 0113), named so the linker takes the file every system with
/// it has, not the development package's `.so`. Sound links nothing: ALSA
/// is loaded the first time a program plays or records (decision 0151).
pub fn system_libraries(program: &Program) -> Vec<String> {
    // Tracy's client is C++ (decision 0123): its standard library, which
    // Windows' linker finds by itself.
    let cxx = match () {
        _ if !program.tracy || cfg!(windows) => None,
        _ if cfg!(target_os = "macos") => Some("c++".to_string()),
        _ => Some("stdc++".to_string()),
    };
    if !cfg!(target_os = "linux") {
        return cxx
            .into_iter()
            .chain(c_variable_libraries(program))
            .collect();
    }
    let uses = |prefix: &str| {
        (program.functions.iter()).any(|f| {
            walk::any_in_block(&f.body, &mut |e| {
                matches!(&e.kind, ExprKind::Rt(op, _) if format!("{op:?}").starts_with(prefix))
            })
        })
    };
    let mut libs: Vec<String> = cxx.into_iter().collect();
    libs.extend(c_variable_libraries(program));
    if uses("Input") {
        libs.push(":libudev.so.1".to_string());
    }
    libs
}

/// The libraries of the C variables the program reads (spec 10.7),
/// linked as its C functions' are.
fn c_variable_libraries(program: &Program) -> Vec<String> {
    let mut libs = Vec::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            if let ExprKind::Rt(RtOp::CVariable, args) = &e.kind
                && let Some(ExprKind::Str(lib)) = args.get(1).map(|a| &a.kind)
            {
                libs.push(lib.clone());
            }
            false
        });
    }
    libs
}
