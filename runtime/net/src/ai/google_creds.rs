// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Finding and reading Google credentials for `Auth.GoogleToken` (spec
//! 8.4, *Google access tokens*), as Google's Application Default
//! Credentials find them: the file a variable names, `gcloud`'s default
//! file, then the metadata server of a Google machine. The kinds of
//! file are read here; `google.rs` gets their tokens. Nothing here
//! prints or keeps in an error a key, a secret or a file's path.

use super::http;
use super::wire::{Failure, field};
use kavach_runtime_core::base64;
use kavach_runtime_core::json::{self, Limits, Tree};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;

/// The variable naming the credentials file, when the `Model` names no
/// other.
pub(crate) const VARIABLE: &str = "GOOGLE_APPLICATION_CREDENTIALS";

/// The token servers a file that names none uses.
const OAUTH: &str = "https://oauth2.googleapis.com/token";
const STS: &str = "https://sts.googleapis.com/v1/token";

/// How long the metadata server has to say it is there.
const PROBE: Duration = Duration::from_secs(2);

/// Credentials, read from a file or found on the machine. Nothing here
/// has `Debug`, so a secret can't be printed by mistake.
pub(crate) struct Credentials {
    /// What a token is kept by: a hash of the file's text, or of the
    /// metadata server's host.
    pub(super) id: String,
    pub(super) source: Source,
}

/// Where a token comes from.
pub(crate) enum Source {
    /// A service account's key (`"type": "service_account"`).
    Service(Account),
    /// A user's refresh token (`"type": "authorized_user"`).
    User {
        client_id: String,
        secret: String,
        refresh: String,
        token_uri: String,
    },
    /// Workload identity federation (`"type": "external_account"`).
    External(External),
    /// Another account's token, got with the first one's.
    Impersonated {
        of: Box<Source>,
        url: String,
        delegates: Vec<String>,
    },
    /// The metadata server at this host (and port).
    Metadata(String),
}

/// An external account: where its subject token is, and where it is
/// exchanged.
pub(crate) struct External {
    pub audience: String,
    pub subject_type: String,
    pub token_url: String,
    pub subject: Subject,
    /// The JSON field the subject token is in; `None`: the whole text.
    pub json_field: Option<String>,
}

/// Where a subject token is read from.
pub(crate) enum Subject {
    File(String),
    /// An address, and the headers to ask it with.
    Url(String, Vec<(String, String)>),
}

/// A service account's key. The key is PKCS #8.
pub(crate) struct Account {
    pub email: String,
    pub key_id: Option<String>,
    pub key: Vec<u8>,
    pub token_uri: String,
}

/// The credentials for a call: the file the variable `named` (the
/// `Model`'s `api_key_env`) names, and nothing else; else the file
/// `GOOGLE_APPLICATION_CREDENTIALS` names, `gcloud`'s default file, or
/// the metadata server. Variables are read with `get`, as a key is. Also
/// the variable the call's gate is named by.
pub(crate) fn find(
    named: Option<&str>,
    get: impl Fn(&str) -> Option<String>,
) -> Result<(Credentials, String), Failure> {
    let read = |name: &str| {
        get(name)
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty())
    };
    let variable = named.unwrap_or(VARIABLE).to_string();
    if let Some(path) = read(&variable) {
        let what = format!("the Google credentials file that {variable} names");
        let found = Credentials::load(&path, &what).map_err(Failure::BadKey)?;
        return Ok((found, variable));
    }
    if named.is_some() {
        return Err(Failure::NoKey(variable));
    }
    if let Some(path) = gcloud_file(&read).filter(|p| p.exists()) {
        let path = path.to_string_lossy();
        let found = Credentials::load(&path, "gcloud's default credentials file");
        return Ok((found.map_err(Failure::BadKey)?, variable));
    }
    let host = read("GCE_METADATA_HOST").unwrap_or_else(|| "169.254.169.254".into());
    if on_google(&host) {
        return Ok((Credentials::metadata(host), variable));
    }
    Err(Failure::NoKey(variable))
}

