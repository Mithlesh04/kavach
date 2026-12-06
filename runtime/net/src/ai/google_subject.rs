// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! An external account's subject token (spec 8.4, *Google access
//! tokens*), which Google's STS exchanges for an access token: read from
//! a file or an address, printed by a program, or a request to AWS signed
//! with the machine's AWS credentials. Nothing here prints or keeps in an
//! error a token, a key or a secret.

use super::google::{encode, fetching, reached};
use super::google_creds::{Aws, External, Program, Subject};
use super::http;
use super::sigv4::{self, Keys, Scope};
use super::wire::{Kind, field};
use kavach_runtime_core::json::{self, Limits, Tree};
use std::io::Read;
use std::time::{Duration, Instant};

type Got<T> = Result<T, (Kind, String)>;

fn bad(why: &str) -> (Kind, String) {
    (Kind::BadKey, fetching(why))
}

/// The subject token of `external`.
pub(crate) fn token(external: &External, timeout: Duration) -> Got<String> {
    let text = match &external.subject {
        Subject::File(path) => std::fs::read_to_string(path).map_err(|e| {
            bad(&format!(
                "the subject token file can't be read: {}",
                e.kind()
            ))
        })?,
        Subject::Url(url, headers) => {
            let shown: Vec<(&str, &str)> = (headers.iter())
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            asked(
                http::get(url, &shown, timeout),
                "the subject token's address",
            )?
        }
        Subject::Program(program) => return run(program, external),
        Subject::Aws(aws) => return signed(aws, &external.audience, timeout),
    };
    let subject = match &external.json_field {
        None => Some(text.trim().to_string()),
        Some(name) => match json::parse(&text, &Limits::default()) {
            Ok(tree) => match field(&tree, name) {
                Some(Tree::Text(s)) => Some(s.trim().to_string()),
                _ => None,
            },
            Err(_) => None,
        },
    };
    subject
        .filter(|s| !s.is_empty())
        .ok_or_else(|| bad("the subject token is empty or not there"))
}

/// The body of a reply with a 2xx status, as text; `what` names the
/// address in an error.
fn asked(sent: Result<http::Whole, http::Trouble>, what: &str) -> Got<String> {
    let (status, _, body) = reached(sent)?;
    if !(200..300).contains(&status) {
        let m = format!("{what} said {status}");
        return Err((Kind::Other(status), fetching(&m)));
    }
    Ok(String::from_utf8_lossy(&body).trim().to_string())
}

/// Runs an `executable` source, as Google's "executable-sourced
/// credentials" say, and reads the token it prints.
fn run(program: &Program, external: &External) -> Got<String> {
    let (name, args) =
        (program.command.split_first()).ok_or_else(|| bad("the command is empty"))?;
    let mut command = std::process::Command::new(name);
    command
        .args(args)
        .env("GOOGLE_EXTERNAL_ACCOUNT_AUDIENCE", &external.audience)
        .env("GOOGLE_EXTERNAL_ACCOUNT_TOKEN_TYPE", &external.subject_type)
        .env("GOOGLE_EXTERNAL_ACCOUNT_INTERACTIVE", "0")
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::null());
    if let Some(email) = &program.email {
        command.env("GOOGLE_EXTERNAL_ACCOUNT_IMPERSONATED_EMAIL", email);
    }
    if let Some(file) = &program.output_file {
        command.env("GOOGLE_EXTERNAL_ACCOUNT_OUTPUT_FILE", file);
    }
    let mut child =
        (command.spawn()).map_err(|e| bad(&format!("the program can't be run: {}", e.kind())))?;
    // Read what it prints on a thread of its own, so a full pipe can't
    // stop it; at most a megabyte.
    let out = child.stdout.take();
    let reading = std::thread::spawn(move || {
        let mut text = Vec::new();
        if let Some(out) = out {
            let _ = out.take(1_000_000).read_to_end(&mut text);
        }
        text
    });
    let deadline = Instant::now() + program.timeout;
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if Instant::now() < deadline => std::thread::sleep(Duration::from_millis(10)),
            _ => {
                let _ = child.kill();
                let _ = child.wait();
                let m = "the program didn't finish within its timeout_millis";
                return Err((Kind::TimedOut, fetching(m)));
            }
        }
    };
    let printed = reading.join().unwrap_or_default();
    if !status.success() {
        let code = status.code().map_or("none".into(), |c| c.to_string());
        return Err(bad(&format!("the program stopped with exit code {code}")));
    }
    printed_token(&String::from_utf8_lossy(&printed), now())
}

fn now() -> i64 {
    (std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH))
        .map_or(0, |d| d.as_secs() as i64)
}

