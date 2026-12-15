// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A small HTTP/1.1 client for the model call: one POST (or a GET or PUT,
//! for a Google token) on a connection that closes after it. It runs on the call's helper thread, so it may
//! block; `wait` tries the non-blocking network steps until a deadline,
//! waiting on the socket's queue between tries.

use crate::net::poller::{self, Ready, Waits, Want};
use crate::net::{self, NetFail, Try};
use std::time::Instant;

/// Why no reply came.
pub(crate) enum Trouble {
    /// The `timeout` passed.
    TimedOut(String),
    /// No connection, or it dropped.
    Network(String),
    /// The reply passed `MOST` bytes: `Failed(status: 0, …)`, not sent
    /// again (spec 8.4).
    TooLarge(String),
}

/// The most bytes a reply is read to (spec 8.4), so a hostile endpoint
/// can't fill the memory.
pub(crate) const MOST: usize = 32_000_000;

/// A reply: its status, headers (names in lowercase) and body.
pub(crate) type Whole = (i64, Vec<(String, String)>, Vec<u8>);

/// Where a request to a URL goes: whether over TLS, the address to
/// connect to, the `host` header, and the path with its query.
pub(crate) struct Target<'u> {
    pub secure: bool,
    pub address: String,
    pub host: &'u str,
    pub path: &'u str,
}

impl Target<'_> {
    /// `url` (`http://` or `https://`) taken apart.
    pub(crate) fn of(url: &str) -> Result<Target<'_>, Trouble> {
        let (secure, rest) = if let Some(r) = url.strip_prefix("https://") {
            (true, r)
        } else if let Some(r) = url.strip_prefix("http://") {
            (false, r)
        } else {
            return Err(Trouble::Network(format!(
                "`{url}` is not an http:// or https:// address"
            )));
        };
        let slash = rest.find('/').unwrap_or(rest.len());
        let authority = &rest[..slash];
        let path = if slash < rest.len() {
            &rest[slash..]
        } else {
            "/"
        };
        let port: u16 = if secure { 443 } else { 80 };
        let name = authority.split(':').next().unwrap_or(authority);
        // The `host` header has the port only when it isn't the scheme's
        // own, as HTTP/1.1 says: a signature (spec 8.4) covers it.
        let host = match authority
            .strip_prefix(name)
            .and_then(|p| p.strip_prefix(':'))
        {
            Some(p) if p.parse::<u16>().ok() == Some(port) => name,
            _ => authority,
        };
        let address = match authority.contains(':') {
            true => authority.to_string(),
            false => format!("{authority}:{port}"),
        };
        Ok(Target {
            secure,
            address,
            host,
            path,
        })
    }
}

/// Sends `body` to `url` (`http://` or `https://`) and gives the status,
/// headers and body of the response.
pub(crate) fn post(
    url: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    timeout: std::time::Duration,
) -> Result<Whole, Trouble> {
    send("POST", url, headers, body, timeout)
}

/// Asks `url` with `GET`, as `post` sends.
pub(crate) fn get(
    url: &str,
    headers: &[(&str, &str)],
    timeout: std::time::Duration,
) -> Result<Whole, Trouble> {
    send("GET", url, headers, &[], timeout)
}

/// Sends `PUT` with no body to `url`, as `post` sends.
pub(crate) fn put(
    url: &str,
    headers: &[(&str, &str)],
    timeout: std::time::Duration,
) -> Result<Whole, Trouble> {
    send("PUT", url, headers, &[], timeout)
}

