// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The secret store on Windows (spec 14.30, decision 0202): Credential
//! Manager's generic credentials, named `service/name`, kept for this
//! user on this machine. The calls are in `unsafe`, each with its
//! `SAFETY:` comment. Never called by a test: it would read or change
//! the machine's real store. Their arguments are built and tested in
//! `keychain.rs`.
#![allow(unsafe_code)]

use super::{Entry, entry, value_of};
use windows_sys::Win32::Foundation::{ERROR_NO_SUCH_LOGON_SESSION, ERROR_NOT_FOUND, GetLastError};
use windows_sys::Win32::Security::Credentials::{
    CRED_PERSIST_LOCAL_MACHINE, CRED_TYPE_GENERIC, CREDENTIALW, CredDeleteW, CredFree, CredReadW,
    CredWriteW,
};

/// Why a call failed, from the thread's last error; `None` for no such
/// credential.
fn last_error(doing: &str) -> Option<String> {
    // SAFETY: it only reads this thread's last error, set by the call
    // just made.
    match unsafe { GetLastError() } {
        ERROR_NOT_FOUND => None,
        ERROR_NO_SUCH_LOGON_SESSION => {
            Some("Windows keeps no secrets for this session: no one is logged in".to_string())
        }
        code => Some(format!(
            "Windows couldn't {doing} the secret (error {code})"
        )),
    }
}

pub(super) fn get(service: &str, name: &str) -> Result<Option<String>, String> {
    let Entry { target, .. } = entry(service, name, "");
    let mut found: *mut CREDENTIALW = std::ptr::null_mut();
    // SAFETY: `target` is UTF-16 ended by a 0 and lives across the call,
    // which only reads it; `found` is a place for the one pointer the
    // call writes.
    let ok = unsafe { CredReadW(target.as_ptr(), CRED_TYPE_GENERIC, 0, &mut found) };
    if ok == 0 {
        return last_error("read").map_or(Ok(None), Err);
    }
    // SAFETY: the call succeeded, so `found` points to a credential the
    // system made, whose blob holds `CredentialBlobSize` bytes (and may be
    // null when that is 0). The bytes are copied out before `CredFree`
    // lets the credential go, and nothing reads it after.
    let blob = unsafe {
        let credential = &*found;
        let size = credential.CredentialBlobSize as usize;
        let bytes = match credential.CredentialBlob.is_null() || size == 0 {
            true => Vec::new(),
            false => std::slice::from_raw_parts(credential.CredentialBlob, size).to_vec(),
        };
        CredFree(found.cast());
        bytes
    };
    value_of(blob).map(Some)
}

pub(super) fn set(service: &str, name: &str, value: &str) -> Result<(), String> {
    let Entry {
        mut target,
        mut user,
        mut blob,
    } = entry(service, name, value);
    // `refused` kept the value within 2,560 bytes.
    let size = u32::try_from(blob.len()).map_err(|_| "the secret is too long".to_string())?;
    let credential = CREDENTIALW {
        Type: CRED_TYPE_GENERIC,
        TargetName: target.as_mut_ptr(),
        UserName: user.as_mut_ptr(),
        CredentialBlobSize: size,
        CredentialBlob: match size {
            0 => std::ptr::null_mut(),
            _ => blob.as_mut_ptr(),
        },
        Persist: CRED_PERSIST_LOCAL_MACHINE,
        ..Default::default()
    };
    // SAFETY: the pointers in `credential` point into `target` and `user`
    // (UTF-16 ended by a 0) and `blob` (`size` bytes), which all live
    // across the call; the call only reads them. The other fields are
    // zeros and nulls, which it takes as none.
    let ok = unsafe { CredWriteW(&credential, 0) };
    match ok {
        0 => Err(last_error("keep").unwrap_or_else(|| "Windows couldn't keep the secret".into())),
        _ => Ok(()),
    }
}

pub(super) fn remove(service: &str, name: &str) -> Result<(), String> {
    let Entry { target, .. } = entry(service, name, "");
    // SAFETY: `target` is UTF-16 ended by a 0 and lives across the call,
    // which only reads it.
    let ok = unsafe { CredDeleteW(target.as_ptr(), CRED_TYPE_GENERIC, 0) };
    match ok {
        0 => last_error("remove").map_or(Ok(()), Err),
        _ => Ok(()),
    }
}