/// Where `gcloud auth application-default login` writes its file.
pub(crate) fn gcloud_file(read: &dyn Fn(&str) -> Option<String>) -> Option<PathBuf> {
    let folder = match read("CLOUDSDK_CONFIG") {
        Some(f) => PathBuf::from(f),
        None if cfg!(windows) => PathBuf::from(read("APPDATA")?).join("gcloud"),
        None => PathBuf::from(read("HOME")?).join(".config").join("gcloud"),
    };
    Some(folder.join("application_default_credentials.json"))
}

/// Whether a metadata server answers at `host`, asked once a run.
fn on_google(host: &str) -> bool {
    static SEEN: Mutex<Option<HashMap<String, bool>>> = Mutex::new(None);
    let mut seen = SEEN.lock().unwrap_or_else(|e| e.into_inner());
    let seen = seen.get_or_insert_with(HashMap::new);
    *(seen.entry(host.to_string())).or_insert_with(|| answers(host, PROBE))
}

/// Whether `host` (a host and port, nothing else) answers `GET /` within
/// `wait` as Google's metadata server does.
pub(crate) fn answers(host: &str, wait: Duration) -> bool {
    let fine = |c: char| c.is_ascii_alphanumeric() || ".-:[]".contains(c);
    if !host.chars().all(fine) {
        return false;
    }
    let asked = http::get(
        &format!("http://{host}/"),
        &[("metadata-flavor", "Google")],
        wait,
    );
    matches!(asked, Ok((_, headers, _))
        if headers.iter().any(|(k, v)| k == "metadata-flavor" && v == "Google"))
}

impl Credentials {
    /// The file at `path` (`what` says which), read; else why not, in
    /// words that never quote the file.
    pub(crate) fn load(path: &str, what: &str) -> Result<Credentials, String> {
        let text = std::fs::read_to_string(path).map_err(|e| match e.kind() {
            std::io::ErrorKind::NotFound => "is not there".to_string(),
            k => format!("can't be read: {k}"),
        });
        text.and_then(|t| Credentials::read(&t).map_err(str::to_string))
            .map_err(|why| format!("{what} {why} (spec 8.4)"))
    }

    /// A file's text, read.
    pub(crate) fn read(text: &str) -> Result<Credentials, &'static str> {
        let tree = json::parse(text, &Limits::default()).map_err(|_| "is not JSON")?;
        Ok(Credentials {
            id: hash(text),
            source: source(&tree)?,
        })
    }

    pub(crate) fn metadata(host: String) -> Credentials {
        Credentials {
            id: hash(&format!("metadata server {host}")),
            source: Source::Metadata(host),
        }
    }
}

fn hash(text: &str) -> String {
    let digest = ring::digest::digest(&ring::digest::SHA256, text.as_bytes());
    base64::encode(digest.as_ref(), true, false)
}

/// Field `name`, as text that is not empty.
fn text(tree: &Tree, name: &str) -> Option<String> {
    match field(tree, name) {
        Some(Tree::Text(s)) if !s.trim().is_empty() => Some(s.trim().to_string()),
        _ => None,
    }
}

/// Field `name`, a token server's address, else `default`; `None` if it
/// is not one a token may be fetched from.
fn server(tree: &Tree, name: &str, default: &str) -> Option<String> {
    let url = text(tree, name).unwrap_or_else(|| default.into());
    allowed(&url).then_some(url)
}

fn source(tree: &Tree) -> Result<Source, &'static str> {
    match text(tree, "type").as_deref() {
        Some("service_account") => Account::read(tree).map(Source::Service),
        Some("authorized_user") => Ok(Source::User {
            client_id: text(tree, "client_id").ok_or("has no client_id")?,
            secret: text(tree, "client_secret").ok_or("has no client_secret")?,
            refresh: text(tree, "refresh_token").ok_or("has no refresh_token")?,
            token_uri: server(tree, "token_uri", OAUTH).ok_or(NOT_HTTPS)?,
        }),
        Some("external_account") => impersonated(tree, Source::External(external(tree)?)),
        Some("impersonated_service_account") => {
            if text(tree, "service_account_impersonation_url").is_none() {
                return Err("has no service_account_impersonation_url");
            }
            match field(tree, "source_credentials") {
                Some(inner @ Tree::Object(_)) => impersonated(tree, source(inner)?),
                _ => Err("has no source_credentials"),
            }
        }
        _ => Err(
            "is not a kind Kavach reads (\"type\": service_account, authorized_user, external_account or impersonated_service_account)",
        ),
    }
}

