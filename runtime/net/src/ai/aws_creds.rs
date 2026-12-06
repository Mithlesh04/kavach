// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Finding AWS credentials for `Auth.AwsSignature` (spec 8.4, *Signing
//! AWS requests*), as AWS's own libraries find them: the standard
//! variables, then a profile in AWS's shared files. Nothing here prints
//! or keeps in an error a key, a secret or a file's path.

use super::sigv4::{KEY_ID, Keys};
use super::wire::Failure;
use std::path::PathBuf;

/// The credentials for a call, read with `get` as a key is, and what the
/// call's gate is named by: `AWS_ACCESS_KEY_ID`, or the profile.
pub(crate) fn find(get: impl Fn(&str) -> Option<String>) -> Result<(Keys, String), Failure> {
    let read = |name: &str| {
        get(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    if read(KEY_ID).is_some() {
        let keys = Keys::read(&get).map_err(|v| Failure::NoKey(v.into()))?;
        return Ok((keys, KEY_ID.to_string()));
    }
    let named = read("AWS_PROFILE");
    let name = named.clone().unwrap_or_else(|| "default".into());
    let home = read("HOME").or_else(|| read("USERPROFILE"));
    let path = |variable: &str, file: &str| {
        (read(variable).map(PathBuf::from)).or_else(|| {
            home.as_ref()
                .map(|h| PathBuf::from(h).join(".aws").join(file))
        })
    };
    let credentials = load(
        path("AWS_SHARED_CREDENTIALS_FILE", "credentials"),
        "credentials",
    )?;
    let config = load(path("AWS_CONFIG_FILE", "config"), "config")?;
    let in_config = match name.as_str() {
        "default" => "default".to_string(),
        n => format!("profile {n}"),
    };
    let first = section(&credentials, &name);
    let second = section(&config, &in_config).or_else(|| {
        (name == "default")
            .then(|| section(&config, "profile default"))
            .flatten()
    });
    if first.is_none() && second.is_none() {
        return Err(match named {
            Some(n) => bad(&format!(
                "the AWS profile \"{n}\" that AWS_PROFILE names is in neither AWS file"
            )),
            None => Failure::NoKey(KEY_ID.into()),
        });
    }
    // A setting in both files is the credentials file's.
    let setting = |key: &str| {
        let pick = |s: &Option<Vec<(String, String)>>| {
            s.as_ref()?
                .iter()
                .find(|(k, _)| k == key)
                .map(|(_, v)| v.clone())
        };
        pick(&first)
            .or_else(|| pick(&second))
            .filter(|v| !v.is_empty())
    };
    let profile = format!("the AWS profile \"{name}\"");
    let Some(id) = setting("aws_access_key_id") else {
        let other = [
            "role_arn",
            "credential_process",
            "sso_session",
            "sso_start_url",
            "web_identity_token_file",
        ];
        return Err(match other.into_iter().find(|k| setting(k).is_some()) {
            Some(k) => bad(&format!(
                "{profile} uses {k}, which Kavach doesn't read yet"
            )),
            None => match named {
                Some(_) => bad(&format!("{profile} has no aws_access_key_id")),
                None => Failure::NoKey(KEY_ID.into()),
            },
        });
    };
    let secret = setting("aws_secret_access_key")
        .ok_or_else(|| bad(&format!("{profile} has no aws_secret_access_key")))?;
    let token = setting("aws_session_token");
    let keys = Keys { id, secret, token };
    Ok((keys, format!("AWS profile {name}")))
}

fn bad(why: &str) -> Failure {
    Failure::BadKey(format!("{why} (spec 8.4)"))
}

/// The text of the file at `path`; empty when there is no path or no
/// file. `which` names it in an error, never its path.
fn load(path: Option<PathBuf>, which: &str) -> Result<String, Failure> {
    let Some(path) = path else {
        return Ok(String::new());
    };
    match std::fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(String::new()),
        Err(e) => Err(bad(&format!(
            "the AWS {which} file can't be read: {}",
            e.kind()
        ))),
    }
}

/// The settings of section `[name]` in an AWS file's `text`, names in
/// lowercase; `None` if there is no such section. Comments (`#`, `;`)
/// and indented lines (nested settings) are skipped.
pub(crate) fn section(text: &str, name: &str) -> Option<Vec<(String, String)>> {
    let mut found: Option<Vec<(String, String)>> = None;
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with([' ', '\t']) {
            continue;
        }
        let line = line.trim();
        if line.is_empty() || line.starts_with(['#', ';']) {
            continue;
        }
        if let Some(head) = line.strip_prefix('[') {
            let head = head.split(']').next().unwrap_or("");
            let head: Vec<&str> = head.split_whitespace().collect();
            inside = head.join(" ") == name;
            if inside {
                found.get_or_insert_with(Vec::new);
            }
            continue;
        }
        if let (true, Some((k, v))) = (inside, line.split_once('=')) {
            let settings = found.get_or_insert_with(Vec::new);
            settings.push((k.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    found
}
