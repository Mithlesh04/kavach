// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A list or dict literal of several types given the type its error's
//! help line writes (spec 2.6): `let xs = ["a", 2]` made
//! `let xs: [String | Int] = ["a", 2]`. A mixed list is often a typo, so
//! the editor offers it and `kavach fix` leaves it.

use crate::fixes::Edit;
use kavach_ast::visit::{VisitMut, walk_file, walk_stmt};
use kavach_ast::*;
use kavach_driver::Compiled;

/// The fix for the help line of `message`, an error at byte `at` of a
/// file that starts at byte `base` of the source.
pub(crate) fn write_type(c: &Compiled, base: usize, message: &str, at: usize) -> Option<Edit> {
    let help = message.split("\nhelp: to hold ").nth(1)?;
    let line = help.split("write the type: `").nth(1)?;
    // Outside a `let` or `const` the line is the type alone.
    let (declared, ty) = line.split(" = …`").next()?.split_once(": ")?;
    let (word, name) = declared.split_once(' ')?;
    if !["let", "const"].contains(&word) {
        return None;
    }
    let mut find = Declared {
        at: (base + at) as u32,
        name,
        end: None,
    };
    walk_file(&mut find, &mut c.file.clone());
    let from = (find.end? as usize).checked_sub(base)?;
    Some(Edit {
        title: format!("Write the type `{ty}`"),
        from,
        to: from,
        text: format!(": {ty}"),
        safe: false,
    })
}

/// The innermost `let` or `const` of `name`, with no type, whose value
/// holds `at`: where its name ends.
struct Declared<'n> {
    at: u32,
    name: &'n str,
    end: Option<u32>,
}

impl VisitMut for Declared<'_> {
    fn stmt(&mut self, s: &mut Stmt) {
        if let StmtKind::Let {
            pattern,
            ty: None,
            value,
            ..
        } = &s.kind
            && matches!(&pattern.kind, PatternKind::Binding(id) if id.name == self.name)
            && value.span.start <= self.at
            && self.at < value.span.end
        {
            self.end = Some(pattern.span.end);
        }
        walk_stmt(self, s);
    }
}

#[cfg(test)]
mod tests {
    /// `src` after the fix for its first error, when it has one, and what
    /// is wrong with it then.
    fn fixed(src: &str) -> Option<(String, Vec<String>)> {
        let compile = |src: &str| kavach_driver::compile(src, "fix.kav", Default::default());
        let error = |m: &&kavach_driver::Message| m.severity == kavach_driver::Severity::Error;
        let c = compile(src);
        let m = c.messages.iter().find(error).expect("an error");
        let file = c.files.iter().find(|f| f.path == "fix.kav");
        let at = (m.span.start - file.expect("fix.kav").start) as usize;
        let e = crate::fixes::fix(&c, "fix.kav", src, &m.text, at)?;
        assert!(!e.safe, "a mixed list may be a typo: {}", e.title);
        let out = format!("{}{}{}", &src[..e.from], e.text, &src[e.to..]);
        let left = compile(&out);
        let left = left.messages.iter().filter(error);
        Some((out, left.map(|m| m.text.clone()).collect()))
    }

    /// The type goes after the name, and the program then compiles.
    #[test]
    fn a_mixed_literal_is_offered_its_type() {
        let cases = [
            ("let xs = [\"a\", 2]", "let xs: [String | Int] = ["),
            (
                "const ages = {\"a\": \"x\", \"b\": 2, \"c\": none}",
                "const ages: {String: String | Int | none} = {",
            ),
            ("const xs = [1, [2, 3]]", "const xs: [Json] = [1, [2, 3]]"),
        ];
        for (line, want) in cases {
            let name = if line.contains("ages") { "ages" } else { "xs" };
            let src = format!("fn main() {{\n    {line}\n    print({name})\n}}\n");
            let (out, left) = fixed(&src).expect("a fix");
            assert!(out.contains(want), "{out}");
            assert_eq!(left, [""; 0], "{out}");
        }
    }

    /// With no name to write a type after, and for numbers, whose help is
    /// another one, there is nothing to offer.
    #[test]
    fn no_type_is_offered_elsewhere() {
        for line in ["print([\"a\", 2])", "const xs = [1, 2.5]\n    print(xs)"] {
            let src = format!("fn main() {{\n    {line}\n}}\n");
            assert!(fixed(&src).is_none(), "{line}");
        }
    }
}
