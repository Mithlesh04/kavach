// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Google access tokens (`Auth.GoogleToken`, spec 8.4, *Google access
//! tokens*), got from the credentials `google_creds.rs` finds: a service
//! account's signed JWT, a user's refresh token, a subject token
//! exchanged at Google's STS, another account's token through
//! impersonation, or the metadata server's. A token is kept until
//! shortly before it ends. Nothing here prints or keeps in an error a
//! key, a secret, the JWT or a token.

use super::google_creds::{Account, Credentials, External, Source, Subject};
use super::http;
use super::wire::Kind;
use kavach_runtime_core::base64;
use kavach_runtime_core::json::{self, Limits, Tree};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

/// How long before its end a token is no longer used.
const MARGIN: Duration = Duration::from_secs(300);

/// How long a JWT, or an impersonated token, is asked to last: the most
/// Google gives.
const LIFETIME: i64 = 3600;

/// The scope a token is got with to impersonate another account.
const CLOUD_PLATFORM: &str = "https://www.googleapis.com/auth/cloud-platform";

/// The JWT that asks for a token for `scope`, issued at `now` (seconds
/// since 1970): RS256, header `alg`, `typ` and `kid`; claims `iss`,
/// `scope`, `aud` (the token server), `iat` and `exp` an hour on.
pub(crate) fn assertion(account: &Account, scope: &str, now: i64) -> Result<String, String> {
    let text = |s: &str| Tree::Text(s.to_string());
    let mut header = vec![("alg".into(), text("RS256")), ("typ".into(), text("JWT"))];
    if let Some(id) = &account.key_id {
        header.push(("kid".into(), text(id)));
    }
    let claims = vec![
        ("iss".into(), text(&account.email)),
        ("scope".into(), text(scope)),
        ("aud".into(), text(&account.token_uri)),
        ("iat".into(), Tree::Int(now)),
        ("exp".into(), Tree::Int(now + LIFETIME)),
    ];
    let part = |fields| {
        base64::encode(
            json::write(&Tree::Object(fields), 0).as_bytes(),
            true,
            false,
        )
    };
    let signed = format!("{}.{}", part(header), part(claims));
    let cant = || "the service account's private key can't sign".to_string();
    let pair = ring::signature::RsaKeyPair::from_pkcs8(&account.key).map_err(|_| cant())?;
    let mut signature = vec![0; pair.public().modulus_len()];
    pair.sign(
        &ring::signature::RSA_PKCS1_SHA256,
        &ring::rand::SystemRandom::new(),
        signed.as_bytes(),
        &mut signature,
    )
    .map_err(|_| cant())?;
    Ok(format!(
        "{signed}.{}",
        base64::encode(&signature, true, false)
    ))
}

/// The tokens fetched: by credentials and scope, each with the moment it
/// is no longer used.
type Kept = HashMap<(String, String), (String, Instant)>;

fn kept() -> &'static Mutex<Kept> {
    static KEPT: OnceLock<Mutex<Kept>> = OnceLock::new();
    KEPT.get_or_init(Mutex::default)
}

/// An access token for `scope`: the one kept, while it has more than
/// `MARGIN` left, else a new one. Else what went wrong, as the
/// provider's trouble would be.
pub(crate) fn token(
    credentials: &Credentials,
    scope: &str,
    timeout: Duration,
) -> Result<String, (Kind, String)> {
    // One fetch at a time, so `ask`s started together share one token.
    static FETCHING: Mutex<()> = Mutex::new(());
    let _one = FETCHING.lock().unwrap_or_else(|e| e.into_inner());
    let id = (credentials.id.clone(), scope.to_string());
    let now = Instant::now();
    {
        let all = kept().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((token, until)) = all.get(&id)
            && *until > now
        {
            return Ok(token.clone());
        }
    }
    let (token, lasts) = fetch(&credentials.source, scope, timeout)?;
    // A token that lasts no longer than the margin is used once.
    if let Some(lasts) = lasts.and_then(|s| s.checked_sub(MARGIN)) {
        let mut all = kept().lock().unwrap_or_else(|e| e.into_inner());
        all.insert(id, (token.clone(), now + lasts));
    }
    Ok(token)
}

/// Drops the token kept for `scope`: the provider refused it (401).
pub(crate) fn forget(credentials: &Credentials, scope: &str) {
    let mut all = kept().lock().unwrap_or_else(|e| e.into_inner());
    all.remove(&(credentials.id.clone(), scope.to_string()));
}

