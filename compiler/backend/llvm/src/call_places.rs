// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The table of the program's calls, for the list a panic prints (spec
//! 5.6, decision 0293): where each call returns to, and its line
//! (`kavach_runtime_native::call_places`). It is read from the object
//! file LLVM wrote: the calls from its code, their lines and the calls
//! LLVM inlined from its debug information (`debug.rs`). It goes into an
//! object file of its own, linked beside the program's.

use kavach_kir::Program;
use kavach_kir::inlined::FIRST;
use kavach_runtime_native::crash_stack::MAGIC;
use lines::Lines;
use object::read::{File as Object, Object as _, ObjectSection as _, ObjectSymbol as _};
use object::{Architecture, RelocationTarget, SectionIndex, SectionKind, SymbolKind, write};
use std::collections::{BTreeMap, HashMap, HashSet};

mod lines;

/// The table's name in the program.
pub(crate) const SYMBOL: &str = "kv_call_places";

/// A function of the program in the object file: its number, and its code.
struct Code<'a> {
    number: usize,
    section: SectionIndex,
    start: u64,
    bytes: &'a [u8],
}

/// Where each code section is taken to be: far apart, so an address names
/// its section too. Debug information's own sections are at 0.
fn base(section: SectionIndex) -> u64 {
    (section.0 as u64 + 1) << 32
}

/// Each function's calls, by its number, and the inlined lines: what the
/// table is made of (`kavach_runtime_native::call_places::table`).
type Found = (Vec<Vec<(u32, u32)>>, Vec<(u32, u32)>);

/// The object file with the table, for `program`, whose code is in
/// `objects` (one for each part, `parts.rs`). An object that can't be read
/// never stops a build: the table then has no calls, and a panic shows its
/// own place only.
pub(crate) fn table_object(objects: &[&[u8]], program: &Program) -> Result<Vec<u8>, String> {
    let found = std::panic::catch_unwind(|| found(objects, program));
    let (calls, lines) = match found {
        Ok(Ok(found)) => found,
        Ok(Err(why)) => without_calls(program, &why),
        Err(_) => without_calls(program, "reading it panicked"),
    };
    let words = kavach_runtime_native::call_places::table(calls, &lines, program.std_lines());
    write_table(&words)
}

/// A table with no calls: only the inlined lines, which a panic's own
/// place needs. `KAVACH_LLVM_IR=1` says why.
fn without_calls(program: &Program, why: &str) -> Found {
    if std::env::var_os("KAVACH_LLVM_IR").is_some() {
        eprintln!("LLVM backend: no table of calls: {why}");
    }
    let calls = vec![Vec::new(); program.functions.len()];
    (calls, Interned::of(program).lines)
}

fn found(objects: &[&[u8]], program: &Program) -> Result<Found, String> {
    let mut interned = Interned::of(program);
    let mut calls = vec![Vec::new(); program.functions.len()];
    for object in objects {
        found_in(object, program, &mut interned, &mut calls)?;
    }
    for c in &mut calls {
        // A function LLVM made a second copy of has both copies' calls:
        // where they disagree, neither.
        c.sort_unstable();
        c.dedup();
        let all = std::mem::take(c);
        let twice = |i: usize, at: u32| all.get(i).is_some_and(|(x, _)| *x == at);
        *c = (all.iter().enumerate())
            .filter(|(i, (at, _))| !twice(i.wrapping_sub(1), *at) && !twice(i + 1, *at))
            .map(|(_, call)| *call)
            .collect();
    }
    Ok((calls, interned.lines))
}