fn send(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: &[u8],
    timeout: std::time::Duration,
) -> Result<Whole, Trouble> {
    let Target {
        secure,
        address,
        host,
        path,
    } = Target::of(url)?;
    let deadline = Instant::now() + timeout;
    let connecting = if secure {
        net::connect_tls(
            &address,
            &["http/1.1".to_string()],
            &net::ClientTls::default(),
        )
    } else {
        net::connect(&address)
    };
    let conn = wait(deadline, (&connecting, Want::Any), || connecting.poll())?;
    let mut head = format!(
        "{method} {path} HTTP/1.1\r\nhost: {host}\r\ncontent-length: {}\r\nconnection: close\r\n",
        body.len()
    );
    for (k, v) in headers {
        head.push_str(&format!("{k}: {v}\r\n"));
    }
    head.push_str("\r\n");
    let mut data = head.into_bytes();
    data.extend_from_slice(body);
    let mut writing = conn.writing();
    wait(deadline, (&conn, conn.wants_write()), || {
        writing.go_on(&data)
    })?;
    let mut reply = Vec::new();
    while let Some(piece) = wait(deadline, (&conn, conn.wants_read()), || conn.read())? {
        reply.extend(piece);
        if reply.len() > MOST {
            conn.close();
            return Err(Trouble::TooLarge(format!(
                "the reply is larger than {} MB, the most a reply may be (spec 8.4)",
                MOST / 1_000_000
            )));
        }
    }
    conn.close();
    parse(&reply).map_err(|m| Trouble::Network(m.to_string()))
}

/// Tries `once` until it is done or fails, or `deadline` passes. Between
/// tries it waits for `ready`'s next event of the kind `want` cares
/// about: on Windows only a wait on the queue finishes a read or write
/// in flight (decision 0159).
fn wait<T>(
    deadline: Instant,
    (ready, want): (&dyn Ready, Want),
    mut once: impl FnMut() -> Try<T>,
) -> Result<T, Trouble> {
    let mut n = 0;
    loop {
        let seen = ready.events_for(want);
        match once() {
            Try::Done(v) => return Ok(v),
            Try::Fail(NetFail::Refused) => {
                return Err(Trouble::Network("the connection was refused".into()));
            }
            Try::Fail(NetFail::TimedOut) => {
                return Err(Trouble::TimedOut("the network timed out".into()));
            }
            Try::Fail(NetFail::Failed(why)) => return Err(Trouble::Network(why)),
            Try::Fail(NetFail::Denied) => return Err(Trouble::Network("denied".into())),
            Try::Wait => {
                if Instant::now() >= deadline {
                    return Err(Trouble::TimedOut("the call took too long".into()));
                }
                match ready.waits() {
                    Waits::No => std::thread::sleep(net::backoff(n)),
                    _ => poller::wait_alone(ready, want, seen, Some(deadline)),
                }
                n += 1;
            }
        }
    }
}

/// The status, headers and body of a whole response.
pub(super) fn parse(reply: &[u8]) -> Result<Whole, &'static str> {
    let end = reply
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or("the reply is not HTTP")?;
    let head = String::from_utf8_lossy(&reply[..end]);
    let mut lines = head.split("\r\n");
    let status = lines
        .next()
        .and_then(|l| l.split(' ').nth(1))
        .and_then(|s| s.parse().ok())
        .ok_or("the reply has no status")?;
    let headers: Vec<(String, String)> = lines
        .filter_map(|l| l.split_once(':'))
        .map(|(k, v)| (k.trim().to_ascii_lowercase(), v.trim().to_string()))
        .collect();
    let chunked = (headers.iter())
        .any(|(k, v)| k == "transfer-encoding" && v.to_ascii_lowercase().contains("chunked"));
    let body = &reply[end + 4..];
    Ok((
        status,
        headers,
        if chunked {
            dechunk(body)?
        } else {
            body.to_vec()
        },
    ))
}

/// A body sent in chunks: each a length in hex, a line end, that many
/// bytes and a line end; a length of 0 ends it.
pub(super) fn dechunk(mut data: &[u8]) -> Result<Vec<u8>, &'static str> {
    let mut out = Vec::new();
    loop {
        let line = data
            .windows(2)
            .position(|w| w == b"\r\n")
            .ok_or("a chunk is cut off")?;
        let size_text = String::from_utf8_lossy(&data[..line]);
        let size_text = size_text.split(';').next().unwrap_or("").trim();
        let size = usize::from_str_radix(size_text, 16).map_err(|_| "a chunk has a bad size")?;
        data = &data[line + 2..];
        if size == 0 {
            return Ok(out);
        }
        // A hostile size is near `usize::MAX`: adding the line end must
        // not overflow.
        if size.checked_add(2).is_none_or(|n| data.len() < n) {
            return Err("a chunk is cut off");
        }
        out.extend_from_slice(&data[..size]);
        data = &data[size + 2..];
    }
}
