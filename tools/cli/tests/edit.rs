// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach edit` by place (spec 13.13), as an AI assistant runs it: what is
//! saved, and all that must change nothing.

use std::fs;
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

const ORDERS: &str = "\
pub type Order {
    pub amount: Int
}

/// Sum.
pub fn total(orders: [Order]) -> Int {
    orders.sum(.amount)
}
";
const MAIN: &str = "\
use orders

fn main() {
    print(orders.total([orders.Order(amount: 3)]))
}
";

/// A project in a folder of its own, gone at the end.
struct Project(PathBuf);

impl Drop for Project {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

impl Project {
    fn new(name: &str) -> Project {
        let dir = std::env::temp_dir().join(format!("kavach-place-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(dir.join("src")).unwrap();
        fs::write(
            dir.join("kavach.toml"),
            "[package]\nname = \"shop\"\nversion = \"0.1.0\"\n",
        )
        .unwrap();
        fs::write(dir.join("src/orders.kav"), ORDERS).unwrap();
        fs::write(dir.join("src/main.kav"), MAIN).unwrap();
        Project(dir)
    }

    fn read(&self, file: &str) -> String {
        fs::read_to_string(self.0.join(file)).unwrap_or_default()
    }

    /// Runs `kavach <args>` in it: whether it did it, and all it says.
    fn run(&self, args: &[&str], input: &str) -> (bool, String) {
        let mut child = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(args)
            .current_dir(&self.0)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        // One that takes no input may be done already.
        let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
        let out = child.wait_with_output().unwrap();
        let said = [out.stdout, out.stderr].concat();
        (
            out.status.success(),
            String::from_utf8_lossy(&said).replace('\r', ""),
        )
    }
}

#[test]
fn several_changes_and_a_new_file_are_saved_together() {
    let p = Project::new("several");
    let input = "\
>>> replace src/tax/rates.kav
pub fn taxed(amount: Int) -> Int {
    amount * 2
}
>>> replace main.main
fn main() {
    print(taxed(orders.total([orders.Order(amount: 3)])))
}
>>> replace orders.total/doc
/// Sum of all.
>>> before main:1#MARK
use tax.rates.{taxed}
>>> end
";
    let (_, first) = p.run(&["r", "main:1"], "");
    let mark = first.split(['#', '\n']).nth(1).unwrap();
    let input = input.replace("MARK", mark);
    let (done, said) = p.run(&["e", "-", "--dry-run"], &input);
    assert!(
        done && said.contains("would save") && said.contains("+/// Sum of all."),
        "{said}"
    );
    assert!(!p.0.join("src/tax").exists() && p.read("src/main.kav") == MAIN);

    let (done, said) = p.run(&["e", "-"], &input);
    assert!(done, "{said}");
    let places: Vec<&str> = said.lines().map(|l| l.split('#').next().unwrap()).collect();
    let want = [
        "saved src/tax/rates.kav:1-3",
        "saved main:4-6",
        "saved orders:5",
        "saved main:1",
    ];
    assert_eq!(places, want);
    assert_eq!(p.run(&["run"], ""), (true, "6\n".to_string()));
}

#[test]
fn what_must_not_be_changed_is_not() {
    let p = Project::new("refused");
    let body = "    nope()\n";
    for (args, input, why) in [
        (
            &["e", "replace", "orders:7#0000"][..],
            body,
            "changed since they were read",
        ),
        (&["e", "replace", "orders:7"], body, "need the mark"),
        (
            &["e", "replace", "total/body"],
            "{\n    nope()\n}",
            "nothing was changed",
        ),
        // What breaks is in another file.
        (
            &["e", "delete", "total"],
            "",
            "several places at once: `kavach edit -`",
        ),
        (
            &["e", "replace", "../out.kav"],
            "fn a() {}",
            "outside the project",
        ),
        (
            &["e", "replace", "src/../../out.kav"],
            "fn a() {}",
            "outside the project",
        ),
        (
            &["e", "replace", ".kavach/a.kav"],
            "fn a() {}",
            "no file of the project's own",
        ),
        (
            &["e", "replace", "kavach_modules/a/a.kav"],
            "fn a() {}",
            "no file of the project's own",
        ),
        (
            &["e", "replace", "src/new.kav"],
            "fn a( {",
            "nothing was changed",
        ),
        // Input cut off half way: good code, but not all of it.
        (
            &["e", "-"],
            ">>> delete total/doc\n>>> replace main.main\nfn main() {}\n",
            "cut off",
        ),
        // One of two is wrong: neither is saved.
        (
            &["e", "-"],
            ">>> delete total/doc\n>>> delete Order\n>>> end\n",
            "nothing was changed",
        ),
    ] {
        let (done, said) = p.run(args, input);
        assert!(!done && said.contains(why), "{args:?}: {said}");
        assert_eq!(
            (p.read("src/orders.kav"), p.read("src/main.kav")),
            (ORDERS.into(), MAIN.into())
        );
        assert!(!p.0.join("src/new.kav").exists() && !p.0.join("../out.kav").exists());
    }
}

/// A `.env` file's values may be secret: no answer has them.
#[test]
fn the_values_of_an_env_file_are_never_shown() {
    let p = Project::new("env");
    fs::write(p.0.join(".env"), "# Keys.\nAPI_KEY=hidden1\nPORT=hidden2\n").unwrap();
    let (done, said) = p.run(&["r", ".env"], "");
    assert!(done, "{said}");
    assert_eq!(said, ".env:1-3\n# Keys.\nAPI_KEY=…\nPORT=…\n");
    for (args, input) in [
        (&["r", ".env:2"][..], ""),
        (&["e", "replace", ".env:2#0000"], "API_KEY=2\n"),
        (&["e", "replace", ".env:2"], "API_KEY=2\n"),
        (&["e", "replace", ".env"], "A=2\n"),
        (&["e", "delete", ".env:2"], ""),
        (&["n", ".env"], ""),
        (&["e", "after", ".env", "--dry-run"], "NEW=1\n"),
        (&["f", "hidden"], ""),
        (&["f", "hidden", "--comments"], ""),
    ] {
        let (_, said) = p.run(args, input);
        assert!(
            !said.contains("hidden1") && !said.contains("hidden2"),
            "{args:?}: {said}"
        );
        assert!(p.read(".env").ends_with("PORT=hidden2\n"), "{args:?}");
    }
}

/// A command killed while it saved several files leaves some new and some
/// old: the next one, whichever it is, puts them back first.
#[test]
fn a_change_cut_off_while_saving_is_put_back() {
    let p = Project::new("cut");
    let file = |f: &str| p.0.join("src").join(f).to_string_lossy().replace('\\', "/");
    let undo = format!(
        r#"[{{"path":"{}","before":{ORDERS:?},"after":"half"}},{{"path":"{}","before":null,"after":"new"}}]"#,
        file("orders.kav"),
        file("new.kav"),
    );
    fs::create_dir_all(p.0.join(".kavach")).unwrap();
    fs::write(p.0.join(".kavach/undo.json"), undo).unwrap();
    fs::write(p.0.join("src/orders.kav"), "half").unwrap();
    fs::write(p.0.join("src/new.kav"), "new").unwrap();
    let (done, said) = p.run(&["run"], "");
    assert!(
        done && said.contains("3\n") && said.contains("was cut off while it was saved"),
        "{said}"
    );
    assert_eq!(p.read("src/orders.kav"), ORDERS);
    assert!(!p.0.join("src/new.kav").exists());
    assert_eq!(p.run(&["run"], ""), (true, "3\n".to_string()));
}

/// Mending a syntax error uncovers the errors it hid: they don't stop it,
/// one in the new code does.
#[test]
fn a_file_with_a_syntax_error_can_be_mended() {
    let p = Project::new("mend");
    let broken = "fn one() -> Int {\n    1 +\n}\n\nfn two() -> Int {\n    \"x\"\n}\n\nfn main() {\n    print(one() + two())\n}\n";
    fs::write(p.0.join("src/main.kav"), broken).unwrap();
    let (done, said) = p.run(&["e", "replace", "one"], "fn one() -> Int {\n    \"y\"\n}");
    assert!(!done && said.contains("nothing was changed"), "{said}");
    let (done, said) = p.run(&["e", "replace", "one"], "fn one() -> Int {\n    1\n}");
    assert!(
        done && said.contains("1 error left in the program"),
        "{said}"
    );
    let (done, said) = p.run(&["e", "replace", "two"], "fn two() -> Int {\n    2\n}");
    assert!(done && !said.contains("left"), "{said}");
    assert!(p.run(&["run"], "").1.starts_with("3\n"));
}

/// Many edits at once, as several assistants make them: each is saved whole
/// or refused, and the ones saved are all there.
#[test]
fn edits_at_the_same_time_lose_nothing() {
    let p = Project::new("together");
    std::thread::scope(|scope| {
        for i in 0..4 {
            let p = &p;
            scope.spawn(move || {
                for _ in 0..40 {
                    let code = format!("fn _new{i}() {{}}");
                    let (done, said) = p.run(&["e", "after", "main.main"], &code);
                    assert!(done || said.contains("read it again"), "{said}");
                    if done {
                        return;
                    }
                }
                panic!("never saved");
            });
        }
    });
    let main = p.read("src/main.kav");
    for i in 0..4 {
        assert_eq!(main.matches(&format!("_new{i}()")).count(), 1, "{main}");
    }
}

#[test]
fn a_text_of_a_place_changes_in_one_call() {
    let shop = Project::new("text");
    // No code is waited for on standard input, and no mark is needed.
    let (done, said) = shop.run(&["edit", "text", "orders.total", ".amount", ".amounts"], "");
    assert!(!done, "the program would not compile: {said}");
    assert_eq!(shop.read("src/orders.kav"), ORDERS);
    let new = "o => o.amount * 2";
    let (done, said) = shop.run(
        &["edit", "text", "orders.total", ".amount", new, "--dry-run"],
        "",
    );
    assert!(done && said.starts_with("would save orders:7#"), "{said}");
    assert_eq!(shop.read("src/orders.kav"), ORDERS);
    let (done, said) = shop.run(&["e", "text", "orders.total", ".amount", new], "");
    assert!(done && said.starts_with("saved orders:7#"), "{said}");
    let want = ORDERS.replace("sum(.amount)", "sum(o => o.amount * 2)");
    assert_eq!(shop.read("src/orders.kav"), want);

    let (done, said) = shop.run(&["r", "orders", "--find", "amount"], "");
    assert!(done, "{said}");
    assert_eq!(said.lines().count(), 3, "{said}");
    assert!(
        said.contains("\n2:     pub amount: Int\n7:     orders.sum(o"),
        "{said}"
    );

    // In one line with others, its quotes as a shell reads them.
    let line = "e text total '* 2' '* 3' && r total --find \"\\* 3\" ; e text total '9' '8'";
    let (done, said) = shop.run(&["do", line], "");
    assert!(
        !done && said.contains("7:     orders.sum(o => o.amount * 3)"),
        "{said}"
    );
    assert!(said.contains("has no `9`"), "{said}");
    // Not a program's own file, and a use that is wrong.
    assert!(
        !shop
            .run(&["edit", "text", "kavach.toml", "shop", "store"], "")
            .0
    );
    assert!(!shop.run(&["edit", "text", "orders.total", "x"], "").0);
    assert!(shop.read("kavach.toml").contains("shop"));
}
