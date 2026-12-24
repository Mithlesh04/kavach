// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Line tables for profilers and debuggers (spec 10.5, decision 0213).
//! While a function is written, a marker line `;L n` says when the
//! program line of the instructions changes (`FnEmit::expr`). `attach`
//! then turns the markers into LLVM's debug metadata: a `DISubprogram`
//! for each function, named as a crash report names it (14.30), and a
//! `!dbg` location on every instruction. LLVM keeps the locations through
//! its optimizations, inlining included, and writes them as DWARF on
//! Linux and CodeView on Windows; the linker puts them in the symbol file
//! beside the program (`kavach_link`).

use crate::func::FnEmit;
use crate::module::escape;
use kavach_kir::inlined::{FIRST, Inlined};
use kavach_kir::{Expr, Program};
use kavach_runtime_native::crash_stack::shown_name;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};
use std::fmt::Write;
use std::sync::Arc;

/// The start of a marker line.
const MARK: &str = ";L ";

impl FnEmit<'_> {
    /// `e`'s value, its instructions marked with its line.
    pub(crate) fn expr(&mut self, e: &Expr) -> Option<String> {
        let outer = match e.line == 0 && e.is_call() {
            true => self.at_call(0),
            false => self.at_line(e.line),
        };
        let v = self.expr_here(e);
        self.at_call(outer);
        v
    }

    /// Marks the instructions written from here on as program line
    /// `line` (0 changes nothing), and gives the line before.
    pub(crate) fn at_line(&mut self, line: u32) -> u32 {
        let before = self.line;
        if line != 0 && line != self.line {
            self.line = line;
            self.mark(&format!("{MARK}{line}"));
        }
        before
    }

    /// `at_line` for a call itself, which may have no line: one the
    /// compiler made, as around a function used as a value. A panic's list
    /// leaves it out (`call_places.rs`).
    pub(crate) fn at_call(&mut self, line: u32) -> u32 {
        let before = std::mem::replace(&mut self.line, line);
        if before != line {
            self.mark(&format!("{MARK}{line}"));
        }
        before
    }
}

/// A source file: its first line in the combined source (`Program::path`),
/// its folder and its name.
pub(crate) struct File {
    pub(crate) first: u32,
    pub(crate) dir: String,
    pub(crate) name: String,
    /// A standard library module.
    pub(crate) std: bool,
}

/// The program's files, from `Program::path`'s `first<TAB>path[<TAB>std]`
/// lines. A project's file gets its full path, which a debugger opens; a
/// standard library module (`std/term.kav`) is inside Kavach and keeps
/// its name.
pub(crate) fn files(program: &Program) -> Vec<File> {
    let mut files: Vec<File> = (program.path.lines())
        .filter_map(|l| {
            let mut parts = l.split('\t');
            let first = parts.next()?.parse().ok()?;
            let path = parts.next()?;
            if parts.next() == Some("std") {
                let (dir, name) = (String::new(), path.to_string());
                let std = true;
                return Some(File {
                    first,
                    dir,
                    name,
                    std,
                });
            }
            let full = std::path::absolute(path).unwrap_or_else(|_| path.into());
            let dir = full.parent().map(|d| d.display().to_string());
            let name = full.file_name().map(|n| n.to_string_lossy().into_owned());
            Some(File {
                first,
                dir: dir.unwrap_or_default(),
                name: name.unwrap_or_else(|| path.to_string()),
                std: false,
            })
        })
        .collect();
    if files.is_empty() {
        let (dir, name) = (String::new(), program.path.clone());
        files.push(File {
            first: 1,
            dir,
            name,
            std: false,
        });
    }
    files
}

/// The function being read: its subprogram, file and current line, and
/// the metadata made for it.
struct Scope {
    sp: usize,
    file: usize,
    line: u32,
    /// Each line's location.
    at: HashMap<u32, usize>,
    /// A scope in another file (code from another module), by file.
    others: HashMap<usize, usize>,
}