/// A new token from `source`, and how long it lasts.
fn fetch(
    source: &Source,
    scope: &str,
    timeout: Duration,
) -> Result<(String, Option<Duration>), (Kind, String)> {
    match source {
        Source::Service(account) => {
            let seconds = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_or(0, |d| d.as_secs() as i64);
            let jwt = assertion(account, scope, seconds).map_err(|m| (Kind::BadKey, m))?;
            let grant = "urn:ietf:params:oauth:grant-type:jwt-bearer";
            let form = [("grant_type", grant), ("assertion", jwt.as_str())];
            post_form(&account.token_uri, &form, timeout)
        }
        Source::User {
            client_id,
            secret,
            refresh,
            token_uri,
        } => {
            let form = [
                ("grant_type", "refresh_token"),
                ("client_id", client_id.as_str()),
                ("client_secret", secret.as_str()),
                ("refresh_token", refresh.as_str()),
            ];
            post_form(token_uri, &form, timeout)
        }
        Source::External(external) => exchange(external, scope, timeout),
        Source::Impersonated { of, url, delegates } => {
            let (first, _) = fetch(of, CLOUD_PLATFORM, timeout)?;
            impersonate(url, &first, scope, delegates, timeout)
        }
        Source::Metadata(host) => {
            let scopes: Vec<&str> = scope.split_whitespace().collect();
            let url = format!(
                "http://{host}/computeMetadata/v1/instance/service-accounts/default/token?scopes={}",
                encode(&scopes.join(","))
            );
            let (status, _, body) =
                reached(http::get(&url, &[("metadata-flavor", "Google")], timeout))?;
            read_reply(status, &String::from_utf8_lossy(&body))
        }
    }
}

/// An external account's subject token, exchanged at Google's STS.
fn exchange(
    external: &External,
    scope: &str,
    timeout: Duration,
) -> Result<(String, Option<Duration>), (Kind, String)> {
    let text = match &external.subject {
        Subject::File(path) => std::fs::read_to_string(path).map_err(|e| {
            let m = format!("the subject token file can't be read: {}", e.kind());
            (Kind::BadKey, fetching(&m))
        })?,
        Subject::Url(url, headers) => {
            let shown: Vec<(&str, &str)> = (headers.iter())
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            let (status, _, body) = reached(http::get(url, &shown, timeout))?;
            if !(200..300).contains(&status) {
                let m = format!("the subject token's address said {status}");
                return Err((Kind::Other(status), fetching(&m)));
            }
            String::from_utf8_lossy(&body).into_owned()
        }
    };
    let subject = match &external.json_field {
        None => Some(text.trim().to_string()),
        Some(name) => match json::parse(&text, &Limits::default()) {
            Ok(tree) => match super::wire::field(&tree, name) {
                Some(Tree::Text(s)) => Some(s.trim().to_string()),
                _ => None,
            },
            Err(_) => None,
        },
    };
    let Some(subject) = subject.filter(|s| !s.is_empty()) else {
        return Err((
            Kind::BadKey,
            fetching("the subject token is empty or not there"),
        ));
    };
    let form = [
        (
            "grant_type",
            "urn:ietf:params:oauth:grant-type:token-exchange",
        ),
        ("audience", external.audience.as_str()),
        ("scope", scope),
        (
            "requested_token_type",
            "urn:ietf:params:oauth:token-type:access_token",
        ),
        ("subject_token", subject.as_str()),
        ("subject_token_type", external.subject_type.as_str()),
    ];
    post_form(&external.token_url, &form, timeout)
}

