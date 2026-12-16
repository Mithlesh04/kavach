// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A program built for a board (spec 10.19, decision 0222): checked for
//! the `no_heap` profile as lowered with no optional pass, then built by
//! the LLVM backend for the board's processor.

use kavach_driver::Compiled;
use kavach_driver::board::Board;
use kavach_kir::Program;
use std::path::Path;

/// Why a board build stopped.
pub enum BoardError {
    /// The native compiler doesn't support something yet.
    Unsupported(kavach_lower::Unsupported),
    /// Lines that need what a board doesn't have: the program's line and
    /// why, in the order of the lines.
    NoHeap(Vec<(u32, String)>),
    /// Building or linking failed.
    Failed(String),
}

/// The program `c` as a board builds it, or the lines the `no_heap`
/// profile refuses. The check reads the program with no optional pass
/// on; the code is the optimized program's, unless an optimization made
/// it need something a board doesn't have.
pub fn board_program(c: &Compiled) -> Result<Program, BoardError> {
    let mut plain = kavach_lower::lower_without_passes(c).map_err(BoardError::Unsupported)?;
    let refused = for_a_board(&mut plain);
    if !refused.is_empty() {
        return Err(BoardError::NoHeap(refused));
    }
    let mut fast = kavach_lower::lower_with(c, &[]).map_err(BoardError::Unsupported)?;
    Ok(match for_a_board(&mut fast).is_empty() {
        true => fast,
        false => plain,
    })
}

/// `program` as a board keeps it (values by value, no `--version`
/// text), and the lines the `no_heap` profile refuses.
fn for_a_board(program: &mut Program) -> Vec<(u32, String)> {
    // A board's runtime shows a panic's own line only.
    program.forget_inlined();
    let mut refused = kavach_kir::by_value::run(program);
    kavach_kir::no_heap::strip_start(program);
    refused.extend(kavach_kir::no_heap::check(program));
    refused.sort_by_key(|(line, _)| *line);
    refused.dedup_by_key(|(line, _)| *line);
    refused
}

/// Builds `c` for `board` into the ELF file `out`.
pub fn build_board(c: &Compiled, board: &Board, out: &Path) -> Result<(), BoardError> {
    let program = board_program(c)?;
    let target = kavach_backend_llvm::board::Board {
        target: board.target.clone(),
        cpu: board.cpu.clone(),
        linker_script: board.linker_script.clone(),
        tasks: board.tasks,
        c: board
            .c
            .iter()
            .flat_map(|p| {
                p.sources.iter().map(|s| kavach_backend_llvm::board::CFile {
                    source: s.clone(),
                    defines: p.defines.clone(),
                    includes: p.includes.clone(),
                })
            })
            .collect(),
    };
    kavach_backend_llvm::board::build(&program, out, &target).map_err(BoardError::Failed)
}