/// The token in what an `executable` printed, at `now` (seconds since
/// 1970): version 1, `success`, and an `id_token` or `saml_response` by
/// its `token_type`, not past its `expiration_time`.
pub(crate) fn printed_token(printed: &str, now: i64) -> Got<String> {
    let tree =
        json::parse(printed, &Limits::default()).map_err(|_| bad("the program printed no JSON"))?;
    let text = |name| match field(&tree, name) {
        Some(Tree::Text(s)) => s.as_str(),
        _ => "",
    };
    if !matches!(field(&tree, "version"), Some(Tree::Int(1))) {
        return Err(bad("the program's reply is not version 1"));
    }
    match field(&tree, "success") {
        Some(Tree::Bool(true)) => {}
        Some(Tree::Bool(false)) => {
            let why = format!("the program said {}: {}", text("code"), text("message"));
            return Err(bad(&why));
        }
        _ => return Err(bad("the program's reply has no success")),
    }
    if let Some(Tree::Int(ends)) = field(&tree, "expiration_time")
        && *ends <= now
    {
        return Err(bad("the program's token has expired"));
    }
    let token = match text("token_type") {
        "urn:ietf:params:oauth:token-type:jwt" | "urn:ietf:params:oauth:token-type:id_token" => {
            text("id_token")
        }
        "urn:ietf:params:oauth:token-type:saml2" => text("saml_response"),
        _ => {
            return Err(bad(
                "the program's reply has a token_type Kavach doesn't know",
            ));
        }
    };
    Some(token.trim().to_string())
        .filter(|t| !t.is_empty())
        .ok_or_else(|| bad("the program's reply has no token"))
}

/// The subject token for AWS: a `GetCallerIdentity` request signed with
/// the machine's AWS credentials, as Google's STS reads it.
fn signed(aws: &Aws, audience: &str, timeout: Duration) -> Got<String> {
    let fetched;
    let mut session = Vec::new();
    if let (Some(url), true) = (&aws.imdsv2_url, aws.region.is_none() || aws.keys.is_none()) {
        let ttl = [("x-aws-ec2-metadata-token-ttl-seconds", "300")];
        let t = asked(
            http::put(url, &ttl, timeout),
            "the AWS session token's address",
        )?;
        session.push(("x-aws-ec2-metadata-token", t));
    }
    let headers: Vec<(&str, &str)> = session.iter().map(|(k, v)| (*k, v.as_str())).collect();
    let region = match &aws.region {
        Some(r) => r.clone(),
        None => {
            let url = (aws.region_url.as_ref())
                .ok_or_else(|| bad("no AWS region is set and the file has no region_url"))?;
            // An availability zone, such as `us-east-1b`: the region
            // without its last letter.
            let mut zone = asked(
                http::get(url, &headers, timeout),
                "the AWS region's address",
            )?;
            zone.pop();
            zone
        }
    };
    let keys = match &aws.keys {
        Some(k) => k,
        None => {
            let url = (aws.url.as_ref())
                .ok_or_else(|| bad("no AWS credentials are set and the file has no url"))?;
            let url = url.trim_end_matches('/');
            let role = asked(http::get(url, &headers, timeout), "the AWS role's address")?;
            let role = role.lines().next().unwrap_or("");
            let what = "the AWS credentials' address";
            let text = asked(http::get(&format!("{url}/{role}"), &headers, timeout), what)?;
            fetched =
                role_keys(&text).ok_or_else(|| bad("the AWS role's credentials are not there"))?;
            &fetched
        }
    };
    let scope = Scope {
        service: "sts".into(),
        region,
    };
    if !scope.valid() {
        return Err(bad("the AWS region is not letters, digits and -"));
    }
    let url = aws.verify_url.replace("{region}", &scope.region);
    let rest = (url.strip_prefix("https://"))
        .ok_or_else(|| bad("the regional_cred_verification_url is not https://"))?;
    let at = rest.find(['/', '?']).unwrap_or(rest.len());
    let (host, target) = (&rest[..at], &rest[at..]);
    let target = if target.starts_with('?') {
        format!("/{target}")
    } else {
        target.to_string()
    };
    let target = if target.is_empty() {
        "/".to_string()
    } else {
        target
    };
    let mut headers = vec![
        ("host".to_string(), host.to_string()),
        (
            "x-goog-cloud-target-resource".to_string(),
            audience.to_string(),
        ),
    ];
    let date = sigv4::amz_date(now() * 1000);
    let made = sigv4::sign("POST", &target, &headers, b"", keys, &scope, &date);
    headers.extend(made.headers);
    Ok(encode(&request_json(&url, &headers)))
}

/// The signed request as Google's STS reads it: `headers` as a list of
/// `key` and `value`, `method` and `url`.
pub(crate) fn request_json(url: &str, headers: &[(String, String)]) -> String {
    let text = |s: &str| Tree::Text(s.to_string());
    let listed = (headers.iter())
        .map(|(k, v)| {
            let k = if k == "authorization" {
                "Authorization"
            } else {
                k
            };
            Tree::Object(vec![("key".into(), text(k)), ("value".into(), text(v))])
        })
        .collect();
    let all = vec![
        ("headers".into(), Tree::Array(listed)),
        ("method".into(), text("POST")),
        ("url".into(), text(url)),
    ];
    json::write(&Tree::Object(all), 0)
}

/// A role's credentials from the metadata server's JSON reply.
fn role_keys(text: &str) -> Option<Keys> {
    let tree = json::parse(text, &Limits::default()).ok()?;
    let get = |name| match field(&tree, name) {
        Some(Tree::Text(s)) if !s.is_empty() => Some(s.clone()),
        _ => None,
    };
    Some(Keys {
        id: get("AccessKeyId")?,
        secret: get("SecretAccessKey")?,
        token: get("Token"),
    })
}
