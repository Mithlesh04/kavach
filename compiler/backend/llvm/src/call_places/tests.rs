// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;

/// Every form of `call` is found, with where it returns to; a call of
/// a runtime function that never panics is left out.
#[test]
fn every_call_is_found() {
    let cases: [(&[u8], Option<&str>, &[u32]); 9] = [
        (&[0xE8, 0, 0, 0, 0], Some("kv_panic"), &[5]),
        (&[0xE8, 0, 0, 0, 0], Some("kv_free"), &[]),
        // Back to this function's own start, at 64.
        (&[0x90, 0xE8, 0xFA, 0xFF, 0xFF, 0xFF], None, &[6]),
        // To a place no function starts at.
        (&[0xE8, 7, 0, 0, 0], None, &[]),
        // `call rax`, `call [rax]`, `call [rbx+8]`, `call [rsp+16]`.
        (&[0xFF, 0xD0], None, &[2]),
        (&[0xFF, 0x10], None, &[2]),
        (&[0xFF, 0x53, 8], None, &[3]),
        (&[0xFF, 0x54, 0x24, 16], None, &[4]),
        // `jmp rax`, `call [rip+n]`.
        (&[0xFF, 0xE0, 0xFF, 0x15, 1, 2, 3, 4], None, &[8]),
    ];
    for (bytes, calls, found) in cases {
        let f = Code {
            number: 0,
            section: SectionIndex(1),
            start: 64,
            bytes,
        };
        let names = calls.map(|c| (65, c)).into_iter().collect();
        let starts = [(1, 64)].into_iter().collect();
        assert_eq!(returns(&f, &names, &starts), found, "{bytes:x?}");
    }
}

/// A chain of inlined calls becomes one line, the same chain the same
/// line, on top of the program's own.
#[test]
fn a_chain_of_calls_is_one_line() {
    let mut i = Interned {
        lines: vec![(3, 12)],
        numbers: [((3, 12), FIRST)].into_iter().collect(),
    };
    assert_eq!(i.line(&[]), None);
    assert_eq!(i.line(&[7]), Some(7));
    assert_eq!(i.line(&[3, 12]), Some(FIRST));
    assert_eq!(i.line(&[2, 3, 12]), Some(FIRST + 1));
    assert_eq!(i.line(&[2, 3, 12]), Some(FIRST + 1));
    assert_eq!(i.lines, [(3, 12), (2, FIRST)]);
}

/// The chains of lines in a table (`call_places::table`), sorted.
fn chains(object: &[u8]) -> Vec<Vec<u32>> {
    let file = Object::parse(object).unwrap();
    let section = (file.sections())
        .find(|s| s.name().is_ok_and(|n| n.ends_with("data")))
        .unwrap();
    let words: Vec<u32> = (section.data().unwrap().chunks_exact(4))
        .map(|b| u32::from_le_bytes(b.try_into().unwrap()))
        .collect();
    let (functions, lines) = (words[0] as usize, words[1] as usize);
    let calls = 3 + functions + 2 * lines;
    let mut out: Vec<Vec<u32>> = (words[calls..].chunks_exact(2))
        .map(|c| {
            let (mut line, mut chain) = (c[1], Vec::new());
            while let Some(i) = line.checked_sub(FIRST) {
                let at = 3 + functions + 2 * i as usize;
                chain.push(words[at]);
                line = words[at + 1];
            }
            chain.push(line);
            chain
        })
        .collect();
    out.sort();
    out.dedup();
    out
}

/// The calls and their lines are found in the object files of Linux
/// and of Windows alike, those the passes and LLVM inlined too; and
/// on Windows the tables they are read from are then marked for the
/// linker to leave out. Not run when LLVM's tools aren't installed.
#[test]
fn the_calls_are_read_from_elf_and_coff() {
    let Some(bin) = crate::tools() else {
        return;
    };
    let src = "fn part(a: Int, b: Int) -> Int {
    a / b
}

fn parts(n: Int) -> Int {
    let total = 0
    for i in 0..n {
        total += part(n, i)
    }
    total
}

fn main() {
    print(parts(9) + part(9, 3))
}
";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let program = kavach_lower::lower(&c).expect("lowers");
    let linux = crate::debug::attach(&crate::emit(&program), &program);
    let name = format!("kavach-call-places-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let mut found = Vec::new();
    for triple in ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"] {
        let ir = (linux.replace("x86_64-unknown-linux-gnu", triple))
            .replace("x86_64-pc-windows-msvc", triple);
        let (ll, object) = (dir.join("t.ll"), dir.join("t.o"));
        std::fs::write(&ll, ir).unwrap();
        let mut opt = std::process::Command::new(bin.join("opt"));
        crate::run(opt.args(["-O3", "-o"]).arg(dir.join("t.bc")).arg(&ll)).unwrap();
        let mut llc = std::process::Command::new(bin.join("llc"));
        llc.args(["-O3", "-filetype=obj", "-o"]).arg(&object);
        crate::run(llc.arg(dir.join("t.bc"))).unwrap();
        let mut bytes = std::fs::read(&object).unwrap();
        found.push(chains(&table_object(&bytes, &program).unwrap()));
        if triple.contains("windows") {
            hide_dwarf(&mut bytes);
            let file = Object::parse(&*bytes).unwrap();
            for s in file.sections() {
                let object::SectionFlags::Coff { characteristics } = s.flags() else {
                    panic!("a COFF section")
                };
                let left_out = characteristics & object::pe::IMAGE_SCN_LNK_REMOVE != 0;
                let dwarf = s.name().unwrap().starts_with(".debug_");
                assert_eq!(left_out, dwarf, "{:?}", s.name());
            }
        }
    }
    std::fs::remove_dir_all(&dir).unwrap();
    // The division in `part`, called on line 8 from line 14, and on
    // line 14 itself.
    for chain in [vec![2, 8, 14], vec![2, 14]] {
        assert!(found[0].contains(&chain), "{chain:?}: {found:?}");
    }
    assert_eq!(found[0], found[1]);
}

/// An object file that can't be read, or is cut short anywhere, still
/// gives a table: a build never stops for it.
#[test]
fn a_broken_object_file_gives_an_empty_table() {
    let src = "fn main() {\n    print(1)\n}\n";
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    let program = kavach_lower::lower(&c).expect("lowers");
    let table = write_table(&[0, 0, 0]).unwrap();
    let cuts = (0..table.len()).step_by(7).map(|n| &table[..n]);
    for object in cuts.chain([&b"not an object file"[..]]) {
        let made = table_object(object, &program).expect("a table");
        assert!(chains(&made).is_empty());
    }
}
