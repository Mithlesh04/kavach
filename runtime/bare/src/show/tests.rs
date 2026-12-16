// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A board prints what every other system prints.

use super::*;
use kavach_kir::{TYPE_CODES, type_code};

#[test]
fn floats_print_as_everywhere() {
    for f in [
        0.0,
        -0.0,
        1.0,
        2.5,
        -3.25,
        0.1,
        1e-5,
        9.9e-6,
        1e15,
        1e16,
        1e300,
        123456.789,
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::MIN_POSITIVE,
        f64::MAX,
    ] {
        let mut line = Line::default();
        float(&mut line, f);
        assert_eq!(line.as_str(), kavach_runtime_core::format_float(f), "{f}");
    }
}

#[test]
fn float32s_print_as_everywhere() {
    for f in [
        0.0f32,
        1.0,
        2.5,
        0.1,
        1e-6,
        3.4e38,
        f32::NAN,
        f32::INFINITY,
        16777216.0,
    ] {
        let mut line = Line::default();
        float32(&mut line, f);
        assert_eq!(line.as_str(), kavach_runtime_core::format_float32(f), "{f}");
    }
}

#[test]
fn type_codes_match_the_compilers() {
    for t in TYPE_CODES
        .iter()
        .filter(|t| t.is_int() || **t == kavach_kir::Type::Char)
    {
        let (name, signed, _) = int_type(type_code(*t) as i32);
        assert_eq!(name, t.kavach_name());
        assert_eq!(signed, t.is_signed(), "{name}");
    }
}

#[test]
fn messages_read_as_on_other_systems() {
    let i32_code = type_code(kavach_kir::Type::I32) as i32;
    let u8_code = type_code(kavach_kir::Type::U8) as i32;
    let cases = [
        (
            overflow('+' as i32, 2147483647, 1, i32_code),
            "integer overflow: 2147483647 + 1 doesn't fit in Int32",
        ),
        (
            overflow('<' as i32, 1, 40, i32_code),
            "integer overflow: 1 << 40 doesn't fit in Int32",
        ),
        (
            neg_overflow(-128, 0),
            "integer overflow: -(-128) doesn't fit in Int8",
        ),
        (doesnt_fit(300, 3, u8_code), "300 doesn't fit in UInt8"),
        (
            bad_index(5, 3),
            &kavach_runtime_core::list_index_panic(5, 3),
        ),
        (
            bad_index(1, 1),
            &kavach_runtime_core::list_index_panic(1, 1),
        ),
    ];
    for (line, want) in cases {
        assert_eq!(line.as_str(), want);
    }
    assert_eq!(range(u8_code), (0, 255));
    assert_eq!(range(i32_code), (i32::MIN as i128, i32::MAX as i128));
}

#[test]
fn lines_are_found_in_their_files() {
    let table = "1\tmain.kav\n40\tstd/text.kav\tstd";
    assert_eq!(location(table, 3), ("main.kav", 3));
    assert_eq!(location(table, 42), ("std/text.kav", 3));
    assert_eq!(location("a.kav", 7), ("a.kav", 7));
    assert_eq!(SECRET_LINE as u32, kavach_kir::SECRET_LINE);
    assert_eq!(location(table, 42 | SECRET_LINE), ("std/text.kav", 3));
}

#[test]
fn a_line_keeps_what_fits() {
    let mut line = Line::default();
    for _ in 0..20 {
        line.push("0123456789");
    }
    assert_eq!(line.as_bytes().len(), 96);
}
