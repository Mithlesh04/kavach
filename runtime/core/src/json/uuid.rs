// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.uuid`'s `Uuid` in JSON (spec 14.36): its text, written as
//! `display()` writes it and read as `uuid.parse` reads it
//! (`stdlib/uuid/uuid.kav`). A UUID is held as its high and low 64 bits,
//! each as an `Int` holds them.

/// The text of the UUID whose high and low 64 bits are `n`: lower case,
/// in groups of 8, 4, 4, 4 and 12 digits.
pub(super) fn write(n: &[i64]) -> String {
    let bits = (u128::from(n[0] as u64) << 64) | u128::from(n[1] as u64);
    let h = format!("{bits:032x}");
    format!(
        "{}-{}-{}-{}-{}",
        &h[..8],
        &h[8..12],
        &h[12..16],
        &h[16..20],
        &h[20..]
    )
}

/// The high and low 64 bits of the UUID `text` writes: 36 characters,
/// digits in either case with a `-` between the groups; `None` for
/// anything else.
pub(super) fn read(text: &str) -> Option<[i64; 2]> {
    let b = text.as_bytes();
    if b.len() != 36 {
        return None;
    }
    let mut bits: u128 = 0;
    for (i, &c) in b.iter().enumerate() {
        if matches!(i, 8 | 13 | 18 | 23) {
            if c != b'-' {
                return None;
            }
            continue;
        }
        let digit = char::from(c).to_digit(16)?;
        bits = (bits << 4) | u128::from(digit);
    }
    Some([(bits >> 64) as u64 as i64, bits as u64 as i64])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uuids_read_and_write() {
        let text = "0190163d-8694-739b-aea5-966c26f8ad91";
        let n = read(text).unwrap();
        assert_eq!(n[0], 0x0190_163d_8694_739b);
        assert_eq!(n[1] as u64, 0xaea5_966c_26f8_ad91);
        assert_eq!(write(&n), text);
        assert_eq!(read(&text.to_uppercase()), Some(n));
        assert_eq!(write(&[0, 0]), "00000000-0000-0000-0000-000000000000");
        assert_eq!(write(&[-1, -1]), "ffffffff-ffff-ffff-ffff-ffffffffffff");
        for bad in [
            "",
            "0190163d8694739baea5966c26f8ad91",
            "{0190163d-8694-739b-aea5-966c26f8ad91}",
            "0190163d-8694-739b-aea5-966c26f8ad9g",
            "0190163d-8694-739b-aea50966c26f8ad91",
            "0190163d-8694-739b-aea5-966c26f8ad9é",
            "+190163d-8694-739b-aea5-966c26f8ad91",
        ] {
            assert_eq!(read(bad), None, "{bad}");
        }
    }
}
