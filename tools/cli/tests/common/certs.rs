// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Certificates made for a test with `openssl` (a certificate authority,
//! and a server and a client certificate it signed), and runs of a
//! program with them, for the TLS and HTTP tests (`tls.rs`,
//! `http_client.rs`, `http3_limits.rs`). No private key is kept in the
//! repository.

#![allow(dead_code)]

use std::path::Path;
use std::process::Command;

/// The test's own `openssl` settings, so any `openssl` on the PATH works,
/// even one whose own settings file isn't where it looks (Anaconda's).
const OPENSSL_CONF: &str = "[req]
distinguished_name = dn
x509_extensions = ca
[dn]
[ca]
subjectKeyIdentifier = hash
authorityKeyIdentifier = keyid:always,issuer
basicConstraints = critical,CA:true
";

pub fn openssl(dir: &Path, args: &[&str]) {
    let conf = dir.join("openssl.cnf");
    std::fs::write(&conf, OPENSSL_CONF).unwrap();
    let out = Command::new("openssl")
        .args(args)
        .env("OPENSSL_CONF", &conf)
        .current_dir(dir)
        .output()
        .expect("openssl, to make the test's certificates");
    assert!(
        out.status.success(),
        "openssl {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
}

/// A certificate authority, and a server and a client certificate it
/// signed.
pub fn certificates(dir: &Path) {
    let ec = [
        "-newkey",
        "ec",
        "-pkeyopt",
        "ec_paramgen_curve:P-256",
        "-nodes",
    ];
    let mut ca = vec!["req", "-x509", "-days", "1", "-subj", "/CN=Kavach Test CA"];
    ca.extend(ec);
    ca.extend(["-keyout", "ca.key", "-out", "ca.pem"]);
    openssl(dir, &ca);
    for (name, usage, alt) in [
        ("server", "serverAuth", "subjectAltName=IP:127.0.0.1\n"),
        (
            "client",
            "clientAuth",
            "subjectAltName=DNS:orders.shop,URI:spiffe://shop/orders
",
        ),
    ] {
        let ext = format!("basicConstraints=CA:FALSE\nextendedKeyUsage={usage}\n{alt}");
        std::fs::write(dir.join(format!("{name}.ext")), ext).unwrap();
        let (key, csr) = (format!("{name}.key"), format!("{name}.csr"));
        let subject = format!("/CN=kavach-{name}");
        let mut req = vec!["req", "-subj", subject.as_str()];
        req.extend(ec);
        req.extend(["-keyout", key.as_str(), "-out", csr.as_str()]);
        openssl(dir, &req);
        let (pem, ext) = (format!("{name}.pem"), format!("{name}.ext"));
        openssl(
            dir,
            &[
                "x509",
                "-req",
                "-in",
                &csr,
                "-CA",
                "ca.pem",
                "-CAkey",
                "ca.key",
                "-CAcreateserial",
                "-days",
                "1",
                "-out",
                &pem,
                "-extfile",
                &ext,
            ],
        );
    }
}

/// What a program that serves HTTP/3 gets, when it calls `listen_both()`:
/// HTTP/3 serves on UDP at the TCP listener's port number, and Windows
/// keeps some UDP port ranges for itself (`netsh int ipv4 show
/// excludedportrange protocol=udp`). There `http.serve` fails at once
/// with Denied, unseen in its task, and the client waits 30 s.
const LISTEN_BOTH: &str = r#"
/// A TCP listener whose port number is free for UDP too. Ports come in
/// order, and Windows may keep 600 in a row.
fn listen_both() -> Listener ! NetError uses Net {
    for _ in 0..2_000 {
        const listener = try net.listen("127.0.0.1:0")
        const probe = net.bind(listener.address()) catch _ => {
            listener.close()
            continue
        }
        probe.close()
        return listener
    }
    try net.listen("127.0.0.1:0")
}
"#;

/// Runs `program` with the test's certificates, in the interpreter and
/// natively, and checks what it prints.
pub fn run_with_certificates(name: &str, program: &str, expected: &str) {
    let dir = std::path::Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("kavach-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    certificates(&dir);
    let file = dir.join(format!("{name}.kav"));
    let program = if program.contains("listen_both()") {
        format!("{program}{LISTEN_BOTH}")
    } else {
        program.to_string()
    };
    std::fs::write(&file, program).unwrap();
    // The native program is built first, so the time below is only the
    // run's: compiling takes 20 seconds or more on a busy machine.
    let exe = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
    let built = Command::new(env!("CARGO_BIN_EXE_kavach"))
        .arg("build")
        .arg(&file)
        .arg("-o")
        .arg(&exe)
        .output()
        .unwrap();
    assert!(
        built.status.success(),
        "{}",
        String::from_utf8_lossy(&built.stderr)
    );
    for native in [false, true] {
        let mut cmd = if native {
            Command::new(&exe)
        } else {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_kavach"));
            // Given to every program, also one that doesn't read it.
            cmd.arg("run").arg(&file).arg("--");
            cmd
        };
        let started = std::time::Instant::now();
        let out = cmd.arg(&dir).output().unwrap();
        // A handshake that blocked would wait for a 30-second deadline.
        let took = started.elapsed();
        assert!(took.as_secs() < 20, "native: {native}: {took:?}");
        let said = String::from_utf8_lossy(&out.stderr);
        assert_eq!(
            String::from_utf8_lossy(&out.stdout),
            expected,
            "native: {native}
{said}"
        );
    }
    std::fs::remove_dir_all(&dir).unwrap();
}