/// The metadata nodes written so far.
struct Meta<'p> {
    files: Vec<File>,
    next: usize,
    text: String,
    /// Each file's `DIFile`, once made.
    nodes: HashMap<usize, usize>,
    /// What each inlined line stands for (`kavach_kir::inlined`).
    inlined: &'p [Inlined],
    /// The subprogram of each function inlined, by its name and file; and
    /// what every one names: its type and its unit.
    subprograms: HashMap<(Arc<str>, usize), usize>,
    ty: usize,
    unit: usize,
    /// The type of each kind of variable, once made (`variable`).
    types: HashMap<String, usize>,
    /// Not optimized: a build for a debugger (spec 10.5).
    debug: bool,
}

impl Meta<'_> {
    fn node(&mut self, text: &str) -> usize {
        let id = self.next;
        self.next += 1;
        let _ = writeln!(self.text, "!{id} = {text}");
        id
    }

    /// The file and the line in it of combined line `line`.
    fn place(&self, line: u32) -> (usize, u32) {
        let i = (self.files)
            .partition_point(|f| f.first <= line)
            .saturating_sub(1);
        let first = self.files[i].first;
        (
            i,
            if line >= first {
                line - first + 1
            } else {
                line
            },
        )
    }

    fn file(&mut self, i: usize) -> usize {
        if let Some(&id) = self.nodes.get(&i) {
            return id;
        }
        let f = &self.files[i];
        let text = format!(
            "!DIFile(filename: \"{}\", directory: \"{}\")",
            escape(f.name.as_bytes()),
            escape(f.dir.as_bytes())
        );
        let id = self.node(&text);
        self.nodes.insert(i, id);
        id
    }

    /// A subprogram: function `name`, on line `line` of file `file`.
    fn subprogram(&mut self, name: &str, file: usize, line: u32) -> usize {
        let (f, name) = (self.file(file), escape(name.as_bytes()));
        let (ty, unit) = (self.ty, self.unit);
        self.node(&format!(
            "distinct !DISubprogram(name: \"{name}\", scope: !{f}, file: !{f}, line: {line}, type: !{ty}, scopeLine: {line}, spFlags: DISPFlagDefinition{}, unit: !{unit})",
            if self.debug { "" } else { " | DISPFlagOptimized" }
        ))
    }

    /// The type of variables of Kavach type `name` (`variables.rs`):
    /// a value in an object (`String`) as a pointer to its C text, the rest
    /// as the number they are.
    fn var_type(&mut self, name: &str) -> usize {
        if let Some(&id) = self.types.get(name) {
            return id;
        }
        let (size, encoding) = match name {
            "Float" => (64, "DW_ATE_float"),
            "Float32" => (32, "DW_ATE_float"),
            "Bool" => (8, "DW_ATE_boolean"),
            "Char" => (32, "DW_ATE_UTF"),
            // On Windows as `char8_t`, so Visual Studio's debugger reads
            // the text as UTF-8, not in the system's code page.
            "String" if cfg!(windows) => (8, "DW_ATE_UTF"),
            "String" => (8, "DW_ATE_signed_char"),
            _ => {
                let bits = name.trim_start_matches(|c: char| c.is_alphabetic());
                let encoding = match name.starts_with('U') {
                    true => "DW_ATE_unsigned",
                    false => "DW_ATE_signed",
                };
                (bits.parse().unwrap_or(64), encoding)
            }
        };
        let base = match name {
            "String" if cfg!(windows) => "char8_t",
            "String" => "char",
            _ => name,
        };
        let mut id = self.node(&format!(
            "!DIBasicType(name: \"{base}\", size: {size}, encoding: {encoding})"
        ));
        if name == "String" {
            id = self.node(&format!(
                "!DIDerivedType(tag: DW_TAG_pointer_type, name: \"String\", baseType: !{id}, size: 64)"
            ));
        }
        self.types.insert(name.to_string(), id);
        id
    }

    /// The `llvm.dbg.declare` of a variable marker (`variables.rs`) in
    /// `s`: `<slot> <arg> <type> <name>`.
    fn variable(&mut self, s: &mut Scope, marker: &str) -> Option<String> {
        let mut parts = marker.splitn(4, ' ');
        let (slot, arg) = (parts.next()?, parts.next()?.parse::<u32>().ok()?);
        let (ty, name) = (self.var_type(parts.next()?), parts.next()?);
        let (file, line) = self.place(s.line);
        let f = self.file(file);
        let arg = match arg {
            0 => String::new(),
            n => format!("arg: {n}, "),
        };
        let var = self.node(&format!(
            "!DILocalVariable(name: \"{}\", {arg}scope: !{}, file: !{f}, line: {line}, type: !{ty})",
            escape(name.as_bytes()),
            s.sp
        ));
        let loc = self.location(s, s.line);
        Some(format!(
            "  call void @llvm.dbg.declare(metadata ptr {slot}, metadata !{var}, metadata !DIExpression()), !dbg !{loc}"
        ))
    }

    /// The location of `s`'s line `at`.
    fn location(&mut self, s: &mut Scope, at: u32) -> usize {
        let at = at & !kavach_kir::SECRET_LINE;
        if let Some(&id) = s.at.get(&at) {
            return id;
        }
        // Code the passes inlined: as LLVM says it of its own inlining.
        let inlined = (at.checked_sub(FIRST)).and_then(|i| self.inlined.get(i as usize));
        if let Some(Inlined { line, call, of }) = inlined {
            let call = self.location(s, *call);
            let (file, line) = self.place(*line);
            let key = (of.clone(), file);
            let sp = match self.subprograms.get(&key) {
                Some(&sp) => sp,
                None => {
                    let sp = self.subprogram(shown_name(of), file, line);
                    self.subprograms.insert(key, sp);
                    sp
                }
            };
            let id = self.node(&format!(
                "!DILocation(line: {line}, scope: !{sp}, inlinedAt: !{call})"
            ));
            s.at.insert(at, id);
            return id;
        }
        let (file, line) = self.place(at);
        let scope = match s.others.get(&file) {
            _ if file == s.file => s.sp,
            Some(&id) => id,
            None => {
                let f = self.file(file);
                let id = self.node(&format!(
                    "!DILexicalBlockFile(scope: !{}, file: !{f}, discriminator: 0)",
                    s.sp
                ));
                s.others.insert(file, id);
                id
            }
        };
        let id = self.node(&format!("!DILocation(line: {line}, scope: !{scope})"));
        s.at.insert(at, id);
        id
    }
}

