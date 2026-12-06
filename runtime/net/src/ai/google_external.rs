// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An external account's file (`"type": "external_account"`, spec 8.4,
//! *Google access tokens*): where its subject token comes from (a file,
//! an address, a program, or a signed request to AWS), and how STS is
//! told who asks. `google_subject.rs` gets the subject token.

use super::google_creds::{NOT_HTTPS, STS, server, text};
use super::wire::field;
use kavach_runtime_core::json::Tree;
use std::time::Duration;

/// An external account: where its subject token is, and where it is
/// exchanged.
pub(crate) struct External {
    pub audience: String,
    pub subject_type: String,
    pub token_url: String,
    pub subject: Subject,
    /// The JSON field the subject token is in; `None`: the whole text.
    pub json_field: Option<String>,
    /// The `client_id` and `client_secret` STS is told, if any.
    pub client: Option<(String, String)>,
    /// A workforce pool's `workforce_pool_user_project`.
    pub user_project: Option<String>,
}

/// Where a subject token is read from.
pub(crate) enum Subject {
    File(String),
    /// An address, and the headers to ask it with.
    Url(String, Vec<(String, String)>),
    /// A program to run (`executable`).
    Program(Program),
    /// A request to AWS, signed (`environment_id`).
    Aws(Aws),
}

/// An `executable` subject token source.
pub(crate) struct Program {
    /// The command, split at spaces.
    pub command: Vec<String>,
    pub timeout: Duration,
    pub output_file: Option<String>,
    /// The account impersonated, if any.
    pub email: Option<String>,
}

/// An AWS subject token source (`"environment_id": "aws1"`): where the
/// region, the role's credentials and a session token are asked for,
/// and the address of the signed request.
pub(crate) struct Aws {
    pub region_url: Option<String>,
    pub url: Option<String>,
    pub imdsv2_url: Option<String>,
    pub verify_url: String,
    /// The region and credentials from AWS's variables, when set.
    pub region: Option<String>,
    pub keys: Option<super::sigv4::Keys>,
}

/// An external account's file, read.
pub(crate) fn external(tree: &Tree) -> Result<External, &'static str> {
    let audience = text(tree, "audience").ok_or("has no audience")?;
    let subject_type = text(tree, "subject_token_type").ok_or("has no subject_token_type")?;
    let token_url = server(tree, "token_url", STS).ok_or(NOT_HTTPS)?;
    let Some(from @ Tree::Object(_)) = field(tree, "credential_source") else {
        return Err("has no credential_source");
    };
    let fetched = |name| match text(from, name) {
        Some(url) if url.starts_with("https://") || url.starts_with("http://") => Ok(Some(url)),
        Some(_) => Err("has an AWS credential_source address that is not http(s)"),
        None => Ok(None),
    };
    let subject = match (text(from, "file"), text(from, "url")) {
        _ if field(from, "environment_id").is_some() => {
            if text(from, "environment_id").as_deref() != Some("aws1") {
                return Err("has an environment_id that is not aws1");
            }
            Subject::Aws(Aws {
                region_url: fetched("region_url")?,
                url: fetched("url")?,
                imdsv2_url: fetched("imdsv2_session_token_url")?,
                verify_url: text(from, "regional_cred_verification_url")
                    .ok_or("has no regional_cred_verification_url")?,
                region: None,
                keys: None,
            })
        }
        _ if field(from, "executable").is_some() => program(tree, from)?,
        (Some(file), _) => Subject::File(file),
        (None, Some(url)) if url.starts_with("https://") || url.starts_with("http://") => {
            // Only headers that can't break the request's head.
            let fine =
                |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_graphic() || b == b' ');
            let headers = match field(from, "headers") {
                Some(Tree::Object(all)) => (all.iter())
                    .filter_map(|(k, v)| match v {
                        Tree::Text(v) if fine(k) && !k.contains([' ', ':']) && fine(v) => {
                            Some((k.clone(), v.clone()))
                        }
                        _ => None,
                    })
                    .collect(),
                _ => Vec::new(),
            };
            Subject::Url(url, headers)
        }
        _ => return Err("has a credential_source with no file or http(s) url"),
    };
    let json_field = match field(from, "format") {
        None => None,
        Some(format) => match text(format, "type").as_deref() {
            None | Some("text") => None,
            Some("json") => Some(
                text(format, "subject_token_field_name")
                    .ok_or("has a json format with no subject_token_field_name")?,
            ),
            Some(_) => return Err("has a format that is not text or json"),
        },
    };
    let client = match (text(tree, "client_id"), text(tree, "client_secret")) {
        (Some(id), Some(secret)) => Some((id, secret)),
        (Some(id), None) => Some((id, String::new())),
        _ => None,
    };
    Ok(External {
        audience,
        subject_type,
        token_url,
        subject,
        json_field,
        client,
        user_project: text(tree, "workforce_pool_user_project"),
    })
}

/// An `executable` source: its command split at spaces, its
/// `timeout_millis` (30 seconds, else 5 to 120), its `output_file`, and
/// the impersonated account's email from the file's address for it.
fn program(tree: &Tree, from: &Tree) -> Result<Subject, &'static str> {
    let Some(run @ Tree::Object(_)) = field(from, "executable") else {
        return Err("has an executable that is not an object");
    };
    let command = text(run, "command").ok_or("has an executable with no command")?;
    let ms = match field(run, "timeout_millis") {
        None => 30_000,
        Some(Tree::Int(n)) if (5_000..=120_000).contains(n) => *n as u64,
        Some(_) => return Err("has a timeout_millis that is not 5000 to 120000"),
    };
    let email = text(tree, "service_account_impersonation_url").and_then(|u| {
        let tail = u.rsplit('/').next()?;
        Some(tail.strip_suffix(":generateAccessToken")?.to_string())
    });
    Ok(Subject::Program(Program {
        command: command.split_whitespace().map(String::from).collect(),
        timeout: Duration::from_millis(ms),
        output_file: text(run, "output_file"),
        email,
    }))
}
