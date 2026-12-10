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
}

/// A piece of a record in a register: an eightbyte in a whole-number or a
/// floating register, or on Arm64 a `Float32` in a floating register of
/// its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Part {
    Int,
    Float,
    Single,
}

impl Part {
    /// The type the part is passed as.
    pub fn ty(self) -> Type {
        match self {
            Part::Int => Type::I64,
            Part::Float => Type::F64,
            Part::Single => Type::F32,
        }
    }

    /// Its letter in a descriptor.
    pub fn letter(self) -> char {
        match self {
            Part::Int => 'i',
            Part::Float => 'f',
            Part::Single => 'g',
        }
    }

    /// The part a descriptor's letter names.
    pub fn from_letter(c: char) -> Option<Part> {
        [Part::Int, Part::Float, Part::Single]
            .into_iter()
            .find(|p| p.letter() == c)
    }

    /// Each of `parts` with its offset in the record: 8 bytes apart, or 4
    /// for `Single`s.
    pub fn offsets(parts: &[Part]) -> Vec<(Part, i128)> {
        let mut at = 0;
        (parts.iter())
            .map(|p| {
                let here = at;
                at += if *p == Part::Single { 4 } else { 8 };
                (*p, here)
            })
            .collect()
    }
}

/// How a record goes to C.
#[derive(Clone, Debug, PartialEq)]
pub enum Passed {
    /// Its parts, each in a register.
    Parts(Vec<Part>),
    /// The address of a copy (Windows, for sizes other than 1, 2, 4, 8;
    /// Arm64, over 16 bytes).
    Copy,
    /// A copy on the stack (System V, for more than 16 bytes).
    Stack,
    /// Arm64's copy on the stack, once registers of its kind run out:
    /// `pad` unused registers of the kind of `words` filled first, so it
    /// and later arguments of that kind go on the stack, then its
    /// eightbytes, as plain values (Cranelift can't copy a record to the
    /// stack on Arm64).
    Pushed { pad: usize, words: Vec<Part> },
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
    /// Arm64's homogeneous float record: 1 to 4 numbers of type `t` one
    /// after another, filling it, how many it holds; the fields of a
    /// union, which overlap, count once.
    fn floats_alone(&self, t: Type) -> Option<usize> {
        let one = if t == Type::F32 { 4 } else { 8 };
        let n = self.size / one;
        let alone = (1..=4).contains(&n)
            && self.size % one == 0
            && (self.fields.iter()).all(|(f, at)| *f == t && at % one == 0);
        alone.then_some(n as usize)
    }

    /// Arm64's parts for a record of up to 16 bytes, or of up to 4
    /// `Float`s or `Float32`s alone: each of those in a register of its
    /// own, else its eightbytes in whole-number registers.
    fn arm_parts(&self) -> Vec<Part> {
        if let Some(n) = self.floats_alone(Type::F64) {
            return vec![Part::Float; n];
        }
        if let Some(n) = self.floats_alone(Type::F32) {
            return vec![Part::Single; n];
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
/// plain value's type) and whether a hidden result pointer comes first
/// (on Arm64 in `x8`, which no argument takes).
pub fn passed(rules: Rules, args: &[Result<&Layout, Type>], hidden: bool) -> Vec<Option<Passed>> {
    let mut used = (usize::from(hidden && rules != Rules::Aapcs64), 0);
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
            (Rules::Aapcs64, Ok(l)) if l.size > 16 && l.floats_alone(Type::F64).is_none() => {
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
                    let (kind, used, all) = match ints > 0 {
                        true => (Part::Int, &mut used.0, ARM_REGISTERS.0),
                        false => (Part::Float, &mut used.1, ARM_REGISTERS.1),
                    };
                    let pad = all.saturating_sub(*used);
                    *used = all;
                    let words = vec![kind; ((l.size + 7) / 8) as usize];
                    Some(Passed::Pushed { pad, words })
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
        Rules::Aapcs64 if l.size > 16 && l.floats_alone(Type::F64).is_none() => Returned::Hidden,
        Rules::Aapcs64 => Returned::Parts(l.arm_parts()),
    }
}

/// The text the backends read for a call (`RtOp::CallC`): the result,
/// `|`, then one word per operand after the target, joined by `,`.
/// Result: `v` (nothing), `n` (a plain value) or its parts (`i`, `f`,
/// `g`, `if`, …, as `Part::letter`) written to the `m` operand, each at
/// its offset (`Part::offsets`). Operands: `n` a plain argument, `i`,
/// `f` or `g` one part of a record, `s<size>` the address of a copy that
/// goes on the stack, `h<size>` the hidden result pointer, `m` where the
/// result's parts go (not an argument).
pub fn descriptor(result: &str, operands: &[String]) -> String {
    format!("{result}|{}", operands.join(","))
}

/// The text the backends read for an export of a library that takes or
/// gives records by value (spec 10.10, decision 0228), in `descriptor`'s
/// form, one word per parameter of the function made for it: `n` a plain
/// argument (each part of a record in registers is one), `s<size>` the
/// address of the copy C put on the stack, `h<size>` the hidden result
/// pointer, `m<size>` memory the export makes for the result, which isn't
/// an argument. Result: `n` the function's own, or the parts the export
/// gives back (`ff`, …), read from the `m` memory.
pub fn export_descriptor(result: &str, words: &[String]) -> String {
    descriptor(result, words)
}

/// The result word for `returned`.
pub fn result_word(r: &Returned) -> String {
    match r {
        Returned::Parts(parts) => parts.iter().map(|p| p.letter()).collect(),
        Returned::Hidden => "v".into(),
    }
}

/// The operand words for one argument passed as `p`.
pub fn operand_words(p: &Passed, size: i128) -> Vec<String> {
    match p {
        Passed::Parts(parts) => parts.iter().map(|p| p.letter().to_string()).collect(),
        Passed::Copy => vec!["n".into()],
        Passed::Stack => vec![format!("s{size}")],
        Passed::Pushed { pad, words } => (words.iter().take(1).cycle().take(*pad))
            .chain(words)
            .map(|p| p.letter().to_string())
            .collect(),
    }
}

#[cfg(test)]
mod tests;
