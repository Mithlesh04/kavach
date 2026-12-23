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
    let words: Vec<u32> = (section.data().unwrap().as_chunks::<4>().0.iter())
        .map(|b| u32::from_le_bytes(*b))
        .collect();
    let (functions, lines) = (words[0] as usize, words[1] as usize);
    let calls = 3 + functions + 2 * lines;
    let mut out: Vec<Vec<u32>> = (words[calls..].as_chunks::<2>().0.iter())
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

/// `program` compiled by LLVM's tools, in `bin`, for Linux and for
/// Windows: their object files.
fn objects(bin: &std::path::Path, program: &Program, name: &str) -> [Vec<u8>; 2] {
    let linux = crate::debug::attach(&crate::emit(program), program);
    let name = format!("kavach-call-places-{name}-{}", std::process::id());
    let dir = std::env::temp_dir().join(name);
    std::fs::create_dir_all(&dir).unwrap();
    let found = ["x86_64-unknown-linux-gnu", "x86_64-pc-windows-msvc"].map(|triple| {
        let ir = (linux.replace("x86_64-unknown-linux-gnu", triple))
            .replace("x86_64-pc-windows-msvc", triple);
        let (ll, object) = (dir.join("t.ll"), dir.join("t.o"));
        std::fs::write(&ll, ir).unwrap();
        let mut opt = std::process::Command::new(bin.join("opt"));
        crate::run(opt.args(["-O3", "-o"]).arg(dir.join("t.bc")).arg(&ll)).unwrap();
        let mut llc = std::process::Command::new(bin.join("llc"));
        llc.args(["-O3", "-filetype=obj", "-o"]).arg(&object);
        crate::run(llc.arg(dir.join("t.bc"))).unwrap();
        std::fs::read(&object).unwrap()
    });
    std::fs::remove_dir_all(&dir).unwrap();
    found
}

fn lowered(src: &str) -> Program {
    let c = kavach_driver::compile(src, "main.kav", Default::default());
    kavach_lower::lower(&c).expect("lowers")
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
    let program = lowered(src);
    let [linux, mut windows] = objects(&bin, &program, "read");
    let found =
        [&linux, &windows].map(|o| chains(&table_object(&[o.as_slice()], &program).unwrap()));
    hide_dwarf(&mut windows);
    for s in Object::parse(&*windows).unwrap().sections() {
        let object::SectionFlags::Coff { characteristics } = s.flags() else {
            panic!("a COFF section")
        };
        let left_out = characteristics & object::pe::IMAGE_SCN_LNK_REMOVE != 0;
        let dwarf = s.name().unwrap().starts_with(".debug_");
        assert_eq!(left_out, dwarf, "{:?}", s.name());
    }
    // The division in `part`, called on line 8, from line 14: both calls
    // are inlined.
    assert!(found[0].contains(&vec![2, 8, 14]), "{found:?}");
    assert_eq!(found[0], found[1]);
}

/// Two panics of one line, inlined from two calls, stay two: LLVM joined
/// their ends, and neither call was in the list (2026-12-19).
#[test]
fn two_panics_of_one_line_keep_their_calls() {
    let Some(bin) = crate::tools() else {
        return;
    };
    let src = "type Corner {
    x: Float32
    n: Int32
}

type Lit {
    position: (Float32, Float32, Float32, Float32)
    heat: Float32
}

gpu vertex fn place(c: Corner) -> Lit {
    Lit(position: (c.x, 0.0, 0.0, 1.0), heat: Float32(c.n + 1))
}

fn main() {
    print(place(Corner(x: 0.0, n: 3)))
    print(place(Corner(x: 0.0, n: 2147483647)))
}
";
    let program = lowered(src);
    for object in objects(&bin, &program, "two") {
        let found = chains(&table_object(&[object.as_slice()], &program).unwrap());
        for call in [16, 17] {
            assert!(found.contains(&vec![12, call]), "{found:?}");
        }
    }
}

/// An object file that can't be read, or is cut short anywhere, still
/// gives a table: a build never stops for it.
#[test]
fn a_broken_object_file_gives_an_empty_table() {
    let src = "fn main() {\n    print(1)\n}\n";
    let program = lowered(src);
    let table = write_table(&[0, 0, 0]).unwrap();
    let cuts = (0..table.len()).step_by(7).map(|n| &table[..n]);
    for object in cuts.chain([&b"not an object file"[..]]) {
        let made = table_object(&[object], &program).expect("a table");
        assert!(chains(&made).is_empty());
    }
}