const NOT_HTTPS: &str = "has a token server that is not https:// (http:// only on this machine)";

/// `of`, through the account the file's impersonation address names, if
/// it names one.
fn impersonated(tree: &Tree, of: Source) -> Result<Source, &'static str> {
    if text(tree, "service_account_impersonation_url").is_none() {
        return Ok(of);
    }
    let url = server(tree, "service_account_impersonation_url", "").ok_or(NOT_HTTPS)?;
    let delegates = match field(tree, "delegates") {
        Some(Tree::Array(items)) => (items.iter())
            .filter_map(|d| match d {
                Tree::Text(s) => Some(s.clone()),
                _ => None,
            })
            .collect(),
        _ => Vec::new(),
    };
    Ok(Source::Impersonated {
        of: Box::new(of),
        url,
        delegates,
    })
}

fn external(tree: &Tree) -> Result<External, &'static str> {
    let audience = text(tree, "audience").ok_or("has no audience")?;
    let subject_type = text(tree, "subject_token_type").ok_or("has no subject_token_type")?;
    let token_url = server(tree, "token_url", STS).ok_or(NOT_HTTPS)?;
    let Some(from @ Tree::Object(_)) = field(tree, "credential_source") else {
        return Err("has no credential_source");
    };
    if field(from, "environment_id").is_some() {
        return Err("has an AWS credential_source, which Kavach doesn't read yet");
    }
    if field(from, "executable").is_some() {
        return Err("has an executable credential_source, which Kavach doesn't read yet");
    }
    let subject = match (text(from, "file"), text(from, "url")) {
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
    Ok(External {
        audience,
        subject_type,
        token_url,
        subject,
        json_field,
    })
}

impl Account {
    /// A service account's key file, read.
    pub(crate) fn read(tree: &Tree) -> Result<Account, &'static str> {
        let email = text(tree, "client_email").ok_or("has no client_email")?;
        let pem = text(tree, "private_key").ok_or("has no private_key")?;
        let key = pkcs8(&pem).ok_or("has a private_key that is not an RSA key in PEM")?;
        Ok(Account {
            email,
            key_id: text(tree, "private_key_id"),
            key,
            token_uri: server(tree, "token_uri", OAUTH).ok_or(NOT_HTTPS)?,
        })
    }
}

/// The DER bytes of a PEM `PRIVATE KEY`, if `ring` takes it as RSA.
fn pkcs8(pem: &str) -> Option<Vec<u8>> {
    let body = pem
        .split("-----BEGIN PRIVATE KEY-----")
        .nth(1)?
        .split("-----END PRIVATE KEY-----")
        .next()?;
    let body: String = body.chars().filter(|c| !c.is_whitespace()).collect();
    let der = base64::decode(&body, false).ok()?;
    ring::signature::RsaKeyPair::from_pkcs8(&der).ok()?;
    Some(der)
}

/// Whether a token is fetched from `uri`: over TLS, or over plain HTTP
/// to this machine only (a test server).
pub(crate) fn allowed(uri: &str) -> bool {
    if uri.starts_with("https://") {
        return true;
    }
    let Some(rest) = uri.strip_prefix("http://") else {
        return false;
    };
    let host = rest.split('/').next().unwrap_or("");
    let name = match host.strip_prefix('[') {
        Some(v6) => v6.split(']').next().unwrap_or(""),
        None => host.split(':').next().unwrap_or(""),
    };
    matches!(name, "127.0.0.1" | "localhost" | "::1")
}