/// The first metadata number `ir` leaves free.
fn first_free(ir: &str) -> usize {
    (ir.lines())
        .filter_map(|l| {
            l.strip_prefix('!')?
                .split(' ')
                .next()?
                .parse::<usize>()
                .ok()
        })
        .max()
        .map_or(0, |n| n + 1)
}

/// The name and combined line of the function `define` line `head` makes:
/// a program function's own, or the symbol's with no line (the C `main`,
/// a library's export shims).
fn named<'p>(head: &'p str, program: &'p Program, symbols: &[String]) -> (&'p str, u32) {
    let symbol = (head.split_once('@'))
        .and_then(|(_, rest)| rest.split('(').next())
        .unwrap_or("");
    match symbols.iter().position(|s| s[1..] == *symbol) {
        Some(n) => (
            shown_name(&program.functions[n].name),
            program.functions[n].line,
        ),
        None => (symbol.trim_matches('"'), 0),
    }
}

/// The symbol each program function gets in place of `kv_fn_<n>`, by
/// number: its own name (`fib`), which profilers that read the symbol
/// table (perf) show; or `fib.<n>` where another function has that name
/// too, or the module already has it (`main`, a runtime or C function).
fn symbols(ir: &str, program: &Program) -> Vec<String> {
    let ident = |c: char| c.is_ascii_alphanumeric() || matches!(c, '_' | '.' | '$');
    let taken: HashSet<&str> = (ir.split('@').skip(1))
        .map(|t| t.split(|c| !ident(c)).next().unwrap_or(""))
        .collect();
    let mut count: HashMap<&str, usize> = HashMap::new();
    for f in &program.functions {
        *count.entry(shown_name(&f.name)).or_default() += 1;
    }
    (program.functions.iter().enumerate())
        .map(|(i, f)| {
            let name = shown_name(&f.name);
            let plain = count[name] == 1
                && !name.is_empty()
                && !name.starts_with("kv_")
                && !taken.contains(name);
            let symbol = match plain {
                true => name.to_string(),
                false => format!("{name}.{i}"),
            };
            format!("@\"{}\"", escape(symbol.as_bytes()))
        })
        .collect()
}

