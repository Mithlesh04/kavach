// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How C passes a record by value, on the machine the program is built
//! for (spec 10.7): the rules of Windows x64, of x86-64 System V (Linux,
//! macOS on Intel) and of Arm64 (AAPCS64: Linux, Windows and macOS on
//! Arm). The lowering copies the record into C memory and passes it as
//! these rules say; the backends follow `descriptor`.

use crate::ir::Type;

/// The calling rules of this machine's C, or `None` where records can't
/// go by value yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rules {
    Win64,
    SysV64,
    /// Arm's procedure call standard for 64 bits, which Linux, Windows
    /// and macOS on Arm share for records.
    Aapcs64,
}

impl Rules {
    pub fn here() -> Option<Rules> {
        if cfg!(all(windows, target_arch = "x86_64")) {
            Some(Rules::Win64)
        } else if cfg!(all(unix, target_arch = "x86_64")) {
            Some(Rules::SysV64)
        } else if cfg!(target_arch = "aarch64") {
            Some(Rules::Aapcs64)
        } else {
            None
        }
    }

    /// Whether a record laid out as `l` goes by value under these rules:
    /// on Arm64 not one of 2 to 4 `Float32`s alone (each in a register of
    /// its own, which the parts here don't express yet).
    pub fn takes(self, l: &Layout) -> bool {
        self != Rules::Aapcs64 || !l.floats_alone(Type::F32)
    }
}

/// An eightbyte of a record, in a whole-number or a floating register.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Int,
    Float,
}

/// How a record goes to C.
#[derive(Clone, Debug, PartialEq)]
pub enum Passed {
    /// Its eightbytes, each in a register.
    Parts(Vec<Part>),
    /// The address of a copy (Windows, for sizes other than 1, 2, 4, 8;
    /// Arm64, over 16 bytes).
    Copy,
    /// A copy on the stack (System V, for more than 16 bytes).
    Stack,
}

/// How a record comes back from C.
#[derive(Clone, Debug, PartialEq)]
pub enum Returned {
    /// In one or two registers.
    Parts(Vec<Part>),
    /// Written where a hidden first argument points.
    Hidden,
}

/// A record laid out as C has it: its size and each field's type and
/// offset.
pub struct Layout<'a> {
    pub size: i128,
    pub fields: &'a [(Type, i128)],
}

impl Layout<'_> {
    /// Arm64's homogeneous float record: 1 to 4 numbers, all of type
    /// `t`, filling it.
    fn floats_alone(&self, t: Type) -> bool {
        let n = self.fields.len() as i128;
        let size = if t == Type::F32 { 4 } else { 8 };
        (1..=4).contains(&n) && self.fields.iter().all(|(f, _)| *f == t) && self.size == n * size
    }

    /// Arm64's parts for a record of up to 16 bytes, or of up to 4
    /// `Float`s alone: each `Float` in a register of its own, else its
    /// eightbytes in whole-number registers.
    fn arm_parts(&self) -> Vec<Part> {
        if self.floats_alone(Type::F64) {
            return vec![Part::Float; self.fields.len()];
        }
        vec![Part::Int; ((self.size + 7) / 8) as usize]
    }

    /// System V's class of each eightbyte: a float register only when
    /// every field in it is a float.
    fn parts(&self) -> Vec<Part> {
        let count = ((self.size + 7) / 8) as usize;
        (0..count)
            .map(|k| {
                let (lo, hi) = (k as i128 * 8, k as i128 * 8 + 8);
                let all_floats = (self.fields.iter())
                    .filter(|(_, at)| *at >= lo && *at < hi)
                    .all(|(t, _)| matches!(t, Type::F32 | Type::F64));
                if all_floats { Part::Float } else { Part::Int }
            })
            .collect()
    }
}

/// Registers System V has for arguments: whole numbers, floats.
const SYSV_REGISTERS: (usize, usize) = (6, 8);

/// Registers Arm64 has for arguments: `x0`–`x7` and `v0`–`v7`.
const ARM_REGISTERS: (usize, usize) = (8, 8);

