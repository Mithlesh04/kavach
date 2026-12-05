// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A round trip between a Kavach QUIC server and client needs a
//! certificate the client trusts: `tools/cli/tests/tls.rs` makes one
//! with `openssl`.

use crate::net::{ClientTls, NetFail, Try};

/// Needs the internet: `cargo test -p kavach-runtime-net -- --ignored`.
#[test]
#[ignore]
fn a_quic_handshake_agrees_on_http3() {
    let c = super::connect(
        "cloudflare-quic.com:443",
        &["h3".to_string()],
        &ClientTls::default(),
    )
    .unwrap_or_else(|_| panic!("no QUIC connection"));
    assert_eq!(c.protocol().as_deref(), Some("h3"));
}

#[test]
fn a_listener_without_a_certificate_fails() {
    let failed = |cert: &str, key: &str, clients: &str| match super::listen(
        "127.0.0.1:0",
        cert,
        key,
        &[],
        clients,
    ) {
        Err(NetFail::Failed(why)) => why,
        _ => panic!("listened without a certificate"),
    };
    assert!(
        failed("", "", "").starts_with("key"),
        "{}",
        failed("", "", "")
    );
    assert!(failed("not a certificate", "not a key", "").starts_with("key"));
    // Clients' roots that aren't certificates (mutual TLS).
    let why = failed("not a certificate", "not a key", "not a certificate");
    assert!(why.starts_with("clients"), "{why}");
}

#[test]
fn a_client_with_bad_settings_fails_before_sending() {
    let failed = |extra: ClientTls| match super::connect("127.0.0.1:9", &[], &extra) {
        Err(NetFail::Failed(why)) => why,
        _ => panic!("connected with bad settings"),
    };
    let roots = "not a certificate".to_string();
    let why = failed(ClientTls {
        roots,
        ..ClientTls::default()
    });
    assert!(why.starts_with("roots"), "{why}");
    // Its own certificate and key, for mutual TLS.
    let (cert, key) = ("not a certificate".to_string(), "not a key".to_string());
    let why = failed(ClientTls {
        cert,
        key,
        ..ClientTls::default()
    });
    assert!(why.starts_with("key"), "{why}");
}

#[test]
fn a_connection_closed_by_the_program_is_gone() {
    // A client to a port nothing answers on: the handshake never ends,
    // so the connection is made by hand, as `connect` makes it.
    let socket = std::net::UdpSocket::bind("127.0.0.1:0").expect("binds");
    socket.set_nonblocking(true).expect("doesn't block");
    let Ok(config) = crate::net::tls::quic_config(&[], &ClientTls::default()) else {
        panic!("no TLS settings");
    };
    let crypto = quinn_proto::crypto::rustls::QuicClientConfig::try_from(config).expect("TLS 1.3");
    let config = quinn_proto::ClientConfig::new(std::sync::Arc::new(crypto));
    let ep = std::sync::Arc::new(quinn_proto::EndpointConfig::default());
    let mut endpoint = quinn_proto::Endpoint::new(ep, None, true, None);
    let to = "127.0.0.1:9".parse().expect("an address");
    let now = std::time::Instant::now();
    let started = endpoint.connect(now, config, to, "localhost");
    let (handle, conn) = started.expect("starts");
    let mut place = super::Place::new(socket, endpoint, false);
    place.links.insert(handle, super::Link::new(conn, true));
    let place = std::sync::Arc::new(std::sync::Mutex::new(place));
    let mut c = super::Conn { place, handle };
    // Nothing is open yet: there is no stream to read.
    assert!(matches!(c.read(4), Try::Fail(_)));
    assert!(matches!(c.accept_stream(), Try::Wait));
    c.close();
    assert!(matches!(c.accept_stream(), Try::Done(None)));
}
