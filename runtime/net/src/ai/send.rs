// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Sending one try of an `ask` (spec 8.4): the key read and put where the
//! provider's `auth` says, the address `KAVACH_AI_URL` may change, and the
//! gate of the provider and key. Provider code never sees the key. A
//! request for AWS is signed on each try, just before it is sent; one for
//! Google gets an access token then, kept while it lasts.

use super::wire::{Auth, Call, Failure, Kind};
use super::{Request, gate, google, google_creds, http, sigv4};
use std::sync::{Arc, mpsc};

/// A request ready to send, as often as it is sent again.
pub(crate) struct Sending {
    url: String,
    headers: Vec<(String, String)>,
    body: String,
    timeout: std::time::Duration,
    gate: String,
    /// The credentials and scope a request for AWS is signed with.
    aws: Option<Arc<Signer>>,
    /// The credentials and scope of a request for Google.
    google: Option<Arc<(google_creds::Credentials, String)>>,
}

struct Signer {
    keys: sigv4::Keys,
    scope: sigv4::Scope,
}

/// What one try gave: a reply (its status, headers in lowercase, and
/// body), or no reply at all.
pub(crate) enum Sent {
    Reply(i64, Vec<(String, String)>, String),
    Failed(Kind, String),
}

/// A try in progress on a helper thread.
pub(crate) struct Pending {
    done: mpsc::Receiver<Sent>,
}

impl Pending {
    /// One look at whether the try has finished.
    pub(crate) fn poll(&self) -> Option<Sent> {
        match self.done.try_recv() {
            Ok(s) => Some(s),
            Err(mpsc::TryRecvError::Empty) => None,
            Err(mpsc::TryRecvError::Disconnected) => {
                Some(Sent::Failed(Kind::Network, "the call stopped".into()))
            }
        }
    }
}

impl Sending {
    /// `call` with its key, or why it can't be sent: its key's variable
    /// (the `Model`'s `api_key_env`, else the provider's) is not set, or
    /// for AWS, a credential's (spec 8.4); or, for Google, no credentials
    /// are found, or their file can't be used.
    pub(crate) fn new(call: Call, req: &Request) -> Result<Sending, Failure> {
        // As the program sees variables: `--env`, the environment, then
        // `[env.vars]` and `.env` (spec 10.13).
        let get = kavach_runtime_core::env_file::get;
        let mut headers = Vec::new();
        let mut aws = None;
        let mut google = None;
        let variable = match call.auth {
            Auth::AwsSignature(scope) => {
                let keys = sigv4::Keys::read(get).map_err(|v| Failure::NoKey(v.into()))?;
                aws = Some(Arc::new(Signer { keys, scope }));
                sigv4::KEY_ID.to_string()
            }
            Auth::GoogleToken(scope) => {
                let (found, variable) = google_creds::find(req.api_key_env.as_deref(), get)?;
                google = Some(Arc::new((found, scope)));
                variable
            }
            Auth::NoKey => req.api_key_env.clone().unwrap_or(call.key_variable),
            auth => {
                let variable = req.api_key_env.clone().unwrap_or(call.key_variable);
                let key = get(&variable).ok_or_else(|| Failure::NoKey(variable.clone()))?;
                match auth {
                    Auth::Bearer => {
                        headers.push(("authorization".into(), format!("Bearer {}", key.trim())));
                    }
                    Auth::InHeader(name) => headers.push((name, key.trim().to_string())),
                    _ => {}
                }
                variable
            }
        };
        headers.extend(call.headers);
        // A model with its own address keeps it, except under `kavach
        // test`, so a test can send it to a fake server (spec 8.4).
        let url = match get("KAVACH_AI_URL") {
            Some(to) if req.api_url.is_none() || req.under_test => moved(&call.url, &to),
            _ => call.url,
        };
        Ok(Sending {
            url,
            headers,
            body: call.body,
            timeout: req.timeout,
            gate: format!("{} {variable}", req.provider),
            aws,
            google,
        })
    }

