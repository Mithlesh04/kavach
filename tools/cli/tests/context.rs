// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach query` and `kavach context` need no file inside a project, and
//! answer from its index (spec 13.9).

use std::path::Path;
use std::process::{Command, Output};

fn kavach(dir: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_kavach"))
        .current_dir(dir)
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn query_and_context_work_on_the_project_without_a_file() {
    let base = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-context-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(&base).unwrap();
    let outside = kavach(&base, &["query", "find", "x"]);
    assert_eq!(outside.stdout, b"no name has `x` in it\n");

    assert!(kavach(&base, &["new", "shop"]).status.success());
    let root = base.join("shop");
    std::fs::write(
        root.join("src/orders.kav"),
        "pub fn refund(amount: Int) -> Int {\n    amount * 2\n}\n",
    )
    .unwrap();
    std::fs::write(
        root.join("src/main.kav"),
        "use orders\n\nfn main() {\n    print(orders.refund(3))\n}\n",
    )
    .unwrap();

    let callers = kavach(&root.join("src"), &["query", "callers", "orders.refund"]);
    assert_eq!(
        String::from_utf8_lossy(&callers.stdout),
        "main:4 in main: print(orders.refund(3))\n"
    );

    // A file or a folder keeps the answer to what is in it.
    let said = |dir: &std::path::Path, args: &[&str]| {
        let out = kavach(dir, args);
        String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).replace('\r', "")
    };
    let callers = |place| said(&root, &["callers", "orders.refund", place]);
    assert_eq!(callers("src"), "main:4 in main: print(orders.refund(3))\n");
    assert_eq!(
        callers("src/orders.kav"),
        "nothing there uses `orders.refund`\n"
    );
    // A sample beside the sources is in no program: the compiler can't say
    // what its names mean, so its lines are found by the word, and that
    // is said.
    std::fs::create_dir_all(root.join("samples/more")).unwrap();
    let sample = "use shop.{orders}\n\n// refund\nfn main() {\n    print(orders.refund(1), `{orders.refund(2)} refunds`)\n}\n";
    std::fs::write(root.join("samples/more/one.kav"), sample).unwrap();
    let by_word = "in files of no program, where `refund` may be another one:\nsamples/more/one.kav:5: print(orders.refund(1), `{orders.refund(2)} refunds`)\n";
    assert_eq!(callers("samples/more/one.kav"), by_word);
    assert_eq!(callers("samples"), by_word);
    assert_eq!(
        callers("."),
        format!("main:4 in main: print(orders.refund(3))\n{by_word}")
    );
    let uses = |place| said(&root, &["query", "uses", "Console", place]);
    assert!(!uses("src").contains("error"), "{}", uses("src"));
    let type_of = said(&root, &["query", "type", "amount:2", "src"]);
    assert!(type_of.starts_with("error: no variable"), "{type_of}");
    std::fs::create_dir_all(base.join("loose")).unwrap();
    let loose = said(&base, &["callers", "refund", "loose"]);
    assert!(loose.starts_with("error: "), "{loose}");

    let context = kavach(&root, &["context", "refund", "--budget", "100"]);
    let text = String::from_utf8_lossy(&context.stdout);
    assert!(
        text.starts_with("// context for `refund` in src/main.kav"),
        "{text}"
    );
    assert!(text.contains("    amount * 2"), "{text}");
    assert!(root.join(".kavach/index").is_file());
    let _ = std::fs::remove_dir_all(&base);
}
