// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.base64` (spec 14.20): bytes as text and back, in the standard
//! alphabet or the URL-safe one (RFC 4648). Decoding is strict, so one
//! value has one text: signed tokens rely on that.

/// Why text isn't base64 (`Base64Error`).
#[derive(Debug, PartialEq)]
pub enum Base64Fail {
    /// A character outside the alphabet, at this character index.
    BadCharacter(usize),
    /// A length no encoding gives.
    BadLength,
    /// `=` where it doesn't belong, or missing where it must be.
    BadPadding,
    /// Bits after the last byte that aren't zero.
    ExtraBits,
}

const STANDARD: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
const URL: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";

/// `data` as base64: URL-safe when `url`, with `=` padding when `pad`.
pub fn encode(data: &[u8], url: bool, pad: bool) -> String {
    let digits = if url { URL } else { STANDARD };
    let mut out = String::with_capacity(data.len().div_ceil(3) * 4);
    for chunk in data.chunks(3) {
        let n = chunk
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, b)| n | u32::from(*b) << (16 - 8 * i));
        for i in 0..=chunk.len() {
            out.push(digits[(n >> (18 - 6 * i) & 63) as usize] as char);
        }
        if pad {
            for _ in chunk.len()..3 {
                out.push('=');
            }
        }
    }
    out
}

/// The bytes `text` encodes, in the alphabet `url` picks. Padding may be
/// left out; when it is there, it must be right.
pub fn decode(text: &str, url: bool) -> Result<Vec<u8>, Base64Fail> {
    let digits = if url { URL } else { STANDARD };
    let chars: Vec<char> = text.chars().collect();
    let pads = chars.iter().rev().take_while(|c| **c == '=').count();
    let body = &chars[..chars.len() - pads];
    let value = |c: char| {
        u8::try_from(c)
            .ok()
            .and_then(|b| digits.iter().position(|d| *d == b))
    };
    // The first fault in the order of `Base64Fail` wins: a bad character
    // anywhere, then a bad length, then bad padding. An `=` is padding,
    // never a bad character, even where it doesn't belong.
    if let Some(i) = body.iter().position(|c| *c != '=' && value(*c).is_none()) {
        return Err(Base64Fail::BadCharacter(i));
    }
    if body.len() % 4 == 1 {
        return Err(Base64Fail::BadLength);
    }
    let pads_wrong = pads > 2 || (pads > 0 && !(body.len() + pads).is_multiple_of(4));
    if body.contains(&'=') || pads_wrong {
        return Err(Base64Fail::BadPadding);
    }
    let values: Vec<u32> = body
        .iter()
        .map(|c| value(*c).unwrap_or(0) as u32)
        .collect();
    let mut out = Vec::with_capacity(values.len() * 3 / 4);
    for group in values.chunks(4) {
        let n = group
            .iter()
            .enumerate()
            .fold(0u32, |n, (i, v)| n | v << (18 - 6 * i));
        let bytes = group.len() - 1;
        // The bits past the last whole byte must be zero.
        if n & ((1 << (24 - 8 * bytes)) - 1) != 0 {
            return Err(Base64Fail::ExtraBits);
        }
        for i in 0..bytes {
            out.push((n >> (16 - 8 * i)) as u8);
        }
    }
    Ok(out)
}

/// `Bytes` written in JSON (spec 2.12): standard base64, padded.
pub fn to_json(data: &[u8]) -> String {
    encode(data, false, true)
}

/// `Bytes` read from JSON: standard base64 or the URL-safe kind, padded
/// or not, as Protocol Buffers' JSON reads them; `None` for other text.
pub fn from_json(text: &str) -> Option<Vec<u8>> {
    decode(text, false).or_else(|_| decode(text, true)).ok()
}

#[cfg(test)]
mod tests {
    #[test]
    fn bytes_in_json_read_both_alphabets() {
        assert_eq!(super::to_json(b"hi?"), "aGk/");
        assert_eq!(super::from_json("aGk/"), Some(b"hi?".to_vec()));
        assert_eq!(super::from_json("aGk_"), Some(b"hi?".to_vec()));
        assert_eq!(super::from_json("aGk"), Some(b"hi".to_vec()));
        assert_eq!(super::from_json("aGk="), Some(b"hi".to_vec()));
        assert_eq!(super::from_json("not base64!"), None);
    }

    use super::*;

    #[test]
    fn rfc_4648_vectors_go_both_ways() {
        let cases = [
            ("", ""),
            ("f", "Zg=="),
            ("fo", "Zm8="),
            ("foo", "Zm9v"),
            ("foob", "Zm9vYg=="),
            ("fooba", "Zm9vYmE="),
            ("foobar", "Zm9vYmFy"),
        ];
        for (plain, coded) in cases {
            assert_eq!(encode(plain.as_bytes(), false, true), coded);
            assert_eq!(decode(coded, false).unwrap(), plain.as_bytes());
            let bare = coded.trim_end_matches('=');
            assert_eq!(encode(plain.as_bytes(), false, false), bare);
            assert_eq!(decode(bare, false).unwrap(), plain.as_bytes());
        }
        assert_eq!(encode(&[0xfb, 0xff], true, false), "-_8");
        assert_eq!(decode("-_8", true).unwrap(), [0xfb, 0xff]);
    }

    #[test]
    fn decoding_is_strict() {
        assert_eq!(decode("Zm9v!", false), Err(Base64Fail::BadCharacter(4)));
        assert_eq!(decode("-_8", false), Err(Base64Fail::BadCharacter(0)));
        assert_eq!(decode("Zm9vY", false), Err(Base64Fail::BadLength));
        assert_eq!(decode("Zg=", false), Err(Base64Fail::BadPadding));
        assert_eq!(decode("Zg===", false), Err(Base64Fail::BadPadding));
        assert_eq!(decode("Z=g=", false), Err(Base64Fail::BadPadding));
        assert_eq!(decode("Zh==", false), Err(Base64Fail::ExtraBits));
    }

    #[test]
    fn a_bad_character_wins_over_padding_and_length() {
        assert_eq!(decode("Z=g!", false), Err(Base64Fail::BadCharacter(3)));
        assert_eq!(decode("a+bcd", true), Err(Base64Fail::BadCharacter(1)));
        assert_eq!(decode("Zm=9v", false), Err(Base64Fail::BadLength));
    }
}