    /// A counting call (`ai.count`, spec 8.4): it passes a gate of its
    /// own, as providers limit counting calls apart from asks.
    pub(crate) fn counting(mut self) -> Sending {
        self.gate.push_str(" (count)");
        self
    }

    /// Sends it once, through its gate, on a helper thread.
    pub(crate) fn start(&self) -> Pending {
        let (send, done) = mpsc::channel();
        let (url, body, timeout) = (self.url.clone(), self.body.clone(), self.timeout);
        let headers = self.headers.clone();
        let gate = gate::of(&self.gate);
        let aws = self.aws.clone();
        let google = self.google.clone();
        std::thread::spawn(move || {
            // The token first: a call that can't get one never reaches
            // the provider's gate.
            let mut headers = headers;
            if let Some(g) = &google {
                match google::token(&g.0, &g.1, timeout) {
                    Ok(token) => {
                        headers.retain(|(k, _)| !k.eq_ignore_ascii_case("authorization"));
                        headers.push(("authorization".into(), format!("Bearer {token}")));
                    }
                    Err((kind, message)) => {
                        let _ = send.send(Sent::Failed(kind, message));
                        return;
                    }
                }
            }
            gate.enter();
            let headers = match &aws {
                Some(signer) => signed(&url, headers, &body, signer),
                None => headers,
            };
            let shown: Vec<(&str, &str)> = (headers.iter())
                .map(|(k, v)| (k.as_str(), v.as_str()))
                .collect();
            let sent = match http::post(&url, &shown, body.as_bytes(), timeout) {
                Ok((status, headers, body)) => {
                    Sent::Reply(status, headers, String::from_utf8_lossy(&body).into_owned())
                }
                Err(http::Trouble::TimedOut(m)) => Sent::Failed(Kind::TimedOut, m),
                Err(http::Trouble::Network(m)) => Sent::Failed(Kind::Network, m),
                Err(http::Trouble::TooLarge(m)) => Sent::Failed(Kind::Other(0), m),
            };
            // Turned away as rate limited (429): the provider took the
            // others under way, not this one.
            let busy = matches!(sent, Sent::Reply(429, ..));
            // A token the provider refuses is fetched again next time.
            if let (Some(g), Sent::Reply(401, ..)) = (&google, &sent) {
                google::forget(&g.0, &g.1);
            }
            let answered = matches!(sent, Sent::Reply(200..=299, ..));
            gate.leave(busy, answered);
            let _ = send.send(sent);
        });
        Pending { done }
    }
}

/// `headers` with what signing the request to `url` (after any
/// `KAVACH_AI_URL`) with `body` adds, now: the provider's own `host`,
/// `authorization`, `x-amz-date` and `x-amz-security-token` give way.
fn signed(
    url: &str,
    mut headers: Vec<(String, String)>,
    body: &str,
    signer: &Signer,
) -> Vec<(String, String)> {
    // An address `post` can't read: it says why.
    let Ok(target) = http::Target::of(url) else {
        return headers;
    };
    let runtimes = [
        "host",
        "authorization",
        "x-amz-date",
        "x-amz-security-token",
    ];
    headers.retain(|(k, _)| !runtimes.contains(&k.to_ascii_lowercase().as_str()));
    let mut covered = headers.clone();
    covered.push(("host".into(), target.host.to_string()));
    let ms = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_millis() as i64);
    let date = sigv4::amz_date(ms);
    let (keys, scope) = (&signer.keys, &signer.scope);
    let made = sigv4::sign(
        "POST",
        target.path,
        &covered,
        body.as_bytes(),
        keys,
        scope,
        &date,
    );
    headers.extend(made.headers);
    headers
}

/// `url` sent to `to` (`KAVACH_AI_URL`) instead: its path after `to`'s
/// own, at `to`'s scheme, host and port.
pub(crate) fn moved(url: &str, to: &str) -> String {
    let rest = url.split_once("://").map_or(url, |(_, r)| r);
    let path = rest.find('/').map_or("", |i| &rest[i..]);
    format!("{}{path}", to.trim_end_matches('/'))
}
