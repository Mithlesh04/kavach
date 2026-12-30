// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! H.264's bits (decision 0331): reading a unit's header fields, as
//! VA-API's decoders need them, and writing the parameter sets its
//! encoders take. A unit's bytes carry emulation prevention: a 3 after
//! two zeros, so no start code appears inside a unit.

// Used by the VA-API code on Linux; elsewhere only its tests run.
#![cfg_attr(not(target_os = "linux"), allow(dead_code))]

/// Why reading stopped: the unit ended before its fields did.
pub(crate) const SHORT: &str = "an H.264 unit ends before its header does";

/// Reads a unit's bits, the emulation prevention bytes taken out.
pub(crate) struct Reader {
    data: Vec<u8>,
    /// The next bit, counted from the unit's first.
    at: usize,
}

impl Reader {
    /// A reader of `unit`, from its header byte.
    pub(crate) fn new(unit: &[u8]) -> Reader {
        let mut data = Vec::with_capacity(unit.len());
        let mut zeros = 0;
        for &b in unit {
            if zeros >= 2 && b == 3 {
                zeros = 0;
                continue;
            }
            zeros = if b == 0 { zeros + 1 } else { 0 };
            data.push(b);
        }
        Reader { data, at: 0 }
    }

    /// The bits read so far.
    pub(crate) fn position(&self) -> usize {
        self.at
    }

    pub(crate) fn flag(&mut self) -> Result<bool, String> {
        let byte = self.data.get(self.at / 8).ok_or(SHORT)?;
        let bit = byte >> (7 - self.at % 8) & 1 == 1;
        self.at += 1;
        Ok(bit)
    }

    /// `n` bits (at most 32) as a number, the first the highest.
    pub(crate) fn bits(&mut self, n: u32) -> Result<u32, String> {
        let mut value = 0u64;
        for _ in 0..n {
            value = value << 1 | u64::from(self.flag()?);
        }
        Ok(value as u32)
    }

    /// An unsigned Exp-Golomb number (`ue(v)`).
    pub(crate) fn ue(&mut self) -> Result<u32, String> {
        let mut zeros = 0;
        while !self.flag()? {
            zeros += 1;
            if zeros > 31 {
                return Err("an H.264 header holds a number too large".into());
            }
        }
        let rest = self.bits(zeros)?;
        Ok(((1u64 << zeros) - 1 + u64::from(rest)) as u32)
    }

    /// A signed Exp-Golomb number (`se(v)`).
    pub(crate) fn se(&mut self) -> Result<i32, String> {
        let k = i64::from(self.ue()?);
        let value = if k % 2 == 1 { (k + 1) / 2 } else { -(k / 2) };
        Ok(value as i32)
    }

    /// Whether data comes before the unit's stop bit (`more_rbsp_data`).
    pub(crate) fn more(&self) -> bool {
        let Some(last) = self.data.iter().rposition(|&b| b != 0) else {
            return false;
        };
        let stop = last * 8 + 7 - self.data[last].trailing_zeros() as usize;
        self.at < stop
    }
}

/// Writes a unit's bits.
#[derive(Default)]
pub(crate) struct Writer {
    bytes: Vec<u8>,
    /// Bits used of the last byte, 0 when it is whole.
    used: u32,
}

impl Writer {
    pub(crate) fn flag(&mut self, on: bool) {
        if self.used == 0 {
            self.bytes.push(0);
        }
        if let Some(last) = self.bytes.last_mut().filter(|_| on) {
            *last |= 0x80 >> self.used;
        }
        self.used = (self.used + 1) % 8;
    }

    /// The low `n` bits of `value`, the highest first.
    pub(crate) fn bits(&mut self, value: u32, n: u32) {
        for k in (0..n).rev() {
            self.flag(value >> k & 1 == 1);
        }
    }

    pub(crate) fn ue(&mut self, value: u32) {
        let v = u64::from(value) + 1;
        let len = 64 - v.leading_zeros();
        self.bits(0, len - 1);
        for k in (0..len).rev() {
            self.flag(v >> k & 1 == 1);
        }
    }

    pub(crate) fn se(&mut self, value: i32) {
        let v = i64::from(value);
        let k = if v > 0 { 2 * v - 1 } else { -2 * v };
        self.ue(k as u32);
    }

    /// Zeros up to a whole byte.
    pub(crate) fn align(&mut self) {
        while self.used != 0 {
            self.flag(false);
        }
    }

    /// The unit with header byte `header`, its stop bit added, after a
    /// 4-byte start code, with emulation prevention.
    pub(crate) fn unit(mut self, header: u8) -> Vec<u8> {
        self.flag(true);
        self.align();
        let mut out = vec![0, 0, 0, 1, header];
        let mut zeros = 0;
        for b in self.bytes {
            if zeros >= 2 && b <= 3 {
                out.push(3);
                zeros = 0;
            }
            zeros = if b == 0 { zeros + 1 } else { 0 };
            out.push(b);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_written_read_back() {
        let mut w = Writer::default();
        let numbers = [0u32, 1, 2, 3, 7, 255, 65_535, 1 << 20];
        for &n in &numbers {
            w.ue(n);
        }
        for s in [0, 1, -1, 2, -2, 100, -100] {
            w.se(s);
        }
        w.bits(0b101, 3);
        let unit = w.unit(0x67);
        assert_eq!(unit[..5], [0, 0, 0, 1, 0x67]);
        let mut r = Reader::new(&unit[4..]);
        assert_eq!(r.bits(8), Ok(0x67));
        for &n in &numbers {
            assert_eq!(r.ue(), Ok(n));
        }
        for s in [0, 1, -1, 2, -2, 100, -100] {
            assert_eq!(r.se(), Ok(s));
        }
        assert_eq!(r.bits(3), Ok(0b101));
        assert!(!r.more());
        assert!(r.flag().is_ok() && r.bits(16).is_err());
    }

    #[test]
    fn exp_golomb_has_the_standards_codes() {
        // 1 is `010`, 2 is `011`, 3 is `00100`: 0100 1100 100 then the
        // stop bit and zeros: 0100 1100 1001 0000.
        let mut w = Writer::default();
        w.ue(1);
        w.ue(2);
        w.ue(3);
        assert_eq!(w.unit(0x68), vec![0, 0, 0, 1, 0x68, 0x4c, 0x90]);
    }

    #[test]
    fn emulation_prevention_goes_in_and_comes_out() {
        let mut w = Writer::default();
        w.bits(0, 16);
        w.bits(1, 8);
        w.bits(0, 16);
        w.bits(2, 8);
        let unit = w.unit(0x06);
        assert_eq!(unit[5..], [0, 0, 3, 1, 0, 0, 3, 2, 0x80]);
        let mut r = Reader::new(&unit[4..]);
        assert_eq!(r.bits(8), Ok(6));
        assert_eq!(r.bits(32), Ok(0x0000_0100));
        assert_eq!(r.bits(16), Ok(2));
        assert_eq!(r.bits(8), Ok(0x80));
    }

    #[test]
    fn more_data_stops_at_the_stop_bit() {
        // A header byte, then 1 (a flag), then the stop bit.
        let mut r = Reader::new(&[0x68, 0b1100_0000]);
        r.bits(8).unwrap();
        assert!(r.more());
        assert_eq!(r.flag(), Ok(true));
        assert!(!r.more());
        assert_eq!(r.position(), 9);
    }
}