/// Adds the calls in `object` to `calls`, by function number.
fn found_in(
    object: &[u8],
    program: &Program,
    interned: &mut Interned,
    calls: &mut [Vec<(u32, u32)>],
) -> Result<(), String> {
    let file = Object::parse(object).map_err(|e| format!("LLVM's object file: {e}"))?;
    let functions = functions(&file);
    let starts: HashSet<(usize, u64)> = functions.iter().map(|f| (f.section.0, f.start)).collect();
    let mut names = HashMap::new();
    let mut sites: Vec<(u64, usize, u32)> = Vec::new();
    for f in &functions {
        let names = (names.entry(f.section.0)).or_insert_with(|| relocated(&file, f.section));
        for offset in returns(f, names, &starts) {
            let at = base(f.section) + f.start + u64::from(offset);
            sites.push((at, f.number, offset));
        }
    }
    sites.sort_unstable();
    let lines = Lines::read(&file, program)?;
    for ((_, number, offset), chain) in sites.iter().zip(lines.of(&sites)) {
        if let (Some(line), Some(calls)) = (interned.line(&chain), calls.get_mut(*number)) {
            calls.push((*offset, line));
        }
    }
    Ok(())
}

/// The table `words` as an object file for the system this builds on.
fn write_table(words: &[u32]) -> Result<Vec<u8>, String> {
    let format = object::BinaryFormat::native_object();
    let mut out = write::Object::new(format, Architecture::X86_64, object::Endianness::Little);
    let segment = out.segment_name(write::StandardSegment::Data).to_vec();
    let name = if cfg!(windows) { ".rdata" } else { ".rodata" };
    let section = out.add_section(segment, name.into(), SectionKind::ReadOnlyData);
    let symbol = out.add_symbol(write::Symbol {
        name: SYMBOL.into(),
        value: 0,
        size: 0,
        kind: SymbolKind::Data,
        scope: object::SymbolScope::Linkage,
        weak: false,
        section: write::SymbolSection::Undefined,
        flags: object::SymbolFlags::None,
    });
    let bytes: Vec<u8> = words.iter().flat_map(|w| w.to_le_bytes()).collect();
    out.add_symbol_data(symbol, section, &bytes, 4);
    if !cfg!(windows) {
        // Without it, the linker gives the program a stack that can run.
        out.add_section(Vec::new(), b".note.GNU-stack".to_vec(), SectionKind::Other);
    }
    out.write().map_err(|e| e.to_string())
}

/// The program's functions: those with Kavach's mark and their number
/// before their entry (`func.rs`), so a copy LLVM made of one is one too.
fn functions<'a>(file: &Object<'a>) -> Vec<Code<'a>> {
    let mut starts: BTreeMap<(usize, u64), u64> = BTreeMap::new();
    for s in file.symbols().filter(|s| s.kind() == SymbolKind::Text) {
        if let Some(section) = s.section_index() {
            let size = starts.entry((section.0, s.address())).or_default();
            *size = (*size).max(s.size());
        }
    }
    let mut out = Vec::new();
    let all: Vec<_> = starts.into_iter().collect();
    for (i, ((section, start), size)) in all.iter().enumerate() {
        let index = SectionIndex(*section);
        let data = (file.section_by_index(index).ok()).and_then(|s| s.data().ok());
        let Some(data) = data else { continue };
        // COFF keeps no size: up to the next function.
        let next = (all.get(i + 1))
            .filter(|((s, _), _)| s == section)
            .map_or(data.len() as u64, |((_, at), _)| *at);
        let end = if *size > 0 {
            start.saturating_add(*size)
        } else {
            next
        };
        let word = |at: u64| {
            let bytes = data.get(at as usize..(at as usize).checked_add(4)?)?;
            Some(u32::from_le_bytes(bytes.try_into().ok()?))
        };
        let Some(before) = start.checked_sub(8) else {
            continue;
        };
        if word(before) == Some(MAGIC)
            && let Some(number) = word(before + 4)
            && let Some(bytes) = data.get(*start as usize..end as usize)
        {
            out.push(Code {
                number: number as usize,
                section: index,
                start: *start,
                bytes,
            });
        }
    }
    out
}

/// The names of what the code of `section` refers to, by where.
fn relocated<'a>(file: &Object<'a>, section: SectionIndex) -> HashMap<u64, &'a str> {
    let Ok(section) = file.section_by_index(section) else {
        return HashMap::new();
    };
    (section.relocations())
        .map(|(at, r)| {
            let name = match r.target() {
                RelocationTarget::Symbol(s) => (file.symbol_by_index(s).ok())
                    .and_then(|s| s.name().ok())
                    .unwrap_or(""),
                _ => "",
            };
            (at, name)
        })
        .collect()
}

