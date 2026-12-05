// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where Google credentials are found, and the kinds other than a
//! service account's key (spec 8.4, *Google access tokens*): FAKE files
//! in a test folder, variables from a table (never the real
//! environment), and fake servers on this machine. No real account,
//! gcloud file or metadata server is used.

use super::super::google;
use super::super::google_creds::{self, Credentials, Source};
use super::super::wire::{Failure, Kind};
use super::fake_google_key::key_file;
use super::*;
use std::path::PathBuf;

const SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";

/// A metadata server that can't be there: port 0 is never connected to.
const NOWHERE: &str = "127.0.0.1:0";

/// A test folder of its own.
fn folder(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("kavach-gsrc-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The kind of credentials `find` gave, and the gate's variable.
fn found(vars: &[(&str, String)], named: Option<&str>) -> Result<(&'static str, String), Failure> {
    let get = |n: &str| vars.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone());
    let (c, variable) = google_creds::find(named, get)?;
    let kind = match c.source {
        Source::Service(_) => "service",
        Source::User { .. } => "user",
        Source::External(_) => "external",
        Source::Impersonated { .. } => "impersonated",
        Source::Metadata(_) => "metadata",
    };
    Ok((kind, variable))
}

/// A user's credentials, as `gcloud auth application-default login`
/// writes them, with the token server `token_uri`.
fn user(token_uri: &str) -> String {
    format!(
        r#"{{"type":"authorized_user","client_id":"fake-id.apps","client_secret":"fake-secret","refresh_token":"1//fake/refresh","token_uri":"{token_uri}"}}"#
    )
}

/// A server's reply: `status` and a JSON `body`.
fn reply(status: &str, body: &str) -> &'static str {
    let text = format!(
        "HTTP/1.1 {status}\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    Box::leak(text.into_boxed_str())
}

fn token_reply(token: &str) -> &'static str {
    reply(
        "200 OK",
        &format!(r#"{{"access_token":"{token}","expires_in":3599}}"#),
    )
}

fn body(request: &str) -> &str {
    &request[request.find("\r\n\r\n").unwrap() + 4..]
}

fn credentials(text: &str) -> Credentials {
    Credentials::read(text).ok().unwrap()
}

#[test]
fn credentials_are_found_in_googles_order() {
    let dir = folder("order");
    let key = dir.join("key.json");
    std::fs::write(&key, key_file("https://oauth2.googleapis.com/token")).unwrap();
    let gcloud = dir.join("gcloud");
    std::fs::create_dir_all(&gcloud).unwrap();
    let adc = gcloud.join("application_default_credentials.json");
    std::fs::write(&adc, user("https://oauth2.googleapis.com/token")).unwrap();
    let empty = folder("order-empty");
    let path = |p: &PathBuf| p.to_string_lossy().into_owned();
    let var = google_creds::VARIABLE;
    let mut vars = vec![
        ("CLOUDSDK_CONFIG", path(&gcloud)),
        ("GCE_METADATA_HOST", NOWHERE.to_string()),
        (var, path(&key)),
    ];
    // The variable's file comes first.
    assert_eq!(found(&vars, None), Ok(("service", var.to_string())));
    // Empty text is not set: gcloud's file is next.
    vars[2].1 = " ".into();
    assert_eq!(found(&vars, None), Ok(("user", var.to_string())));
    // A model's own variable: its file, and nothing else.
    vars.push(("SHOP_GOOGLE_KEY", path(&key)));
    let shop = Some("SHOP_GOOGLE_KEY");
    assert_eq!(
        found(&vars, shop),
        Ok(("service", "SHOP_GOOGLE_KEY".into()))
    );
    vars.pop();
    assert_eq!(
        found(&vars, shop),
        Err(Failure::NoKey("SHOP_GOOGLE_KEY".into()))
    );
    // No file, and no metadata server: no key.
    vars[0].1 = path(&empty);
    assert_eq!(found(&vars, None), Err(Failure::NoKey(var.into())));
    // A gcloud file that can't be used says so, without its path.
    std::fs::write(&adc, "not json").unwrap();
    vars[0].1 = path(&gcloud);
    assert_eq!(
        found(&vars, None),
        Err(Failure::BadKey(
            "gcloud's default credentials file is not JSON (spec 8.4)".into()
        ))
    );
}

#[test]
fn gcloud_writes_its_file_where_its_tool_does() {
    let at = |vars: &[(&str, &str)]| {
        let read = |n: &str| {
            vars.iter()
                .find(|(k, _)| *k == n)
                .map(|(_, v)| v.to_string())
        };
        google_creds::gcloud_file(&read)
    };
    let file = "application_default_credentials.json";
    let with = at(&[("CLOUDSDK_CONFIG", "cfg"), ("HOME", "h"), ("APPDATA", "a")]);
    assert_eq!(with, Some(PathBuf::from("cfg").join(file)));
    let usual = at(&[("HOME", "h"), ("APPDATA", "a")]);
    let want = match cfg!(windows) {
        true => PathBuf::from("a").join("gcloud"),
        false => PathBuf::from("h").join(".config").join("gcloud"),
    };
    assert_eq!(usual, Some(want.join(file)));
    assert_eq!(at(&[]), None);
}

#[test]
fn the_metadata_server_is_asked_once_whether_it_is_there() {
    let flavored = "HTTP/1.1 200 OK\r\nmetadata-flavor: Google\r\ncontent-length: 0\r\n\r\n";
    let (url, server) = fake_server(vec![flavored]);
    let host = url.strip_prefix("http://").unwrap().to_string();
    let vars = [
        (
            "CLOUDSDK_CONFIG",
            folder("meta").to_string_lossy().into_owned(),
        ),
        ("GCE_METADATA_HOST", host),
    ];
    for _ in 0..2 {
        let var = google_creds::VARIABLE.to_string();
        assert_eq!(found(&vars, None), Ok(("metadata", var)));
    }
    let sent = server.join().unwrap();
    assert_eq!(sent.len(), 1);
    assert!(sent[0].starts_with("GET / HTTP/1.1\r\n"), "{}", sent[0]);
    assert!(sent[0].contains("metadata-flavor: Google\r\n"));
}

#[test]
fn a_server_that_is_not_googles_is_no_metadata_server() {
    let plain = "HTTP/1.1 200 OK\r\ncontent-length: 0\r\n\r\n";
    let (url, server) = fake_server(vec![plain]);
    let wait = Duration::from_secs(5);
    assert!(!google_creds::answers(
        url.strip_prefix("http://").unwrap(),
        wait
    ));
    server.join().unwrap();
    for host in [NOWHERE, "a/b", "a b"] {
        assert!(!google_creds::answers(host, wait), "{host}");
    }
}

#[test]
fn the_kinds_of_file_are_read_and_bad_ones_say_why() {
    let sts = r#""audience":"//iam.googleapis.com/pool","subject_token_type":"urn:ietf:params:oauth:token-type:jwt""#;
    let external = |source: &str, more: &str| {
        format!(r#"{{"type":"external_account",{sts},"credential_source":{source}{more}}}"#)
    };
    let imp = r#","service_account_impersonation_url":"https://iamcredentials.googleapis.com/x""#;
    let source_of = |c: Credentials| match c.source {
        Source::User { .. } => "user",
        Source::External(_) => "external",
        Source::Impersonated { .. } => "impersonated",
        _ => "other",
    };
    let cases: Vec<(String, Result<&str, &str>)> = vec![
        (user(""), Ok("user")),
        (
            user("").replace("refresh_token", "x"),
            Err("has no refresh_token"),
        ),
        (
            user("http://example.com/t"),
            Err("has a token server that is not https://"),
        ),
        (external(r#"{"file":"t"}"#, ""), Ok("external")),
        (
            external(
                r#"{"url":"http://169.254.169.254/t","headers":{"Metadata":"True"}}"#,
                imp,
            ),
            Ok("impersonated"),
        ),
        (
            external(r#"{"file":"t","format":{"type":"json"}}"#, ""),
            Err("has a json format with no"),
        ),
        (
            external(r#"{"environment_id":"aws1"}"#, ""),
            Err("has an AWS credential_source"),
        ),
        (
            external(r#"{"executable":{"command":"x"}}"#, ""),
            Err("has an executable credential_source"),
        ),
        (
            external(r#"{}"#, ""),
            Err("has a credential_source with no file"),
        ),
        (
            external(r#"{"file":"t"}"#, &imp.replace("https", "http")),
            Err("has a token server that is not"),
        ),
        (
            format!(
                r#"{{"type":"impersonated_service_account","source_credentials":{}{imp}}}"#,
                user("")
            ),
            Ok("impersonated"),
        ),
        (
            format!(
                r#"{{"type":"impersonated_service_account","source_credentials":{}}}"#,
                user("")
            ),
            Err("has no service_account_impersonation_url"),
        ),
    ];
    for (text, want) in cases {
        let got = Credentials::read(&text).map(source_of);
        match want {
            Ok(kind) => assert_eq!(got, Ok(kind), "{text}"),
            Err(why) => assert!(matches!(got, Err(m) if m.starts_with(why)), "{text}"),
        }
    }
}

#[test]
fn a_users_refresh_token_is_posted_and_a_forgotten_token_fetched_again() {
    let (url, server) = fake_server(vec![token_reply("ya29.u1"), token_reply("ya29.u2")]);
    let c = credentials(&user(&format!("{url}/token")));
    let wait = Duration::from_secs(5);
    assert_eq!(google::token(&c, SCOPE, wait).ok().unwrap(), "ya29.u1");
    assert_eq!(google::token(&c, SCOPE, wait).ok().unwrap(), "ya29.u1");
    google::forget(&c, SCOPE);
    assert_eq!(google::token(&c, SCOPE, wait).ok().unwrap(), "ya29.u2");
    let sent = server.join().unwrap();
    assert_eq!(sent.len(), 2);
    assert!(sent[0].starts_with("POST /token HTTP/1.1\r\n"));
    assert_eq!(
        body(&sent[0]),
        "grant_type=refresh_token&client_id=fake-id.apps&client_secret=fake-secret&refresh_token=1%2F%2Ffake%2Frefresh"
    );
}

#[test]
fn an_external_accounts_subject_token_is_exchanged_then_impersonated() {
    let subject = folder("subject").join("token.json");
    std::fs::write(&subject, r#"{"id_token":"fake.subject.jwt"}"#).unwrap();
    let impersonated = reply(
        "200 OK",
        r#"{"accessToken":"ya29.imp","expireTime":"2026-12-05T10:00:00Z"}"#,
    );
    let (url, server) = fake_server(vec![token_reply("sts.fake"), impersonated]);
    let file = format!(
        r#"{{"type":"external_account","audience":"//iam.googleapis.com/pool","subject_token_type":"urn:ietf:params:oauth:token-type:jwt","token_url":"{url}/sts","service_account_impersonation_url":"{url}/imp","credential_source":{{"file":{:?},"format":{{"type":"json","subject_token_field_name":"id_token"}}}}}}"#,
        subject.to_string_lossy()
    );
    let c = credentials(&file);
    let scope = "https://www.googleapis.com/auth/a https://www.googleapis.com/auth/b";
    let wait = Duration::from_secs(5);
    assert_eq!(google::token(&c, scope, wait).ok().unwrap(), "ya29.imp");
    let sent = server.join().unwrap();
    assert!(sent[0].starts_with("POST /sts HTTP/1.1\r\n"), "{}", sent[0]);
    assert_eq!(
        body(&sent[0]),
        "grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Atoken-exchange&audience=%2F%2Fiam.googleapis.com%2Fpool&scope=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fcloud-platform&requested_token_type=urn%3Aietf%3Aparams%3Aoauth%3Atoken-type%3Aaccess_token&subject_token=fake.subject.jwt&subject_token_type=urn%3Aietf%3Aparams%3Aoauth%3Atoken-type%3Ajwt"
    );
    assert!(sent[1].starts_with("POST /imp HTTP/1.1\r\n"), "{}", sent[1]);
    assert!(sent[1].contains("authorization: Bearer sts.fake\r\n"));
    assert_eq!(
        body(&sent[1]),
        r#"{"scope":["https://www.googleapis.com/auth/a","https://www.googleapis.com/auth/b"],"lifetime":"3600s"}"#
    );
}

#[test]
fn a_subject_token_from_an_address_is_asked_with_its_headers() {
    let subject = reply("200 OK", "fake-subject\n");
    let (url, server) = fake_server(vec![subject, token_reply("sts.direct")]);
    let file = format!(
        r#"{{"type":"external_account","audience":"aud","subject_token_type":"t","token_url":"{url}/sts","credential_source":{{"url":"{url}/subject","headers":{{"Metadata":"True","bad\r\nx":"y"}}}}}}"#
    );
    let c = credentials(&file);
    let wait = Duration::from_secs(5);
    assert_eq!(google::token(&c, SCOPE, wait).ok().unwrap(), "sts.direct");
    let sent = server.join().unwrap();
    assert!(
        sent[0].starts_with("GET /subject HTTP/1.1\r\n"),
        "{}",
        sent[0]
    );
    assert!(sent[0].contains("\r\nMetadata: True\r\n"));
    assert!(!sent[0].contains("bad"));
    assert!(body(&sent[1]).contains("&subject_token=fake-subject&"));
}

#[test]
fn the_metadata_servers_token_is_asked_for_with_its_header() {
    let (url, server) = fake_server(vec![token_reply("ya29.meta")]);
    let c = Credentials::metadata(url.strip_prefix("http://").unwrap().to_string());
    let wait = Duration::from_secs(5);
    let scope = "https://www.googleapis.com/auth/x https://www.googleapis.com/auth/y";
    assert_eq!(google::token(&c, scope, wait).ok().unwrap(), "ya29.meta");
    let sent = server.join().unwrap();
    assert!(
        sent[0].starts_with("GET /computeMetadata/v1/instance/service-accounts/default/token?scopes=https%3A%2F%2Fwww.googleapis.com%2Fauth%2Fx%2Chttps%3A%2F%2Fwww.googleapis.com%2Fauth%2Fy HTTP/1.1\r\n"),
        "{}",
        sent[0]
    );
    assert!(sent[0].contains("metadata-flavor: Google\r\n"));
}

#[test]
fn an_impersonation_refused_gives_googles_message_only() {
    let refused = reply(
        "403 Forbidden",
        r#"{"error":{"code":403,"message":"Permission denied.","status":"PERMISSION_DENIED"}}"#,
    );
    let (url, server) = fake_server(vec![token_reply("ya29.first"), refused]);
    let file = format!(
        r#"{{"type":"impersonated_service_account","service_account_impersonation_url":"{url}/imp","source_credentials":{}}}"#,
        user(&format!("{url}/token"))
    );
    let c = credentials(&file);
    let Err((kind, message)) = google::token(&c, SCOPE, Duration::from_secs(5)) else {
        panic!("a refused impersonation gave a token");
    };
    server.join().unwrap();
    assert_eq!(kind, Kind::BadKey);
    assert_eq!(
        message,
        "getting a Google access token failed: the token server said 403: Permission denied."
    );
}
