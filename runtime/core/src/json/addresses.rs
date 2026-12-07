// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `std.net`'s `IpAddress` and `Cidr` as text (spec 14.10), the one
//! place they are read and written: JSON holds them as text, and
//! `net.parse_ip`, `net.parse_cidr` and `display` in `std/net.kav` go
//! through JSON. An address's numbers are its version (4 or 6), then its
//! 128 bits, 32 at a time, the first first; IPv4 is in the last. A
//! network's are its address's, then its prefix's length.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

/// The numbers of `ip`.
fn numbers(ip: IpAddr) -> Vec<i64> {
    let (version, bits) = match ip {
        IpAddr::V4(a) => (4, u128::from(u32::from(a))),
        IpAddr::V6(a) => (6, u128::from(a)),
    };
    let word = |shift: u32| i64::from((bits >> shift) as u32);
    vec![version, word(96), word(64), word(32), word(0)]
}

/// The address numbers `n` hold: IPv4 for version 4, IPv6 for any other.
fn address(n: &[i64]) -> IpAddr {
    let word = |i: usize| u128::from(n.get(i).copied().unwrap_or(0) as u32);
    let bits = (word(1) << 96) | (word(2) << 64) | (word(3) << 32) | word(4);
    match n.first() {
        Some(4) => IpAddr::V4(Ipv4Addr::from(bits as u32)),
        _ => IpAddr::V6(Ipv6Addr::from(bits)),
    }
}

/// An address's numbers from its text: IPv4 as four numbers without
/// leading zeros, IPv6 as RFC 4291 writes it, without a zone.
pub fn read_ip(text: &str) -> Option<Vec<i64>> {
    text.parse::<IpAddr>().ok().map(numbers)
}

/// A network's numbers from its text: an address, then `/` and the
/// prefix's length in bits, at most the address's; an address alone is
/// a network of that one address.
pub fn read_cidr(text: &str) -> Option<Vec<i64>> {
    let (at, prefix) = match text.split_once('/') {
        Some((at, p)) => (at, Some(p)),
        None => (text, None),
    };
    let ip = at.parse::<IpAddr>().ok()?;
    let most = if ip.is_ipv4() { 32 } else { 128 };
    let prefix = match prefix {
        None => most,
        Some(p) if (1..=3).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_digit()) => {
            p.parse::<i64>().ok().filter(|n| *n <= most)?
        }
        Some(_) => return None,
    };
    let mut n = numbers(ip);
    n.push(prefix);
    Some(n)
}

/// An address's text: IPv4 as four numbers, IPv6 in RFC 5952's short
/// form.
pub fn write_ip(n: &[i64]) -> String {
    address(n).to_string()
}

/// A network's text: its address, `/`, its prefix.
pub fn write_cidr(n: &[i64]) -> String {
    format!("{}/{}", address(n), n.get(5).copied().unwrap_or(0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_read_and_write() {
        let cases: &[(&str, Option<&[i64]>, &str)] = &[
            ("192.0.2.7", Some(&[4, 0, 0, 0, 0xC000_0207]), "192.0.2.7"),
            (
                "255.255.255.255",
                Some(&[4, 0, 0, 0, 0xFFFF_FFFF]),
                "255.255.255.255",
            ),
            (
                "2001:0DB8:0000::0001",
                Some(&[6, 0x2001_0DB8, 0, 0, 1]),
                "2001:db8::1",
            ),
            (
                "::ffff:192.0.2.7",
                Some(&[6, 0, 0, 0xFFFF, 0xC000_0207]),
                "::ffff:192.0.2.7",
            ),
            ("::", Some(&[6, 0, 0, 0, 0]), "::"),
            ("010.0.0.1", None, ""),
            ("1.2.3", None, ""),
            ("256.0.0.1", None, ""),
            ("fe80::1%eth0", None, ""),
            ("2001:db8::1::2", None, ""),
            (" 1.2.3.4", None, ""),
        ];
        for (text, want, back) in cases {
            let got = read_ip(text);
            assert_eq!(got.as_deref(), *want, "{text}");
            if let Some(n) = got {
                assert_eq!(write_ip(&n), *back, "{text}");
            }
        }
    }

    #[test]
    fn networks_read_and_write() {
        let cases: &[(&str, Option<&str>)] = &[
            ("10.0.0.0/8", Some("10.0.0.0/8")),
            ("192.0.2.7/24", Some("192.0.2.7/24")),
            ("10.1.2.3", Some("10.1.2.3/32")),
            ("2001:DB8::/32", Some("2001:db8::/32")),
            ("::1", Some("::1/128")),
            ("0.0.0.0/0", Some("0.0.0.0/0")),
            ("10.0.0.0/33", None),
            ("::/129", None),
            ("10.0.0.0/", None),
            ("10.0.0.0/+8", None),
            ("10.0.0.0/8/8", None),
            ("10.0.0.0/0008", None),
        ];
        for (text, back) in cases {
            let got = read_cidr(text).map(|n| write_cidr(&n));
            assert_eq!(got.as_deref(), *back, "{text}");
        }
    }
}
