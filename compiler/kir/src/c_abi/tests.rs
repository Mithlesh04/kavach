// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Records classified as each system's C does, from the ABI documents'
//! own examples.

use super::*;

fn layout(fields: &[(Type, i128)], size: i128) -> Layout<'_> {
    Layout { size, fields }
}

#[test]
fn system_v_puts_eightbytes_in_registers_by_their_fields() {
    let point = [(Type::I32, 0), (Type::I32, 4)];
    let complex = [(Type::F64, 0), (Type::F64, 8)];
    let mixed = [(Type::I64, 0), (Type::F32, 8), (Type::F32, 12)];
    let float_int = [(Type::F32, 0), (Type::I32, 4)];
    let big = [(Type::I64, 0), (Type::I64, 8), (Type::I64, 16)];
    let (p, c, m, fi, b) = (
        layout(&point, 8),
        layout(&complex, 16),
        layout(&mixed, 16),
        layout(&float_int, 8),
        layout(&big, 24),
    );
    let got = passed(
        Rules::SysV64,
        &[Ok(&p), Ok(&c), Ok(&m), Ok(&fi), Ok(&b)],
        false,
    );
    use Part::{Float as F, Int as I};
    assert_eq!(
        got,
        vec![
            Some(Passed::Parts(vec![I])),
            Some(Passed::Parts(vec![F, F])),
            Some(Passed::Parts(vec![I, F])),
            Some(Passed::Parts(vec![I])),
            Some(Passed::Stack),
        ]
    );
    assert_eq!(returned(Rules::SysV64, &c), Returned::Parts(vec![F, F]));
    assert_eq!(returned(Rules::SysV64, &b), Returned::Hidden);
}

#[test]
fn system_v_puts_a_record_on_the_stack_when_registers_run_out() {
    let pair = [(Type::I64, 0), (Type::I64, 8)];
    let p = layout(&pair, 16);
    // Five whole numbers first, with a hidden pointer: one register left.
    let plain: Vec<Result<&Layout, Type>> = vec![Err(Type::I64); 4];
    let mut args = plain;
    args.push(Ok(&p));
    let got = passed(Rules::SysV64, &args, true);
    assert_eq!(got[4], Some(Passed::Stack));
}

#[test]
fn windows_passes_only_whole_number_sizes_in_a_register() {
    let small = [(Type::F32, 0)];
    let three = [(Type::U8, 0), (Type::U8, 1), (Type::U8, 2)];
    let complex = [(Type::F64, 0), (Type::F64, 8)];
    let (s, t, c) = (layout(&small, 4), layout(&three, 3), layout(&complex, 16));
    let got = passed(Rules::Win64, &[Ok(&s), Ok(&t), Ok(&c)], false);
    assert_eq!(
        got,
        vec![
            Some(Passed::Parts(vec![Part::Int])),
            Some(Passed::Copy),
            Some(Passed::Copy),
        ]
    );
    assert_eq!(returned(Rules::Win64, &s), Returned::Parts(vec![Part::Int]));
    assert_eq!(returned(Rules::Win64, &c), Returned::Hidden);
}

#[test]
fn arm64_puts_small_records_and_floats_alone_in_registers() {
    let point = [(Type::I32, 0), (Type::I32, 4)];
    let complex = [(Type::F64, 0), (Type::F64, 8)];
    let four = [
        (Type::F64, 0),
        (Type::F64, 8),
        (Type::F64, 16),
        (Type::F64, 24),
    ];
    let mixed = [(Type::I64, 0), (Type::F64, 8)];
    let big = [(Type::I64, 0), (Type::I64, 8), (Type::I64, 16)];
    let (p, c, f, m, b) = (
        layout(&point, 8),
        layout(&complex, 16),
        layout(&four, 32),
        layout(&mixed, 16),
        layout(&big, 24),
    );
    let got = passed(
        Rules::Aapcs64,
        &[Ok(&p), Ok(&c), Ok(&f), Ok(&m), Ok(&b)],
        false,
    );
    use Part::{Float as F, Int as I};
    assert_eq!(
        got,
        vec![
            Some(Passed::Parts(vec![I])),
            Some(Passed::Parts(vec![F, F])),
            Some(Passed::Parts(vec![F, F, F, F])),
            Some(Passed::Parts(vec![I, I])),
            Some(Passed::Copy),
        ]
    );
    assert_eq!(returned(Rules::Aapcs64, &f), Returned::Parts(vec![F; 4]));
    assert_eq!(returned(Rules::Aapcs64, &m), Returned::Parts(vec![I, I]));
    assert_eq!(returned(Rules::Aapcs64, &b), Returned::Hidden);
}