/// How each argument goes, given `args` (each a record's layout or a
/// plain value's type) and whether a hidden result pointer comes first.
pub fn passed(rules: Rules, args: &[Result<&Layout, Type>], hidden: bool) -> Vec<Option<Passed>> {
    let mut used = (usize::from(hidden), 0);
    args.iter()
        .map(|a| match (rules, a) {
            (_, Err(t)) => {
                match t {
                    Type::F32 | Type::F64 => used.1 += 1,
                    _ => used.0 += 1,
                }
                None
            }
            (Rules::Win64, Ok(l)) => Some(match l.size {
                1 | 2 | 4 | 8 => Passed::Parts(vec![Part::Int]),
                _ => Passed::Copy,
            }),
            // Over 16 bytes and not 4 `Float`s or fewer: the address of a
            // copy, in a whole-number register.
            (Rules::Aapcs64, Ok(l)) if l.size > 16 && !l.floats_alone(Type::F64) => {
                used.0 += 1;
                Some(Passed::Copy)
            }
            (Rules::Aapcs64, Ok(l)) => {
                let parts = l.arm_parts();
                let ints = parts.iter().filter(|p| **p == Part::Int).count();
                let floats = parts.len() - ints;
                // Whole in registers, or whole on the stack, and no later
                // argument of its kind in registers.
                if used.0 + ints > ARM_REGISTERS.0 || used.1 + floats > ARM_REGISTERS.1 {
                    if ints > 0 {
                        used.0 = ARM_REGISTERS.0;
                    } else {
                        used.1 = ARM_REGISTERS.1;
                    }
                    Some(Passed::Stack)
                } else {
                    used = (used.0 + ints, used.1 + floats);
                    Some(Passed::Parts(parts))
                }
            }
            (Rules::SysV64, Ok(l)) if l.size > 16 => Some(Passed::Stack),
            (Rules::SysV64, Ok(l)) => {
                let parts = l.parts();
                let ints = parts.iter().filter(|p| **p == Part::Int).count();
                let floats = parts.len() - ints;
                // A record goes whole in registers or whole on the stack.
                if used.0 + ints > SYSV_REGISTERS.0 || used.1 + floats > SYSV_REGISTERS.1 {
                    Some(Passed::Stack)
                } else {
                    used = (used.0 + ints, used.1 + floats);
                    Some(Passed::Parts(parts))
                }
            }
        })
        .collect()
}

/// How a record result comes back.
pub fn returned(rules: Rules, l: &Layout) -> Returned {
    match rules {
        Rules::Win64 => match l.size {
            1 | 2 | 4 | 8 => Returned::Parts(vec![Part::Int]),
            _ => Returned::Hidden,
        },
        Rules::SysV64 if l.size > 16 => Returned::Hidden,
        Rules::SysV64 => Returned::Parts(l.parts()),
        // Through `x8`, which a hidden result pointer takes on Arm64.
        Rules::Aapcs64 if l.size > 16 && !l.floats_alone(Type::F64) => Returned::Hidden,
        Rules::Aapcs64 => Returned::Parts(l.arm_parts()),
    }
}

fn letter(p: Part) -> char {
    match p {
        Part::Int => 'i',
        Part::Float => 'f',
    }
}

/// The text the backends read for a call (`RtOp::CallC`): the result,
/// `|`, then one word per operand after the target, joined by `,`.
/// Result: `v` (nothing), `n` (a plain value) or its parts (`i`, `f`,
/// `if`, …) written to the `m` operand. Operands: `n` a plain argument,
/// `i` or `f` one part of a record, `s<size>` the address of a copy that
/// goes on the stack, `h<size>` the hidden result pointer, `m` where the
/// result's parts go (not an argument).
pub fn descriptor(result: &str, operands: &[String]) -> String {
    format!("{result}|{}", operands.join(","))
}

/// The result word for `returned`.
pub fn result_word(r: &Returned) -> String {
    match r {
        Returned::Parts(parts) => parts.iter().map(|p| letter(*p)).collect(),
        Returned::Hidden => "v".into(),
    }
}

/// The operand words for one argument passed as `p`.
pub fn operand_words(p: &Passed, size: i128) -> Vec<String> {
    match p {
        Passed::Parts(parts) => parts.iter().map(|p| letter(*p).to_string()).collect(),
        Passed::Copy => vec!["n".into()],
        Passed::Stack => vec![format!("s{size}")],
    }
}

#[cfg(test)]
mod tests;
