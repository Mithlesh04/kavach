// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A QUIC listener (spec 14.10, decision 0022): one UDP socket whose
//! endpoint takes clients' connections, proving the server's identity
//! with its certificate (TLS 1.3). `accept` gives each connection whose
//! handshake has finished; they share the listener's socket, so a try on
//! any of them pumps it for all, the listener's `accept` too.

use super::{Conn, Place, lock};
use crate::net::{NetFail, Try, fail_of, listen::address_of, tls};
use bytes::Bytes;
use quinn_proto::crypto::rustls::QuicServerConfig;
use quinn_proto::{Endpoint, EndpointConfig, ServerConfig, VarInt};
use std::net::UdpSocket;
use std::sync::{Arc, Mutex};
use std::time::Instant;

pub(crate) struct Listener {
    place: Arc<Mutex<Place>>,
}

/// `net.listen_quic(address, cert, key, protocols, clients)`: the
/// listener, and the address it got. With `clients`, every client must
/// show a certificate signed by one of them (mutual TLS).
pub(in crate::net) fn listen(
    address: &str,
    cert: &str,
    key: &str,
    protocols: &[String],
    clients: &str,
) -> Result<(Listener, String), NetFail> {
    let tls = tls::server_config(cert, key, protocols, clients)?;
    let crypto = QuicServerConfig::try_from(tls).map_err(|e| NetFail::Failed(e.to_string()))?;
    let config = ServerConfig::with_crypto(Arc::new(crypto));
    let socket = UdpSocket::bind(address_of(address).map_err(fail_of)?).map_err(fail_of)?;
    socket.set_nonblocking(true).map_err(fail_of)?;
    let address = socket
        .local_addr()
        .map_or(address.to_string(), |a| a.to_string());
    let endpoint = Endpoint::new(
        Arc::new(EndpointConfig::default()),
        Some(Arc::new(config)),
        true,
        None,
    );
    let place = Arc::new(Mutex::new(Place::new(socket, endpoint, true)));
    Ok((Listener { place }, address))
}

impl Listener {
    /// One try at `accept`: the next connection whose handshake finished,
    /// and the client's address.
    pub(in crate::net) fn accept(&self) -> Try<(Conn, String)> {
        let mut p = lock(&self.place);
        p.pump();
        while let Some(h) = p.arrived.pop_front() {
            let Some(l) = p.links.get_mut(&h) else {
                continue;
            };
            if l.lost.is_some() {
                l.let_go = true;
                continue;
            }
            l.accepted = true;
            let peer = l.conn.remote_address().to_string();
            let place = Arc::clone(&self.place);
            return Try::Done((Conn { place, handle: h }, peer));
        }
        Try::Wait
    }
}

impl Drop for Listener {
    /// New clients are refused from now on, and connections not accepted
    /// yet are closed; accepted ones go on.
    fn drop(&mut self) {
        let mut p = lock(&self.place);
        p.listening = false;
        p.arrived.clear();
        let now = Instant::now();
        for l in p.links.values_mut().filter(|l| !l.accepted) {
            l.conn.close(now, VarInt::from_u32(0), Bytes::new());
            l.let_go = true;
        }
        p.pump();
    }
}
