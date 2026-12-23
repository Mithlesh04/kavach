// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Packets in the form spec 14.38 gives them, whichever encoder made
//! them: H.264 units in Annex B with a key packet starting with the
//! parameter sets, and AV1 temporal units without temporal delimiters;
//! and whether bytes handed to a decoder have that form.

/// The units of H.264 bytes in Annex B form, each without its start
/// code; none when there is no start code.
pub(crate) fn units(data: &[u8]) -> Vec<&[u8]> {
    let mut codes = Vec::new();
    let mut i = 0;
    while i + 3 <= data.len() {
        if data[i..i + 3] == [0, 0, 1] {
            codes.push(i);
            i += 3;
        } else {
            i += 1;
        }
    }
    let mut found = Vec::new();
    for (k, &code) in codes.iter().enumerate() {
        let begin = code + 3;
        let mut end = codes.get(k + 1).copied().unwrap_or(data.len());
        // A unit never ends in a zero byte: zeros there begin the next
        // start code.
        while end > begin && data[end - 1] == 0 {
            end -= 1;
        }
        if end > begin {
            found.push(&data[begin..end]);
        }
    }
    found
}

/// An H.264 unit's type: 5 a key picture, 7 and 8 the parameter sets, 9
/// an access unit delimiter.
fn kind(unit: &[u8]) -> u8 {
    unit[0] & 0x1f
}

/// Whether H.264 bytes hold a key picture (an IDR unit).
pub fn h264_key(data: &[u8]) -> bool {
    units(data).iter().any(|u| kind(u) == 5)
}

/// H.264 bytes as a packet: each unit after a 4-byte start code, without
/// access unit delimiters, the parameter sets first; a key packet whose
/// encoder put none in it starts with those of `header`, the stream's.
pub fn h264(data: &[u8], key: bool, header: &[u8]) -> Vec<u8> {
    let found = units(data);
    if found.is_empty() {
        return data.to_vec();
    }
    let sets = |all: &[&[u8]]| -> Vec<Vec<u8>> {
        (all.iter())
            .filter(|u| matches!(kind(u), 7 | 8))
            .map(|u| u.to_vec())
            .collect()
    };
    let mut first = sets(&found);
    if key && first.is_empty() {
        first = sets(&units(header));
    }
    let rest = (found.iter()).filter(|u| !matches!(kind(u), 7..=9));
    let mut out = Vec::with_capacity(data.len() + 64);
    for unit in first.iter().map(Vec::as_slice).chain(rest.copied()) {
        out.extend_from_slice(&[0, 0, 0, 1]);
        out.extend_from_slice(unit);
    }
    out
}

/// Whether bytes handed to a decoder start as an H.264 packet does,
/// with a start code (spec 14.38).
pub fn h264_form(data: &[u8]) -> bool {
    data.starts_with(&[0, 0, 1]) || data.starts_with(&[0, 0, 0, 1])
}

/// Whether bytes handed to a decoder start with an AV1 OBU header whose
/// forbidden bit is clear and whose type isn't a reserved one.
pub fn av1_form(data: &[u8]) -> bool {
    data.first()
        .is_some_and(|h| h & 0x80 == 0 && matches!((h >> 3) & 0x0f, 1..=8 | 15))
}

/// A LEB128 number at the start of `bytes`: its value and its length.
fn leb128(bytes: &[u8]) -> Option<(usize, usize)> {
    let mut value = 0usize;
    for (k, b) in bytes.iter().take(8).enumerate() {
        value |= usize::from(b & 0x7f) << (7 * k);
        if b & 0x80 == 0 {
            return Some((value, k + 1));
        }
    }
    None
}

/// An AV1 temporal unit as MP4 and WebM keep it: its OBUs without
/// temporal delimiters (type 2). An OBU without its size, or cut short,
/// is kept with all after it, as it is.
pub fn av1(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len());
    let mut at = 0;
    while at < data.len() {
        let header = data[at];
        let head = 1 + usize::from(header & 0x04 != 0);
        let sized = header & 0x02 != 0;
        let size = sized
            .then(|| data.get(at + head..).and_then(leb128))
            .flatten();
        let Some((size, len)) = size.filter(|(s, l)| at + head + l + s <= data.len()) else {
            out.extend_from_slice(&data[at..]);
            break;
        };
        let end = at + head + len + size;
        if (header >> 3) & 0x0f != 2 {
            out.extend_from_slice(&data[at..end]);
        }
        at = end;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPS: [u8; 4] = [0x67, 0x42, 0x00, 0x1f];
    const PPS: [u8; 2] = [0x68, 0xce];
    const IDR: [u8; 3] = [0x65, 0x88, 0x84];
    const AUD: [u8; 2] = [0x09, 0xf0];

    /// Units after start codes of 3 or 4 bytes.
    fn annex_b(units: &[&[u8]], long: bool) -> Vec<u8> {
        let code: &[u8] = if long { &[0, 0, 0, 1] } else { &[0, 0, 1] };
        units
            .iter()
            .flat_map(|u| code.iter().chain(u.iter()).copied())
            .collect()
    }

    #[test]
    fn a_key_packet_starts_with_its_parameter_sets() {
        let given = annex_b(&[&AUD, &SPS, &PPS, &IDR], false);
        let want = annex_b(&[&SPS, &PPS, &IDR], true);
        assert_eq!(h264(&given, true, &[]), want);
        assert!(h264_key(&given));
    }

    #[test]
    fn a_key_packet_without_them_gets_the_streams() {
        let header = annex_b(&[&SPS, &PPS], true);
        let given = annex_b(&[&IDR], true);
        assert_eq!(
            h264(&given, true, &header),
            annex_b(&[&SPS, &PPS, &IDR], true)
        );
        // Another packet stays as it is.
        let other = annex_b(&[&[0x41, 0x9a]], true);
        assert_eq!(h264(&other, false, &header), other);
        assert!(!h264_key(&other));
    }

    #[test]
    fn bytes_without_start_codes_stay_as_they_are() {
        assert_eq!(h264(&[1, 2, 3], true, &[]), vec![1, 2, 3]);
        assert_eq!(h264(&[], true, &[]), Vec::<u8>::new());
    }

    #[test]
    fn av1_drops_temporal_delimiters() {
        // A temporal delimiter (type 2, size 0), a sequence header (type
        // 1) of 2 bytes, and a frame (type 6) of 3.
        let given = [0x12, 0x00, 0x0a, 0x02, 0xaa, 0xbb, 0x32, 0x03, 1, 2, 3];
        assert_eq!(av1(&given), given[2..].to_vec());
        // Cut short: kept as it is.
        assert_eq!(av1(&[0x0a, 0x05, 1]), vec![0x0a, 0x05, 1]);
        assert_eq!(leb128(&[0x80, 0x01]), Some((128, 2)));
    }

    #[test]
    fn a_decoder_takes_bytes_of_the_packets_form() {
        assert!(h264_form(&annex_b(&[&IDR], false)));
        assert!(h264_form(&annex_b(&[&IDR], true)));
        assert!(!h264_form(&[0x65, 0x88]));
        assert!(!h264_form(&[]));
        assert!(av1_form(&[0x0a, 0x02, 0xaa, 0xbb]));
        assert!(av1_form(&[0x32, 0x00]));
        // The forbidden bit, a reserved type (0), and nothing.
        assert!(!av1_form(&[0x8a]));
        assert!(!av1_form(&[0x02]));
        assert!(!av1_form(&[]));
    }
}
