// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach check`'s notes on loops that wait for the GPU each round
//! (spec 15.2): where and why, in the program's own files only. And
//! `KAVACH_PAR_LOG=1 kavach build`'s list of pipelines and their forms
//! (spec 14.24.1).

use std::process::Command;

/// `kavach check` says which loops wait for the GPU, and why (spec 15.2).
fn notes_of(src: &str, name: &str) -> String {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-notes-{name}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("main.kav");
    std::fs::write(&file, src).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["check"])
        .arg(&file)
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    assert!(out.status.success());
    String::from_utf8_lossy(&out.stderr).to_string()
}

/// `{body}` in a loop over `rounds`.
fn looping(body: &str) -> String {
    format!(
        "gpu fn step(x: Int32) -> Int32 {{\n    x + 1\n}}\n\nfn main() {{\n    const rounds: [[Int32]] = [[1, 2]]\n    let total = 0\n    for xs in rounds {{\n{body}\n    }}\n    print(total)\n}}\n"
    )
}

#[test]
fn check_says_which_loops_wait_and_why() {
    let cases = [
        (
            "        total += Int(xs.map(step).sum(x => x))\n        print(total)",
            "main.kav:9: note: this loop waits for the GPU each round: the loop also reads what it adds up to",
        ),
        (
            "        print(xs.map(step).sum(x => x))",
            "main.kav:9: note: this loop waits for the GPU each round: the round uses the sum at once",
        ),
        (
            "        print(xs.map(step))",
            "main.kav:9: note: this loop waits for the GPU each round: the CPU reads the result each round",
        ),
        // The items fetched before an inner loop: its line, not `?:0`.
        (
            "        let ys = xs.map(step)\n        for i in 0..2 {\n            total += Int(ys[i])\n        }",
            "main.kav:10: note: this loop waits for the GPU each round: the CPU reads the result each round",
        ),
    ];
    for (i, (body, note)) in cases.iter().enumerate() {
        let said = notes_of(&looping(body), &format!("note-{i}"));
        assert!(said.contains(note) && !said.contains("?:"), "{said}");
    }
    let quiet = "        total += Int(xs.map(step).sum(x => x))";
    let said = notes_of(&looping(quiet), "note-quiet");
    assert!(!said.contains("note:"), "{said}");
}

/// The standard library's own loops get no note: the program can't
/// change them. A loop of the program's still does (spec 15.2).
#[test]
fn check_leaves_out_the_standard_librarys_loops() {
    let src = [
        "use std.tensor",
        "",
        "gpu fn step(x: Int32) -> Int32 {",
        "    x + 1",
        "}",
        "",
        "fn main() ! Error {",
        "    const t = tensor.of_rows([[1.0, 2.0], [3.0, 4.0], [5.0, 6.0]])",
        "    const a = tensor.stack([tensor.ones<Float>([3]), tensor.of([0.0, 1.0, 2.0])], axis: 1)",
        "    print(try (a.transpose() @ a).solve(a.transpose() @ t))",
        "    print(tensor.concatenate([t, t], axis: 1).shape)",
        "    const rounds: [[Int32]] = [[1, 2]]",
        "    for xs in rounds {",
        "        print(xs.map(step))",
        "    }",
        "}",
        "",
    ]
    .join("\n");
    let said = notes_of(&src, "std-quiet");
    assert!(
        said.contains("main.kav:14: note: this loop waits"),
        "{said}"
    );
    assert!(!said.contains("std/"), "{said}");
}

/// `KAVACH_PAR_LOG=1 kavach build` lists each pipeline and the forms its
/// frames ask for; the program built, run with `KAVACH_PAR_LOG=1`, notes
/// each form compiled during a frame, and each is one the list gave
/// (spec 14.24.1). With no GPU, nothing is drawn and nothing noted.
#[test]
fn build_lists_the_pipelines_and_the_forms_a_frame_compiles() {
    let src =
        include_str!("../../../tests/conformance/14-standard-library/gpu-mask-limits-draws.kav");
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-pipeline-list-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("main.kav"), src).unwrap();
    let exe = dir.join(format!("masked{}", std::env::consts::EXE_SUFFIX));
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .args(["build", "main.kav", "-o"])
        .arg(&exe)
        .current_dir(&dir)
        .env("KAVACH_PAR_LOG", "1")
        .output()
        .unwrap();
    let listed = String::from_utf8_lossy(&built.stderr).replace("\r\n", "\n");
    assert!(built.status.success(), "{listed}");
    let pipelines: Vec<&str> = (listed.lines())
        .filter(|l| l.starts_with("kavach: pipeline ("))
        .collect();
    assert_eq!(
        pipelines,
        [
            "kavach: pipeline (place, solid) at main.kav:56, compiled ahead in its usual form",
            "kavach: pipeline (place_painted, painted) at main.kav:57, compiled ahead in its usual form",
        ],
        "{listed}"
    );
    let forms = "kavach: forms a pipeline is compiled in at its first draw in them: ";
    let forms: Vec<&str> = (listed.lines())
        .find_map(|l| l.strip_prefix(forms))
        .expect(&listed)
        .split("; ")
        .collect();
    assert_eq!(forms, ["mask Write", "mask Inside", "mask Outside"]);
    let ran = Command::new(&exe)
        .current_dir(&dir)
        .env("KAVACH_PAR_LOG", "1")
        .output()
        .unwrap();
    std::fs::remove_dir_all(&dir).unwrap();
    let noted = String::from_utf8_lossy(&ran.stderr).to_string();
    assert!(ran.status.success(), "{noted}");
    for note in noted
        .lines()
        .filter(|l| l.contains("was compiled during a frame ("))
    {
        // `(Rgba8UnormSrgb, 1 sample, mask Inside)`: the form after the
        // picture's format and samples.
        let parts = note
            .split_once("frame (")
            .unwrap()
            .1
            .split_once(')')
            .unwrap()
            .0;
        let form = parts.splitn(3, ", ").nth(2).unwrap_or_default();
        assert!(forms.contains(&form), "{note} is not in {forms:?}");
    }
}
