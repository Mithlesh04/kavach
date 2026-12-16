// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The line of each place in LLVM's object file, and the calls that were
//! inlined around it, from its debug information (DWARF).

use super::base;
use crate::debug::{File, files};
use gimli::{EndianSlice, LittleEndian};
use kavach_kir::Program;
use object::read::{File as Object, Object as _, ObjectSection as _, ObjectSymbol as _};
use object::{RelocationKind, RelocationTarget, SectionKind};
use std::collections::HashMap;

type Slice<'a> = EndianSlice<'a, LittleEndian>;

/// The lines of the code, from its debug information.
pub(super) struct Lines {
    /// Where each stretch of code starts, with its line (0 for none, as
    /// after the last), in order.
    rows: Vec<(u64, u32)>,
    /// The code of each inlined call: its start and end, how deep it is
    /// among them, and the call's line.
    inlined: Vec<(u64, u64, usize, u32)>,
}

impl Lines {
    pub(super) fn read(file: &Object<'_>, program: &Program) -> Result<Lines, String> {
        let sections: HashMap<String, Vec<u8>> = (file.sections())
            .filter_map(|s| {
                let name = s.name().ok()?.to_string();
                name.starts_with(".debug_")
                    .then(|| Some((name, placed(file, &s)?)))?
            })
            .collect();
        let load = |id: gimli::SectionId| -> Result<Slice<'_>, gimli::Error> {
            let bytes = sections.get(id.name()).map_or(&[][..], Vec::as_slice);
            Ok(EndianSlice::new(bytes, LittleEndian))
        };
        let mut lines = Lines {
            rows: Vec::new(),
            inlined: Vec::new(),
        };
        let dwarf = gimli::Dwarf::load(load).map_err(said)?;
        let mut files = files(program);
        files.retain(|f| !f.std);
        let mut units = dwarf.units();
        while let Some(header) = units.next().map_err(said)? {
            let unit = dwarf.unit(header).map_err(said)?;
            lines.unit(&dwarf, &unit, &files).map_err(said)?;
        }
        lines.rows.sort_by_key(|r| r.0);
        lines.inlined.sort_unstable();
        Ok(lines)
    }

    /// One unit's rows and inlined calls.
    fn unit(
        &mut self,
        dwarf: &gimli::Dwarf<Slice<'_>>,
        unit: &gimli::Unit<Slice<'_>>,
        files: &[File],
    ) -> Result<(), gimli::Error> {
        let Some(program) = unit.line_program.clone() else {
            return Ok(());
        };
        // The first line of each file the unit names, in the whole program;
        // not a standard library module's, whose calls no panic lists.
        let header = program.header().clone();
        let text = |v| -> Option<String> {
            let v = dwarf.attr_string(unit, v).ok()?;
            Some(v.to_string_lossy().into_owned())
        };
        let home = unit.comp_dir.map(|d| d.to_string_lossy().into_owned());
        let home = home.unwrap_or_default();
        let first = |n: u64| -> Option<u32> {
            let file = header.file(n)?;
            let name = text(file.path_name())?;
            let dir = file.directory(&header).and_then(text).unwrap_or_default();
            let of = |f: &&File| f.name == name && (f.dir == dir || f.dir.is_empty());
            let exact = files.iter().find(|f| f.name == name && f.dir == dir);
            Some(
                exact
                    .or_else(|| files.iter().filter(|_| dir == home).find(of))?
                    .first,
            )
        };
        let mut known = HashMap::new();
        let mut line_of = |file: u64, line: u64| {
            let first = known.entry(file).or_insert_with(|| first(file));
            match (line, first) {
                (1.., Some(first)) => first.saturating_add(line as u32 - 1),
                _ => 0,
            }
        };
        let mut rows = program.rows();
        while let Some((_, row)) = rows.next_row()? {
            let line = match row.line() {
                Some(l) if !row.end_sequence() => line_of(row.file_index(), l.get()),
                _ => 0,
            };
            self.rows.push((row.address(), line));
        }
        let mut entries = unit.entries();
        let mut depth = 0isize;
        while let Some((delta, entry)) = entries.next_dfs()? {
            depth += delta;
            if entry.tag() != gimli::DW_TAG_inlined_subroutine {
                continue;
            }
            let number = |at| -> Result<u64, gimli::Error> {
                Ok(entry
                    .attr_value(at)?
                    .and_then(|v| v.udata_value())
                    .unwrap_or(0))
            };
            let file = match entry.attr_value(gimli::DW_AT_call_file)? {
                Some(gimli::AttributeValue::FileIndex(n)) => n,
                _ => number(gimli::DW_AT_call_file)?,
            };
            let call = line_of(file, number(gimli::DW_AT_call_line)?);
            let mut ranges = dwarf.die_ranges(unit, entry)?;
            while let Some(r) = ranges.next()? {
                let depth = depth.unsigned_abs();
                self.inlined.push((r.begin, r.end, depth, call));
            }
        }
        Ok(())
    }

    /// For each of `sites`, in order of their addresses: the line of the
    /// call there, then the lines of the calls that were inlined around
    /// it, innermost first.
    pub(super) fn of(&self, sites: &[(u64, usize, u32)]) -> Vec<Vec<u32>> {
        let (mut next, mut around) = (0, Vec::new());
        (sites.iter())
            .map(|(after, ..)| {
                let at = after - 1;
                while let Some(i) = self.inlined.get(next).filter(|i| i.0 <= at) {
                    around.push(*i);
                    next += 1;
                }
                around.retain(|(_, end, ..)| *end > at);
                around.sort_by_key(|(_, _, depth, _)| std::cmp::Reverse(*depth));
                let row = self.rows.partition_point(|r| r.0 <= at);
                let own = self.rows[..row].last().map_or(0, |r| r.1);
                std::iter::once(own)
                    .chain(around.iter().map(|(.., call)| *call))
                    .filter(|line| *line != 0)
                    .collect()
            })
            .collect()
    }
}

fn said(e: gimli::Error) -> String {
    format!("LLVM's line tables: {e}")
}

/// Debug section `s` with the addresses in it filled in, as a linker
/// would, code at its `base`.
fn placed(file: &Object<'_>, s: &object::read::Section<'_, '_>) -> Option<Vec<u8>> {
    let mut data = s.data().ok()?.to_vec();
    for (at, r) in s.relocations() {
        let at = at as usize;
        let width = usize::from(r.size() / 8);
        let here = data.get_mut(at..at.checked_add(width)?)?;
        let mut bytes = [0u8; 8];
        let (section, address) = match r.target() {
            RelocationTarget::Symbol(i) => {
                let symbol = file.symbol_by_index(i).ok()?;
                (symbol.section_index(), symbol.address())
            }
            RelocationTarget::Section(i) => (Some(i), 0),
            _ => continue,
        };
        let code = section
            .filter(|_| r.kind() == RelocationKind::Absolute)
            .and_then(|i| file.section_by_index(i).ok())
            .filter(|s| s.kind() == SectionKind::Text)
            .map_or(0, |s| base(s.index()));
        let kept = match r.has_implicit_addend() {
            true => {
                bytes[..width].copy_from_slice(here);
                u64::from_le_bytes(bytes)
            }
            false => 0,
        };
        let value = code
            .wrapping_add(address)
            .wrapping_add(kept)
            .wrapping_add(r.addend() as u64);
        here.copy_from_slice(&value.to_le_bytes()[..width]);
    }
    Some(data)
}
