// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query type` for what the index doesn't hold (spec 13.2): a
//! built-in type, `kavach query type String`, with its members; and a
//! variable at a line, `kavach query type total:12`, with its type there,
//! narrowed where `is` narrows it (spec 2.15).

use kavach_driver::Compiled;
use kavach_resolver::DefKind;

/// The answer about `name` (a type's name, or `variable:line`) in the
/// compiled program `c`, or `None` when it names neither.
pub fn type_answer(c: &Compiled, file: &str, name: &str) -> Option<String> {
    if let Some((var, line)) = name.rsplit_once(':')
        && let Ok(line) = line.parse::<usize>()
    {
        return variable_at(c, file, var, line);
    }
    let lines = kavach_driver::type_member_lines(name, &c.resolution)?;
    Some(format!("{name} (built in)\n{}\n", lines.join("\n")))
}

/// The type of the variable `var` used or declared on line `line` of
/// `file`.
fn variable_at(c: &Compiled, file: &str, var: &str, line: usize) -> Option<String> {
    let res = &c.resolution;
    let on_line = |at: u32| {
        let (path, l) = c.location(at);
        path == file && l == line
    };
    let is_var = |d: usize| {
        res.defs[d].name == var
            && matches!(res.defs[d].kind, DefKind::Local { .. } | DefKind::Param)
    };
    // Its uses there, in order: the type at each, narrowed by `is` where
    // it is (`a` and then `String` in `if a is String { a.upper() }`).
    let mut uses: Vec<u32> = (res.uses.iter())
        .filter(|(at, d)| is_var(**d) && on_line(**at))
        .map(|(at, _)| *at)
        .collect();
    uses.sort_unstable();
    let mut types: Vec<String> = Vec::new();
    for at in uses {
        if let Some(ty) = c.expr_types.get(&(at, at + var.len() as u32)) {
            let shown = kavach_driver::show_type(ty, res);
            if types.last() != Some(&shown) {
                types.push(shown);
            }
        }
    }
    if types.is_empty() {
        let declared = (0..res.defs.len())
            .filter(|d| is_var(*d) && res.defs[*d].span.is_some_and(|s| on_line(s.start)))
            .find_map(|d| c.local_types.get(&d))?;
        types.push(kavach_driver::show_type(declared, res));
    }
    Some(format!("{var}: {}\n", types.join(", then ")))
}

#[cfg(test)]
mod tests {
    use super::type_answer;

    const SRC: &str = "fn main() {\n    const total = 3\n    const a: String | Int = \"x\"\n    if a is String {\n        print(a.upper())\n    }\n    print(total)\n}\n";

    fn answer(name: &str) -> Option<String> {
        let c = kavach_driver::compile(SRC, "main.kav", Default::default());
        assert!(!c.has_errors(), "{}", c.render());
        type_answer(&c, "main.kav", name)
    }

    #[test]
    fn a_variable_at_a_line_has_its_type_there() {
        assert_eq!(answer("total:2").as_deref(), Some("total: Int\n"));
        assert_eq!(answer("a:3").as_deref(), Some("a: String | Int\n"));
        // Narrowed by `is` (spec 2.15).
        assert_eq!(answer("a:5").as_deref(), Some("a: String\n"));
        // The check itself sees the union; a use after it, the member.
        let src =
            "fn main() {\n    const a: String | Int = 1\n    if a is String { print(a) }\n}\n";
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        assert_eq!(
            type_answer(&c, "main.kav", "a:3").as_deref(),
            Some("a: String | Int, then String\n")
        );
        assert_eq!(answer("total:5"), None);
    }

    #[test]
    fn a_built_in_type_lists_its_members() {
        let text = answer("String").expect("String is a type");
        assert!(text.starts_with("String (built in)\n"), "{text}");
        assert!(text.contains("\nupper() -> String\n"), "{text}");
        assert!(answer("Nope").is_none());
    }
}
