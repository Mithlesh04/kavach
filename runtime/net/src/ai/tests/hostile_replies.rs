// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A hostile model endpoint never crashes the reply reader (to-do item
//! 11): junk and damaged HTTP replies are read or refused, never a
//! panic. Deterministic xorshift, so a failure reproduces;
//! `KAVACH_FUZZ_CASES` raises the count for a long run.

use super::*;

/// A chunk size past what memory can hold: adding its line end
/// overflowed, or sliced past the reply's end.
#[test]
fn a_chunk_size_past_memory_is_refused() {
    assert!(http::dechunk(b"ffffffffffffffff\r\nhi\r\n0\r\n\r\n").is_err());
    assert!(http::dechunk(b"fffffffffffffffe\r\nhi\r\n0\r\n\r\n").is_err());
}

#[test]
fn hostile_replies_never_panic() {
    let cases = std::env::var("KAVACH_FUZZ_CASES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(400usize);
    let mut seed = 0x00A1_4E91_u64;
    let mut next = move || {
        seed ^= seed >> 12;
        seed ^= seed << 25;
        seed ^= seed >> 27;
        seed.wrapping_mul(0x2545_F491_4F6C_DD1D)
    };
    const PIECES: &[&str] = &[
        "HTTP/1.1 ",
        "200",
        " OK",
        "\r\n",
        "\r\n\r\n",
        "transfer-encoding: chunked",
        ":",
        "0",
        "5",
        "f",
        "ffffffffffffffff",
        ";x",
        "hello",
        "content-length: 9",
        " ",
        "\u{0}",
        "é",
    ];
    let good = b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n5\r\nhello\r\n0\r\n\r\n";
    for case in 0..cases {
        let mut reply: Vec<u8> = match case % 2 {
            0 => {
                let mut text = String::new();
                for _ in 0..next() % 30 {
                    text.push_str(PIECES[(next() % PIECES.len() as u64) as usize]);
                }
                text.into_bytes()
            }
            _ => good.to_vec(),
        };
        if case % 2 == 1 {
            for _ in 0..1 + next() % 4 {
                let at = (next() % reply.len() as u64) as usize;
                reply[at] = next() as u8;
            }
        }
        let _ = http::parse(&reply);
    }
}

/// An endpoint sending more than `MOST` bytes: the reply is read to the
/// limit, then refused with a message that names it (spec 8.4).
#[test]
fn a_reply_past_the_limit_is_refused() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let server = std::thread::spawn(move || {
        let (mut s, _) = listener.accept().unwrap();
        let mut buf = [0u8; 4096];
        let _ = s.read(&mut buf);
        let _ = s.write_all(b"HTTP/1.1 200 OK\r\ncontent-type: text/plain\r\n\r\n");
        let piece = vec![b'x'; 1 << 20];
        // More than the limit, unless the client stops reading first.
        for _ in 0..http::MOST / piece.len() + 8 {
            if s.write_all(&piece).is_err() {
                break;
            }
        }
    });
    let url = format!("http://{address}/v1/messages");
    let got = http::post(&url, &[], b"{}", Duration::from_secs(60));
    match got {
        Err(http::Trouble::TooLarge(m)) => assert!(m.contains("32 MB"), "{m}"),
        Err(_) => panic!("another trouble"),
        Ok((_, _, body)) => panic!("read {} bytes", body.len()),
    }
    server.join().unwrap();
}
