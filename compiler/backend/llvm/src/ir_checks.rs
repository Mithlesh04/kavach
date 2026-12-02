// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! IR checks (docs/architecture/optimizer-review.md, section 8): small
//! programs built to IR, run through `opt -O3`, and checked for what an
//! optimization leaves. Each check shows that an optimization happens;
//! the differential test (`tools/cli/tests/passes_off.rs`) shows that it
//! changes nothing a program does. Skipped, saying so, when LLVM's tools
//! aren't installed.

/// `src` built to IR and optimized by `opt -O3`.
fn optimized(src: &str) -> Option<String> {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    assert!(!c.has_errors(), "{:?}", c.messages);
    let program = kavach_lower::lower(&c).expect("lowers");
    let ir = crate::emit(&program);
    let Some(bin) = crate::tools() else {
        eprintln!("LLVM's tools aren't installed: the IR check is skipped");
        return None;
    };
    // The IR goes in through standard input: tests running at once share
    // no file.
    let mut child = std::process::Command::new(bin.join("opt"))
        .args(["-O3", "-S", "-"])
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let writer = std::thread::spawn(move || std::io::Write::write_all(&mut input, ir.as_bytes()));
    let opt = child.wait_with_output().unwrap();
    writer.join().unwrap().unwrap();
    let stderr = String::from_utf8_lossy(&opt.stderr);
    assert!(opt.status.success(), "{stderr}");
    Some(String::from_utf8(opt.stdout).unwrap())
}

/// A record passed two calls down (`main → outer → inner`): both calls
/// are inlined in KIR, the record is split, and none is made per round.
#[test]
fn a_record_passed_down_a_chain_of_calls_is_never_made() {
    let src = "type P {\n    x: Int\n    y: Int\n}\n\nfn inner(p: P) -> Int {\n    p.x * 2 + p.y\n}\n\nfn outer(p: P) -> Int {\n    inner(p) + 1\n}\n\nfn main() {\n    let t = 0\n    for i in 0..1000 {\n        t += outer(P(x: i, y: 3))\n    }\n    print(t)\n}\n";
    let Some(ir) = optimized(src) else { return };
    assert!(!ir.contains("@kv_record("), "{ir}");
}