/// Where the calls in `f` return to, as bytes from its start: after each
/// `call` instruction found in its code, but those of runtime functions
/// that never panic. The bytes are looked at one by one, not read as
/// instructions: a wrong find is a place nothing returns to.
fn returns(
    f: &Code<'_>,
    relocated: &HashMap<u64, &str>,
    functions: &HashSet<(usize, u64)>,
) -> Vec<u32> {
    let quiet = |name: &str| {
        name == "kv_free" || kavach_kir::RtOp::ENTRIES_THAT_NEVER_PANIC.contains(&name)
    };
    let starts = |at: i64| u64::try_from(at).is_ok_and(|at| functions.contains(&(f.section.0, at)));
    let mut out = Vec::new();
    for (i, b) in f.bytes.iter().enumerate() {
        let after = match b {
            // `call` to a place: a symbol's, or a function's of this section.
            0xE8 => {
                let Some(to) = f.bytes.get(i + 1..i + 5) else {
                    continue;
                };
                let found = match relocated.get(&(f.start + i as u64 + 1)) {
                    Some(name) => !quiet(name),
                    None => {
                        let by = i32::from_le_bytes([to[0], to[1], to[2], to[3]]);
                        starts(f.start as i64 + i as i64 + 5 + i64::from(by))
                    }
                };
                found.then_some(i + 5)
            }
            // `call` through a register or a place in memory.
            0xFF => {
                let Some(m) = f.bytes.get(i + 1).filter(|m| *m & 0x38 == 0x10) else {
                    continue;
                };
                let (mode, with) = (m >> 6, m & 7);
                let scaled = usize::from(mode != 3 && with == 4);
                let far = match mode {
                    0 if with == 5 => 4,
                    0 if scaled == 1 && f.bytes.get(i + 2).is_some_and(|s| s & 7 == 5) => 4,
                    1 => 1,
                    2 => 4,
                    _ => 0,
                };
                Some(i + 2 + scaled + far)
            }
            _ => None,
        };
        out.extend(after.map(|a| a as u32));
    }
    out
}

/// The inlined lines, the program's own (`Program::inlined`) and those for
/// the calls LLVM inlined.
struct Interned {
    lines: Vec<(u32, u32)>,
    numbers: HashMap<(u32, u32), u32>,
}

impl Interned {
    fn of(program: &Program) -> Interned {
        let lines: Vec<(u32, u32)> = program.inlined.iter().map(|l| (l.line, l.call)).collect();
        let numbers = (lines.iter().zip(FIRST..)).map(|(l, n)| (*l, n)).collect();
        Interned { lines, numbers }
    }

    /// The line that stands for `chain`, innermost first.
    fn line(&mut self, chain: &[u32]) -> Option<u32> {
        let (own, around) = chain.split_first()?;
        let Some(call) = self.line(around) else {
            return Some(*own);
        };
        let next = FIRST + self.lines.len() as u32;
        let n = *self.numbers.entry((*own, call)).or_insert(next);
        if n == next {
            self.lines.push((*own, call));
        }
        Some(n)
    }
}

/// On Windows, the line tables written for this table (DWARF, beside
/// CodeView, which the symbol file holds) stay out of the program: their
/// sections are marked for the linker to leave out.
pub(crate) fn hide_dwarf(object: &mut [u8]) {
    const HEADER: usize = 20;
    const SECTION: usize = 40;
    const REMOVE: u8 = 0x08; // `IMAGE_SCN_LNK_REMOVE`'s byte
    let marked: Vec<usize> = match Object::parse(&*object) {
        Ok(file) => (file.sections())
            .filter(|s| s.name().is_ok_and(|n| n.starts_with(".debug_")))
            .map(|s| HEADER + (s.index().0 - 1) * SECTION + 36)
            .collect(),
        Err(_) => return,
    };
    for at in marked {
        if let Some(b) = object.get_mut(at + 1) {
            *b |= REMOVE;
        }
    }
}

#[cfg(test)]
mod tests;
