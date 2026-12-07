// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.time`'s `Period` in JSON (spec 14.4, "Periods"): ISO 8601 text,
//! `P1Y2M3DT4H5.5S`, written as `p.iso()` writes it and read as
//! `time.parse_period` reads it (`stdlib/time/period.kav`), step by step
//! the same way, so both engines and the Kavach code agree.

/// The limits of `Period`'s invariants: months, days and milliseconds.
const MONTHS: i128 = 12_000_000;
const DAYS: i128 = 365_000_000;
const MS: i128 = 1_000_000_000_000_000;

/// `n` and its unit, or nothing when `n` is 0.
fn part(n: i64, unit: char) -> String {
    if n == 0 {
        String::new()
    } else {
        format!("{n}{unit}")
    }
}

/// Seconds, with their milliseconds as a fraction without zeros at its
/// end; nothing for 0.
fn seconds(ms: i64) -> String {
    if ms == 0 {
        return String::new();
    }
    let sign = if ms < 0 { "-" } else { "" };
    let (whole, fraction) = (ms.unsigned_abs() / 1_000, ms.unsigned_abs() % 1_000);
    if fraction == 0 {
        return format!("{sign}{whole}S");
    }
    let shown = format!("{fraction:03}");
    format!("{sign}{whole}.{}S", shown.trim_end_matches('0'))
}

/// The text of the period of `n`: months, days and milliseconds.
pub(super) fn write(n: &[i64]) -> String {
    let (months, days, ms) = (n[0], n[1], n[2]);
    let date = format!(
        "{}{}{}",
        part(months / 12, 'Y'),
        part(months % 12, 'M'),
        part(days, 'D')
    );
    if ms == 0 {
        return if date.is_empty() {
            "PT0S".into()
        } else {
            format!("P{date}")
        };
    }
    format!(
        "P{date}T{}{}{}",
        part(ms / 3_600_000, 'H'),
        part(ms / 60_000 % 60, 'M'),
        seconds(ms % 60_000)
    )
}

/// Whether `text` is 1 to `most` digits, with no sign or spaces.
fn all_digits(text: &str, most: usize) -> bool {
    (1..=most).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit())
}

/// A number with its sign: the whole number, and the milliseconds of its
/// fraction, which only seconds may have.
fn amount(text: &str, of_seconds: bool) -> Option<(i128, i128)> {
    let (west, rest) = match text.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, text),
    };
    let parts: Vec<&str> = rest.split('.').collect();
    if parts.len() > 2 || (parts.len() == 2 && !of_seconds) || !all_digits(parts[0], 12) {
        return None;
    }
    let whole: i128 = parts[0].parse().ok()?;
    let ms: i128 = match parts.get(1) {
        None => 0,
        Some(f) if all_digits(f, 9) => format!("{f}00")[..3].parse().ok()?,
        Some(_) => return None,
    };
    Some(if west { (-whole, -ms) } else { (whole, ms) })
}

/// One half of the text, before or after its `T`: the sum of each number
/// times its unit's size, and how many numbers there were. The units come
/// in the order of `units`, each at most once.
fn total(text: &str, units: &str, sizes: &[i128]) -> Option<(i128, usize)> {
    let (mut sum, mut count, mut next) = (0, 0, 0);
    let mut number = String::new();
    for c in text.chars() {
        if c == '-' || c == '.' || c.is_ascii_digit() {
            number.push(c);
            continue;
        }
        // `units` is ASCII, so its bytes are its characters.
        let at = next + units[next..].find(c)?;
        let (whole, ms) = amount(&number, c == 'S')?;
        sum += whole * sizes[at] + ms;
        next = at + 1;
        count += 1;
        number.clear();
    }
    number.is_empty().then_some((sum, count))
}

/// Months, days and milliseconds of the period `text` writes; `None` for
/// anything else, or for one past `Period`'s invariants.
pub(super) fn read(text: &str) -> Option<[i64; 3]> {
    let (west, body) = match text.strip_prefix('-') {
        Some(b) => (true, b),
        None => (false, text),
    };
    let halves: Vec<&str> = body.strip_prefix('P')?.split('T').collect();
    if halves.len() > 2 {
        return None;
    }
    let clock = halves.get(1).copied().unwrap_or("");
    let (months, dates) = total(halves[0], "YMWD", &[12, 1, 0, 0])?;
    let (days, _) = total(halves[0], "YMWD", &[0, 0, 7, 1])?;
    let (ms, clocks) = total(clock, "HMS", &[3_600_000, 60_000, 1_000])?;
    if dates + clocks == 0 || (halves.len() == 2 && clocks == 0) {
        return None;
    }
    if months.abs() > MONTHS || days.abs() > DAYS || ms.abs() > MS {
        return None;
    }
    let sign = if west { -1 } else { 1 };
    let n = |v: i128| i64::try_from(sign * v).ok();
    Some([n(months)?, n(days)?, n(ms)?])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn periods_read_and_write() {
        let cases: &[(&str, Option<[i64; 3]>)] = &[
            ("P1Y2M3DT4H5.5S", Some([14, 3, 14_405_500])),
            ("P2W1D", Some([0, 15, 0])),
            ("-P1M1D", Some([-1, -1, 0])),
            ("P-1Y-2MT-0.5S", Some([-14, 0, -500])),
            ("PT0.1239S", Some([0, 0, 123])),
            ("PT36H", Some([0, 0, 129_600_000])),
            ("PT0S", Some([0, 0, 0])),
            ("P", None),
            ("PT", None),
            ("P1DT", None),
            ("P1D2M", None),
            ("P1Y1Y", None),
            ("P1.5D", None),
            ("PT1.5M", None),
            ("p1d", None),
            ("P1,5S", None),
            ("PT1H T1S", None),
            ("P1T1H", None),
            ("P1éD", None),
            ("P1000001Y", None),
            ("P1234567890123D", None),
            ("infinity", None),
        ];
        for (text, want) in cases {
            assert_eq!(read(text), *want, "{text}");
        }
        for (n, text) in [
            ([14, 3, 14_405_500], "P1Y2M3DT4H5.5S"),
            ([0, 0, 0], "PT0S"),
            ([0, 1, 0], "P1D"),
            ([-14, 0, -500], "P-1Y-2MT-0.5S"),
            ([0, 0, 90_061_250], "PT25H1M1.25S"),
            ([12, 0, 60_000], "P1YT1M"),
        ] {
            assert_eq!(write(&n), text);
            assert_eq!(read(text), Some(n), "{text}");
        }
    }
}
