// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Lowering reads the checker's type for every expression it lowers: a
//! missing one is an error at its line, never a silent `()`.

use super::NO_TYPE;
use crate::lower::lower;

fn checked(src: &str) -> kavach_driver::Compiled {
    let c = kavach_driver::compile(src, "t.kav", Default::default());
    assert!(!c.has_errors(), "{}", c.render());
    c
}

#[test]
fn statements_the_parser_writes_for_us_have_a_type() {
    // An optional call on a line of its own (spec 2.7) and a block given
    // to a call (4.8): the checker gives both `()`.
    let src = "use std.random

type Log {
    name: String

    fn say(self, text: String) {
        print(`{self.name}: {text}`)
    }
}

fn main() uses Random {
    const l: Log? = Log(name: \"app\")
    l?.say(\"hi\")
    random.seeded(7) {
        print(random.int(1, 6))
    }
}
";
    if let Err(u) = lower(&checked(src)) {
        panic!("line {}: {}", u.line, u.feature);
    }
}

#[test]
fn a_missing_type_stops_lowering_at_its_line() {
    let src = "fn main() {\n    const total = 1 + 2\n    print(total)\n}\n";
    let mut c = checked(src);
    let start = src.find("1 + 2").unwrap() as u32;
    assert!(c.expr_types.remove(&(start, start + 5)).is_some());
    let u = lower(&c).err().expect("an error");
    assert_eq!((u.feature.as_str(), u.line), (NO_TYPE, 2));
}