#[test]
fn arm64_puts_a_record_on_the_stack_when_registers_run_out() {
    use Part::{Float as F, Int as I};
    let complex = [(Type::F64, 0), (Type::F64, 8)];
    let pair = [(Type::I64, 0), (Type::I64, 8)];
    let (c, p) = (layout(&complex, 16), layout(&pair, 16));
    // Seven floats first: one float register left, and the record needs
    // two. It goes on the stack, the last register filled so a record
    // after it goes there too.
    let mut args: Vec<Result<&Layout, Type>> = vec![Err(Type::F64); 7];
    args.extend([Ok(&c), Ok(&c), Ok(&p)]);
    let got = passed(Rules::Aapcs64, &args, false);
    let pushed = |pad, words| Some(Passed::Pushed { pad, words });
    assert_eq!(got[7], pushed(1, vec![F, F]));
    assert_eq!(got[8], pushed(0, vec![F, F]));
    // Whole-number registers are still free.
    assert_eq!(got[9], Some(Passed::Parts(vec![I, I])));
    // Seven whole numbers: the pair can't fit in the last one.
    let mut args: Vec<Result<&Layout, Type>> = vec![Err(Type::I64); 7];
    args.push(Ok(&p));
    let got = passed(Rules::Aapcs64, &args, false);
    assert_eq!(got[7], pushed(1, vec![I, I]));
    let words = operand_words(got[7].as_ref().unwrap(), 16);
    assert_eq!(words, ["i", "i", "i"]);
}

#[test]
fn arm64_puts_each_float32_alone_in_a_register_of_its_own() {
    use Part::{Int as I, Single as S};
    let one = [(Type::F32, 0)];
    let pair = [(Type::F32, 0), (Type::F32, 4)];
    let three = [(Type::F32, 0), (Type::F32, 4), (Type::F32, 8)];
    let four = [
        (Type::F32, 0),
        (Type::F32, 4),
        (Type::F32, 8),
        (Type::F32, 12),
    ];
    let mixed = [(Type::F32, 0), (Type::I32, 4)];
    let (o, p, t, f, m) = (
        layout(&one, 4),
        layout(&pair, 8),
        layout(&three, 12),
        layout(&four, 16),
        layout(&mixed, 8),
    );
    let got = passed(Rules::Aapcs64, &[Ok(&o), Ok(&p), Ok(&t), Ok(&m)], false);
    let parts = |v: Vec<Part>| Some(Passed::Parts(v));
    assert_eq!(
        got,
        vec![
            parts(vec![S]),
            parts(vec![S, S]),
            parts(vec![S; 3]),
            parts(vec![I]),
        ]
    );
    let alone = passed(Rules::Aapcs64, &[Ok(&f)], false);
    assert_eq!(alone, [parts(vec![S; 4])]);
    // Nine `Float32`s need nine registers: the third record goes on the
    // stack as eightbytes.
    let got = passed(Rules::Aapcs64, &[Ok(&t), Ok(&t), Ok(&t)], false);
    let words = vec![Part::Float; 2];
    assert_eq!(got[2], Some(Passed::Pushed { pad: 2, words }));
    assert_eq!(returned(Rules::Aapcs64, &t), Returned::Parts(vec![S; 3]));
    assert_eq!(result_word(&returned(Rules::Aapcs64, &f)), "gggg");
    let at: Vec<i128> = Part::offsets(&[S; 3]).iter().map(|(_, o)| *o).collect();
    assert_eq!(at, [0, 4, 8]);
    // System V keeps a pair of `Float32`s in one eightbyte.
    let back = returned(Rules::SysV64, &p);
    assert_eq!(back, Returned::Parts(vec![Part::Float]));
}

#[test]
fn arm64_counts_a_union_of_floats_once_and_records_inside_whole() {
    use Part::{Float as F, Int as I, Single as S};
    // `union { float a; float b; }`, `union { float a; int b; }`, and
    // `{ double x; struct { double y, z; } }`.
    let floats = [(Type::F32, 0), (Type::F32, 0)];
    let either = [(Type::F32, 0), (Type::I32, 0)];
    let nested = [(Type::F64, 0), (Type::F64, 8), (Type::F64, 16)];
    let (u, e, n) = (layout(&floats, 4), layout(&either, 4), layout(&nested, 24));
    let got = passed(Rules::Aapcs64, &[Ok(&u), Ok(&e), Ok(&n)], false);
    let parts = |v: Vec<Part>| Some(Passed::Parts(v));
    assert_eq!(got, vec![parts(vec![S]), parts(vec![I]), parts(vec![F; 3])]);
    assert_eq!(returned(Rules::Aapcs64, &n), Returned::Parts(vec![F; 3]));
}

#[test]
fn arm64_hidden_result_pointer_takes_no_argument_register() {
    let pair = [(Type::I32, 0), (Type::I32, 4)];
    let p = layout(&pair, 8);
    let mut args: Vec<Result<&Layout, Type>> = vec![Err(Type::I64); 7];
    args.push(Ok(&p));
    // `x8` holds it on Arm64: the record still has `x7`.
    let got = passed(Rules::Aapcs64, &args, true);
    assert_eq!(got[7], Some(Passed::Parts(vec![Part::Int])));
    let got = passed(Rules::SysV64, &args[2..], true);
    assert_eq!(got[5], Some(Passed::Stack));
}

#[test]
fn every_part_has_a_letter_of_its_own() {
    for p in [Part::Int, Part::Float, Part::Single] {
        assert_eq!(Part::from_letter(p.letter()), Some(p));
    }
    // No part's letter is an operand word's: `n`, `s`, `h` or `m`.
    assert!("nshmv".chars().all(|c| Part::from_letter(c).is_none()));
}
