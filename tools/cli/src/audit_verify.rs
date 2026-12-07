// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `kavach audit verify <log> [--key <public key>]` (spec 8.6, 10.5,
//! decision 0186): checks that each record of an agent's audit log
//! carries the hash of the one before, and with a key, that each is
//! signed by it.

use kavach_runtime_core::agents::{CheckSignature, verify_chain};
use kavach_runtime_net::audit_seal::audit_check;
use kavach_runtime_net::crypto::sha256;
use std::process::ExitCode;

const USAGE: &str = "error: usage: kavach audit verify <log> [--key <public key, base64>]";

pub(crate) fn verify(args: &[&str]) -> ExitCode {
    let (path, key) = match args {
        [path] if !path.starts_with('-') => (*path, None),
        [path, "--key", key] | ["--key", key, path] if !path.starts_with('-') => {
            (*path, Some(*key))
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    let public = match key.map(|k| kavach_runtime_core::base64::decode(k.trim(), false)) {
        None => None,
        Some(Ok(bytes)) => Some(bytes),
        Some(Err(_)) => {
            eprintln!(
                "error: the key is not base64: give the public key `crypto.ed25519_public` gives, as base64"
            );
            return ExitCode::from(2);
        }
    };
    let log = match std::fs::read(path) {
        Ok(log) => log,
        Err(e) => {
            eprintln!("error: can't read {path}: {e}");
            return ExitCode::from(2);
        }
    };
    let check = public
        .as_deref()
        .map(|p| (p, audit_check as CheckSignature));
    match verify_chain(&log, sha256, check) {
        Ok(n) => {
            let records = if n == 1 { "record" } else { "records" };
            let signed = if public.is_some() {
                "each signed by the key"
            } else {
                "signatures not checked (give --key)"
            };
            println!("ok: {n} {records}, each following the one before, {signed}");
            ExitCode::SUCCESS
        }
        Err(why) => {
            println!("{why}");
            ExitCode::from(1)
        }
    }
}