/// The token of the account `url` names, for `scope`, got with `first`.
/// It lasts the `LIFETIME` asked for.
fn impersonate(
    url: &str,
    first: &str,
    scope: &str,
    delegates: &[String],
    timeout: Duration,
) -> Result<(String, Option<Duration>), (Kind, String)> {
    let texts =
        |all: Vec<&str>| Tree::Array(all.into_iter().map(|s| Tree::Text(s.into())).collect());
    let mut body = vec![
        ("scope".into(), texts(scope.split_whitespace().collect())),
        ("lifetime".into(), Tree::Text(format!("{LIFETIME}s"))),
    ];
    if !delegates.is_empty() {
        body.push((
            "delegates".into(),
            texts(delegates.iter().map(String::as_str).collect()),
        ));
    }
    let bearer = format!("Bearer {first}");
    let headers = [
        ("authorization", bearer.as_str()),
        ("content-type", "application/json"),
    ];
    let body = json::write(&Tree::Object(body), 0);
    let (status, _, reply) = reached(http::post(url, &headers, body.as_bytes(), timeout))?;
    let tree =
        json::parse(&String::from_utf8_lossy(&reply), &Limits::default()).unwrap_or(Tree::Null);
    if (200..300).contains(&status) {
        return match super::wire::field(&tree, "accessToken") {
            Some(Tree::Text(t)) if usable(t) => {
                Ok((t.clone(), Some(Duration::from_secs(LIFETIME as u64))))
            }
            _ => Err((
                Kind::Other(status),
                fetching("the reply has no accessToken"),
            )),
        };
    }
    let message = match super::wire::field(&tree, "error") {
        Some(error) => match super::wire::field(error, "message") {
            Some(Tree::Text(m)) => m.as_str(),
            _ => "",
        },
        None => "",
    };
    Err(trouble(status, "", message))
}

/// Posts `form` to a token server and reads its reply.
fn post_form(
    url: &str,
    form: &[(&str, &str)],
    timeout: Duration,
) -> Result<(String, Option<Duration>), (Kind, String)> {
    let body: Vec<String> = (form.iter())
        .map(|(k, v)| format!("{}={}", encode(k), encode(v)))
        .collect();
    let headers = [("content-type", "application/x-www-form-urlencoded")];
    let sent = http::post(url, &headers, body.join("&").as_bytes(), timeout);
    let (status, _, reply) = reached(sent)?;
    read_reply(status, &String::from_utf8_lossy(&reply))
}

/// `text` percent-encoded for a form or a query: all but letters,
/// digits, `-`, `.`, `_` and `~`.
fn encode(text: &str) -> String {
    let mut out = String::new();
    for b in text.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                out.push(b as char)
            }
            _ => out.push_str(&format!("%{b:02X}")),
        }
    }
    out
}

/// A reply, or the trouble of getting none.
fn reached(sent: Result<http::Whole, http::Trouble>) -> Result<http::Whole, (Kind, String)> {
    sent.map_err(|t| match t {
        http::Trouble::TimedOut(m) => (Kind::TimedOut, fetching(&m)),
        http::Trouble::Network(m) => (Kind::Network, fetching(&m)),
        http::Trouble::TooLarge(m) => (Kind::Other(0), fetching(&m)),
    })
}

fn fetching(why: &str) -> String {
    format!("getting a Google access token failed: {why}")
}

/// Whether `token` can go in a header as it is.
fn usable(token: &str) -> bool {
    !token.is_empty() && token.bytes().all(|b| b.is_ascii_graphic())
}

/// The token in a token server's reply, and how long it lasts; else the
/// trouble its error means. Only the error's code and description are
/// kept, never the reply itself.
pub(crate) fn read_reply(
    status: i64,
    body: &str,
) -> Result<(String, Option<Duration>), (Kind, String)> {
    let tree = json::parse(body, &Limits::default()).unwrap_or(Tree::Null);
    let field = |name| match super::wire::field(&tree, name) {
        Some(Tree::Text(s)) => s.as_str(),
        _ => "",
    };
    if (200..300).contains(&status) {
        let token = Some(field("access_token")).filter(|t| usable(t));
        let Some(token) = token else {
            let m = "the token server's reply has no access_token";
            return Err((Kind::Other(status), fetching(m)));
        };
        let lasts = match super::wire::field(&tree, "expires_in") {
            Some(Tree::Int(n)) if *n > 0 => Some(Duration::from_secs(*n as u64)),
            _ => None,
        };
        return Ok((token.to_string(), lasts));
    }
    Err(trouble(status, field("error"), field("error_description")))
}

/// What a token server's error `status`, with its `code` and
/// `description`, means.
fn trouble(status: i64, code: &str, description: &str) -> (Kind, String) {
    let kind = match status {
        400 if code == "invalid_scope" => Kind::BadRequest,
        400 | 401 | 403 => Kind::BadKey,
        429 => Kind::RateLimited,
        500 | 502 | 503 => Kind::Overloaded,
        504 => Kind::TimedOut,
        s => Kind::Other(s),
    };
    let mut why = format!("the token server said {status}");
    for part in [code, description] {
        if !part.is_empty() {
            why.push_str(": ");
            why.push_str(part);
        }
    }
    (kind, fetching(&why))
}
