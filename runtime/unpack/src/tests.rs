// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

use super::*;

/// Something shaped like a program: repeats, with some noise.
fn sample() -> Vec<u8> {
    (0..200_000u32)
        .map(|i| (i % 251) as u8 ^ (i / 1000) as u8)
        .collect()
}

#[test]
fn each_method_gives_back_the_same_bytes() {
    let program = sample();
    for method in [Method::Deflate, Method::Xz] {
        let mut file = b"the starter".to_vec();
        file.extend(pack(&program, method).unwrap());
        let t = trailer(&file).expect("a trailer");
        assert_eq!(t.method, method);
        assert_eq!(t.unpacked_len, program.len() as u64);
        assert!(t.packed_len < program.len() as u64 / 2, "{method:?} packs");
        assert_eq!(unpack(&file).unwrap(), program, "{method:?}");
    }
}

#[test]
fn a_file_without_a_trailer_is_not_packed() {
    assert_eq!(
        trailer(b"an ordinary program, long enough for a trailer"),
        None
    );
    assert_eq!(trailer(b"short"), None);
}

#[test]
fn a_damaged_program_is_refused() {
    let mut file = pack(&sample(), Method::Deflate).unwrap();
    let flip = file.len() - TRAILER - 1;
    file[flip] ^= 0xff;
    assert!(unpack(&file).is_err());
}

/// xorshift64*: deterministic, so a failure reproduces.
fn rng(mut seed: u64) -> impl FnMut() -> u64 {
    move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
}

fn cases(default: usize) -> usize {
    std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(default)
}

/// A trailer saying anything about a packed program: `kavach version`
/// reads any file it is given.
fn trailer_saying(method: u64, packed_len: u64, unpacked_len: u64, hash: u64) -> Vec<u8> {
    let mut t = MAGIC.to_vec();
    for word in [method, packed_len, unpacked_len, hash] {
        t.extend_from_slice(&word.to_le_bytes());
    }
    t
}

/// A trailer claiming more bytes than memory holds is an error, not a
/// crash (it was a capacity overflow).
#[test]
fn a_hostile_length_is_refused() {
    let packed = pack(b"tiny", Method::Xz).unwrap();
    let body = &packed[..packed.len() - TRAILER];
    for claim in [u64::MAX, u64::MAX / 2, 1 << 62] {
        let mut file = body.to_vec();
        file.extend(trailer_saying(2, body.len() as u64, claim, 0));
        assert!(unpack(&file).is_err(), "{claim}");
    }
}

/// Byte soup and damaged packed programs never panic the reader: each
/// is unpacked or refused.
#[test]
fn hostile_files_never_panic() {
    let mut next = rng(0x00AC_4ED5);
    let good: Vec<Vec<u8>> = [Method::Deflate, Method::Xz]
        .map(|m| pack(&sample()[..5000], m).unwrap())
        .into();
    for _ in 0..cases(300) {
        let mut file = match next() % 3 {
            0 => (0..next() % 200).map(|_| next() as u8).collect(),
            _ => good[(next() % 2) as usize].clone(),
        };
        if !file.is_empty() {
            for _ in 0..1 + next() % 8 {
                let at = (next() % file.len() as u64) as usize;
                file[at] = next() as u8;
            }
        }
        if next().is_multiple_of(4) {
            // A trailer whose numbers are anything.
            let words = [
                1 + next() % 2,
                next() % 6000,
                next() >> (next() % 64),
                next(),
            ];
            file.extend(trailer_saying(words[0], words[1], words[2], words[3]));
        }
        let _ = trailer(&file);
        let _ = unpack(&file);
    }
}
