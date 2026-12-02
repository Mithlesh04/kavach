// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which declared method each method call reaches, as the checker records
//! it for an editor (`Checked::method_calls`): by where the call's method
//! name starts.

const SRC: &str = "interface Shape {
    fn area(self) -> Int
}

type Square: Shape {
    side: Int

    fn area(self) -> Int {
        self.side * self.side
    }

    fn make(side: Int) -> Square {
        Square(side: side)
    }
}

type Door = Open | Shut

extend Door {
    fn label(self) -> String {
        \"door\"
    }
}

extend Int {
    fn twice(self) -> Int {
        self * 2
    }
}

fn measure(shape: Shape) -> Int {
    shape.area()
}

fn doubled<T: Shape>(item: T) -> Int {
    item.area() * 2
}

fn main() {
    const sq = Square.make(3)
    const n = 4
    print(sq.area() + measure(sq) + doubled(sq) + n.twice() + [1].len())
    print(Door.Open.label())
}
";

/// A method of a record, of a union (from an `extend`), of `Int`, through
/// an interface value and a generic bound, and a static call: each call
/// gives its method's declaration. A built-in method isn't recorded.
#[test]
fn each_method_call_records_the_method_it_reached() {
    let c = kavach_driver::compile(SRC, "main.kav", Default::default());
    assert!(!c.has_errors(), "{:?}", c.messages);
    let at = |code: &str, skip: usize| (SRC.find(code).unwrap() + skip) as u32;
    // The method whose declaration starts `code`, after its `fn `.
    let declared = |code: &str| {
        let start = at(code, 3);
        (c.resolution.defs.iter())
            .position(|d| d.span.is_some_and(|s| s.start == start))
            .unwrap()
    };
    let reached = |code: &str, skip: usize| c.method_calls.get(&at(code, skip)).copied();
    let own_area = declared("fn area(self) -> Int {");
    let asked_area = declared("fn area(self) -> Int\n");
    assert_eq!(reached("sq.area()", 3), Some(own_area));
    assert_eq!(reached("Square.make(3)", 7), Some(declared("fn make(")));
    assert_eq!(
        reached("Door.Open.label()", 10),
        Some(declared("fn label("))
    );
    assert_eq!(reached("n.twice()", 2), Some(declared("fn twice(")));
    assert_eq!(reached("shape.area()", 6), Some(asked_area));
    assert_eq!(reached("item.area()", 5), Some(asked_area));
    assert_eq!(reached("[1].len()", 4), None, "a built-in method");
}
