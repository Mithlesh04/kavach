// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which functions read the clock, through the functions they call: a test
//! that reads it can't run natively, which has no fake clock (spec 11.5).

/// A function's examples are not part of it (spec 7.6): one whose example
/// calls a function that reads the clock doesn't read the clock itself.
#[test]
fn an_examples_calls_dont_make_its_function_read_the_clock() {
    let src = "use std.time\n\nfn now() -> Int {\n    time.now_ms()\n}\n\nfn dark(x: Int) -> Bool\n    example dark(now()) == true\n{\n    x > 0\n}\n\nfn main() {\n    print(dark(1))\n}\n";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let def = |name: &str| (c.resolution.defs.iter()).position(|d| d.name == name);
    let (now, dark) = (def("now").unwrap(), def("dark").unwrap());
    assert!(c.reads_clock.contains(&now));
    assert!(!c.reads_clock.contains(&dark));
}