/// `line` with each `@kv_fn_<n>` named as `symbols` says.
fn renamed<'a>(line: &'a str, symbols: &[String]) -> Cow<'a, str> {
    const OLD: &str = "@kv_fn_";
    if !line.contains(OLD) {
        return Cow::Borrowed(line);
    }
    let (mut out, mut rest) = (String::with_capacity(line.len()), line);
    while let Some(at) = rest.find(OLD) {
        out.push_str(&rest[..at]);
        let after = &rest[at + OLD.len()..];
        let digits = after
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(after.len());
        match after[..digits]
            .parse::<usize>()
            .ok()
            .and_then(|n| symbols.get(n))
        {
            Some(symbol) => out.push_str(symbol),
            None => out.push_str(&rest[at..at + OLD.len() + digits]),
        }
        rest = &after[digits..];
    }
    out.push_str(rest);
    Cow::Owned(out)
}

/// `ir` (`crate::emit`) with its markers turned into debug metadata, and
/// its functions named (`symbols`).
pub(crate) fn attach(ir: &str, program: &Program) -> String {
    let symbols = symbols(ir, program);
    let next = first_free(ir);
    let (files, text, nodes) = (files(program), String::new(), HashMap::new());
    let mut m = Meta {
        files,
        next,
        text,
        nodes,
        inlined: &program.inlined,
        subprograms: HashMap::new(),
        ty: 0,
        unit: 0,
        types: HashMap::new(),
        debug: program.debug,
    };
    let main_file = m.file(0);
    let cu = m.node(&format!(
        "distinct !DICompileUnit(language: DW_LANG_C99, file: !{main_file}, producer: \"Kavach\", isOptimized: {}, runtimeVersion: 0, emissionKind: FullDebug)",
        !m.debug
    ));
    let none = m.node("!{}");
    m.ty = m.node(&format!("!DISubroutineType(types: !{none})"));
    m.unit = cu;
    let mut out = String::with_capacity(ir.len() + ir.len() / 4);
    let (mut scope, mut declared): (Option<Scope>, bool) = (None, false);
    for line in ir.lines() {
        let line = &*renamed(line, &symbols);
        if let Some(s) = scope.as_mut() {
            if let Some(n) = line.strip_prefix(MARK) {
                s.line = n.parse().unwrap_or(s.line);
                continue;
            }
            if let Some(marker) = line.strip_prefix(crate::variables::VAR) {
                if let Some(call) = m.variable(s, marker) {
                    let _ = writeln!(out, "{call}");
                    declared = true;
                }
                continue;
            }
            if line.starts_with("  ") && !line.trim_start().starts_with(';') {
                let loc = m.location(s, s.line);
                let _ = writeln!(out, "{line}, !dbg !{loc}");
                continue;
            }
            if line == "}" {
                scope = None;
            }
        } else if line.starts_with("define ")
            && let Some(head) = line.strip_suffix(" {")
        {
            let (name, at) = named(head, program, &symbols);
            let (file, local) = m.place(at);
            let sp = m.subprogram(name, file, local);
            let _ = writeln!(out, "{head} !dbg !{sp} {{");
            let (at_line, others) = (HashMap::new(), HashMap::new());
            scope = Some(Scope {
                sp,
                file,
                line: at,
                at: at_line,
                others,
            });
            continue;
        }
        out.push_str(line);
        out.push('\n');
    }
    // DWARF 4, which every Linux tool reads, and the table of calls is
    // made from (`call_places.rs`); and CodeView, which the PDB holds, on
    // Windows.
    let mut formats = vec![m.node("!{i32 2, !\"Dwarf Version\", i32 4}")];
    if cfg!(windows) {
        formats.push(m.node("!{i32 2, !\"CodeView\", i32 1}"));
    }
    let version = m.node("!{i32 2, !\"Debug Info Version\", i32 3}");
    if declared {
        out.push_str("declare void @llvm.dbg.declare(metadata, metadata, metadata)\n");
    }
    out.push_str(&m.text);
    let _ = writeln!(out, "!llvm.dbg.cu = !{{!{cu}}}");
    formats.push(version);
    let formats: Vec<String> = formats.iter().map(|f| format!("!{f}")).collect();
    let _ = writeln!(out, "!llvm.module.flags = !{{{}}}", formats.join(", "));
    out
}

#[cfg(test)]
mod tests;
