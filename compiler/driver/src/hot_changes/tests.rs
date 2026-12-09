// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which changes keep a program's values when a record's fields change
//! (spec 10.5).

use super::{Reshaped, reshaped};
use crate::{Options, compile};

const BEFORE: &str = "type Player {
    x: Int
    speed: Int = 1

    fn moved(self) -> Int {
        self.x + self.speed
    }
}

fn main() {
    print(Player(x: 1).moved())
}
";

/// The type's fields added and removed by `edits` to `BEFORE`, or the
/// message saying why the program runs again.
/// A type's fields added and removed.
type Added = (Vec<String>, Vec<String>);

fn change(edits: &[(&str, &str)]) -> Result<Vec<Added>, String> {
    let old = compile(BEFORE, "main.kav", Options::default());
    let mut after = BEFORE.to_string();
    for (from, to) in edits {
        assert!(after.contains(from), "{from}");
        after = after.replacen(from, to, 1);
    }
    let new = compile(&after, "main.kav", Options::default());
    assert!(!new.has_errors(), "{after}");
    let at = after.find("Player").unwrap() as u32;
    Ok((reshaped(&old, &new)?.into_iter())
        .map(|r: Reshaped| {
            assert_eq!(r.name_at, at, "the type's name in the new source");
            (r.added, r.removed)
        })
        .collect())
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| s.to_string()).collect()
}

const SPEED: &str = "speed: Int = 1";
const UNUSED: (&str, &str) = (" + self.speed", "");

#[test]
fn which_changes_keep_the_values() {
    let none = names(&[]);
    let keeps = [
        // Bodies only, or a default: nothing to change in the values.
        (vec![("self.x + self.speed", "self.x * self.speed")], vec![]),
        (vec![(SPEED, "speed: Int = 2")], vec![]),
        (
            vec![(SPEED, "speed: Int = 1\n    hp: Int = 100")],
            vec![(names(&["hp"]), none.clone())],
        ),
        (
            vec![("    speed: Int = 1\n", ""), UNUSED],
            vec![(none.clone(), names(&["speed"]))],
        ),
        // Moved: the values' fields go in the new order.
        (
            vec![("x: Int\n    speed: Int = 1", "speed: Int = 1\n    x: Int")],
            vec![(none.clone(), none.clone())],
        ),
    ];
    for (edits, want) in keeps {
        assert_eq!(change(&edits), Ok(want), "{edits:?}");
    }
    let restarts = [
        (
            vec![
                (SPEED, "speed: Int = 1\n    hp: Int"),
                ("Player(x: 1)", "Player(x: 1, hp: 0)"),
            ],
            "added the field `hp` to `Player` with no default",
        ),
        (
            vec![(SPEED, "speed: Float = 1.0"), UNUSED],
            "changed the type `Player`",
        ),
        (
            vec![(SPEED, "pub speed: Int = 1")],
            "changed the type `Player`",
        ),
        (
            vec![("    fn moved", "    pub fn moved")],
            "changed the type `Player`",
        ),
        (
            vec![(SPEED, "speed: Int = 1\n    invariant x >= 0")],
            "changed the type `Player`",
        ),
        (
            vec![("fn main() {", "fn jump() {}\n\nfn main() {")],
            "added the function `jump`",
        ),
    ];
    for (edits, why) in restarts {
        assert_eq!(change(&edits), Err(why.to_string()), "{edits:?}");
    }
}
