// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Workload identity federation's other sources and STS's client (spec
//! 8.4, *Google access tokens*): a program's subject token, AWS's signed
//! request, `client_id` and `workforce_pool_user_project`. FAKE files in
//! a folder beside the test binary, variables from a table (never the
//! real environment), and fake servers on this machine.

use super::super::google;
use super::super::google_creds::Credentials;
use super::super::google_subject::{printed_token, token as subject_token};
use super::super::wire::Kind;
use super::*;
use std::path::PathBuf;

const SCOPE: &str = "https://www.googleapis.com/auth/cloud-platform";
const JWT: &str = "urn:ietf:params:oauth:token-type:jwt";

fn folder(name: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let dir = (exe.parent().unwrap()).join(format!("kavach-gfed-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

fn reply(status: &str, body: &str) -> &'static str {
    let text = format!(
        "HTTP/1.1 {status}\r\ncontent-length: {}\r\n\r\n{body}",
        body.len()
    );
    Box::leak(text.into_boxed_str())
}

fn body(request: &str) -> &str {
    &request[request.find("\r\n\r\n").unwrap() + 4..]
}

/// An external account's file with `source` and `more` fields.
fn external(sts: &str, source: &str, more: &str) -> String {
    format!(
        r#"{{"type":"external_account","audience":"//iam.googleapis.com/locations/global/workforcePools/p/providers/x","subject_token_type":"{JWT}","token_url":"{sts}/sts","credential_source":{source}{more}}}"#
    )
}

/// The file read, with the variables `vars` (never the real ones).
fn with(text: &str, vars: &[(&str, &str)]) -> Result<Credentials, String> {
    let read = |n: &str| {
        vars.iter()
            .find(|(k, _)| *k == n)
            .map(|(_, v)| v.to_string())
    };
    Credentials::read(text)
        .map_err(str::to_string)
        .and_then(|c| c.with(&read, "the file"))
}

#[test]
fn a_program_runs_only_when_programs_are_allowed() {
    let file = external(
        "https://sts.googleapis.com",
        r#"{"executable":{"command":"x y"}}"#,
        "",
    );
    let refused = with(&file, &[]).err().unwrap();
    assert_eq!(
        refused,
        "the file runs a program, which needs GOOGLE_EXTERNAL_ACCOUNT_ALLOW_EXECUTABLES set to 1 (spec 8.4)"
    );
    assert!(with(&file, &[("GOOGLE_EXTERNAL_ACCOUNT_ALLOW_EXECUTABLES", "1")]).is_ok());
    let slow = external(
        "https://s",
        r#"{"executable":{"command":"x","timeout_millis":200000}}"#,
        "",
    );
    assert!(matches!(Credentials::read(&slow), Err(m) if m.starts_with("has a timeout_millis")));
    let aws = external(
        "https://s",
        r#"{"environment_id":"aws2","regional_cred_verification_url":"u"}"#,
        "",
    );
    assert_eq!(
        Credentials::read(&aws).err(),
        Some("has an environment_id that is not aws1")
    );
}

#[test]
fn what_a_program_prints_is_read_as_google_says() {
    let ok = |more: &str| {
        format!(
            r#"{{"version":1,"success":true,"token_type":"{JWT}","id_token":"fake.jwt"{more}}}"#
        )
    };
    let now = 1_800_000_000;
    assert_eq!(printed_token(&ok(""), now), Ok("fake.jwt".into()));
    assert_eq!(
        printed_token(&ok(r#","expiration_time":1800000100"#), now),
        Ok("fake.jwt".into())
    );
    let saml = r#"{"version":1,"success":true,"token_type":"urn:ietf:params:oauth:token-type:saml2","saml_response":"fake-saml"}"#;
    assert_eq!(printed_token(saml, now), Ok("fake-saml".into()));
    let bad = |printed: &str| match printed_token(printed, now) {
        Err((Kind::BadKey, m)) => m,
        _ => "not a bad key".into(),
    };
    let fails = "getting a Google access token failed: ";
    assert_eq!(
        bad(&ok(r#","expiration_time":1800000000"#)),
        format!("{fails}the program's token has expired")
    );
    assert_eq!(
        bad(r#"{"version":1,"success":false,"code":"401","message":"Caller not authorized."}"#),
        format!("{fails}the program said 401: Caller not authorized.")
    );
    assert_eq!(
        bad(&ok("").replace(":1,", ":2,")),
        format!("{fails}the program's reply is not version 1")
    );
    assert_eq!(
        bad("not json"),
        format!("{fails}the program printed no JSON")
    );
}

#[test]
fn a_programs_exit_and_output_are_read() {
    let dir = folder("program");
    let printed = dir.join("printed.json");
    let reply = format!(
        r#"{{"version":1,"success":true,"token_type":"{JWT}","id_token":"fake.from.program"}}"#
    );
    std::fs::write(&printed, reply).unwrap();
    let path = printed.to_string_lossy().replace('\\', "/");
    let (show, fail) = if cfg!(windows) {
        (
            format!("cmd /C type {}", path.replace('/', "\\\\")),
            "cmd /C exit 3",
        )
    } else {
        (format!("cat {path}"), "false")
    };
    let run = |command: &str| {
        let source = format!(r#"{{"executable":{{"command":"{command}"}}}}"#);
        let file = external("https://s", &source, "");
        let c = with(&file, &[("GOOGLE_EXTERNAL_ACCOUNT_ALLOW_EXECUTABLES", "1")]).unwrap();
        match c.source {
            super::super::google_creds::Source::External(e) => {
                subject_token(&e, Duration::from_secs(5))
            }
            _ => panic!("not an external account"),
        }
    };
    assert_eq!(run(&show), Ok("fake.from.program".into()));
    let code = if cfg!(windows) { 3 } else { 1 };
    let failed = run(fail).err().unwrap();
    assert_eq!(failed.0, Kind::BadKey);
    assert!(
        failed
            .1
            .ends_with(&format!("the program stopped with exit code {code}")),
        "{}",
        failed.1
    );
}

#[test]
fn sts_is_told_the_client_or_the_workforce_pools_project() {
    let subject = folder("client").join("subject.txt");
    std::fs::write(&subject, "fake.subject").unwrap();
    let source = format!(r#"{{"file":{:?}}}"#, subject.to_string_lossy());
    let token_reply = reply("200 OK", r#"{"access_token":"sts.fake","expires_in":3600}"#);
    let (url, server) = fake_server(vec![token_reply, token_reply]);
    let project = r#","workforce_pool_user_project":"shop-123""#;
    let client = format!(r#"{project},"client_id":"fake-client","client_secret":"fake-secret""#);
    let wait = Duration::from_secs(5);
    let only_project = Credentials::read(&external(&url, &source, project))
        .ok()
        .unwrap();
    assert_eq!(
        google::token(&only_project, SCOPE, wait).ok().unwrap(),
        "sts.fake"
    );
    let with_client = Credentials::read(&external(&url, &source, &client))
        .ok()
        .unwrap();
    assert_eq!(
        google::token(&with_client, SCOPE, wait).ok().unwrap(),
        "sts.fake"
    );
    let sent = server.join().unwrap();
    // The project, without a client: `options={"userProject":"shop-123"}`.
    assert!(
        body(&sent[0]).ends_with("&options=%7B%22userProject%22%3A%22shop-123%22%7D"),
        "{}",
        sent[0]
    );
    assert!(!sent[0].contains("authorization:"), "{}", sent[0]);
    // A client: Basic, and no options.
    let basic = kavach_runtime_core::base64::encode(b"fake-client:fake-secret", false, true);
    assert!(
        sent[1].contains(&format!("\r\nauthorization: Basic {basic}\r\n")),
        "{}",
        sent[1]
    );
    assert!(!body(&sent[1]).contains("options"), "{}", sent[1]);
}

/// The JSON the subject token of an AWS source holds, decoded.
fn decoded(form: &str) -> String {
    let once = |s: &str| {
        let b = s.as_bytes();
        let mut out = Vec::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'%' {
                out.push(u8::from_str_radix(&s[i + 1..i + 3], 16).unwrap());
                i += 3;
            } else {
                out.push(b[i]);
                i += 1;
            }
        }
        String::from_utf8(out).unwrap()
    };
    let subject = form
        .split('&')
        .find_map(|p| p.strip_prefix("subject_token="))
        .unwrap();
    once(&once(subject))
}

#[test]
fn an_aws_subject_token_is_a_signed_request_from_the_metadata_server() {
    let role = r#"{"Code":"Success","AccessKeyId":"FAKEROLEKEY","SecretAccessKey":"fake-role-secret","Token":"fake-role-token"}"#;
    let (meta, metadata) = fake_server(vec![
        reply("200 OK", "fake-session"),
        reply("200 OK", "eu-west-1b"),
        reply("200 OK", "fake-role\n"),
        reply("200 OK", role),
    ]);
    let (sts, server) = fake_server(vec![reply(
        "200 OK",
        r#"{"access_token":"sts.aws","expires_in":3600}"#,
    )]);
    let source = format!(
        r#"{{"environment_id":"aws1","region_url":"{meta}/zone","url":"{meta}/creds/","imdsv2_session_token_url":"{meta}/api/token","regional_cred_verification_url":"https://sts.{{region}}.amazonaws.com?Action=GetCallerIdentity&Version=2011-06-15"}}"#
    );
    let file =
        external(&sts, &source, "").replace(JWT, "urn:ietf:params:aws:token-type:aws4_request");
    let c = with(&file, &[]).unwrap();
    assert_eq!(
        google::token(&c, SCOPE, Duration::from_secs(5))
            .ok()
            .unwrap(),
        "sts.aws"
    );
    let asked = metadata.join().unwrap();
    assert!(
        asked[0].starts_with("PUT /api/token HTTP/1.1\r\n"),
        "{}",
        asked[0]
    );
    assert!(asked[0].contains("x-aws-ec2-metadata-token-ttl-seconds: 300\r\n"));
    assert!(
        asked[1].starts_with("GET /zone HTTP/1.1\r\n")
            && asked[1].contains("x-aws-ec2-metadata-token: fake-session\r\n")
    );
    assert!(
        asked[3].starts_with("GET /creds/fake-role HTTP/1.1\r\n"),
        "{}",
        asked[3]
    );
    let sent = server.join().unwrap();
    let json = decoded(body(&sent[0]));
    assert!(json.starts_with(r#"{"headers":[{"key":"host","value":"sts.eu-west-1.amazonaws.com"},{"key":"x-goog-cloud-target-resource","value":"//iam.googleapis.com/locations/global/workforcePools/p/providers/x"},{"key":"x-amz-date","value":""#), "{json}");
    assert!(
        json.contains(r#"{"key":"x-amz-security-token","value":"fake-role-token"}"#),
        "{json}"
    );
    assert!(
        json.contains(
            r#"{"key":"Authorization","value":"AWS4-HMAC-SHA256 Credential=FAKEROLEKEY/"#
        ),
        "{json}"
    );
    assert!(json.contains("/eu-west-1/sts/aws4_request, SignedHeaders=host;x-amz-date;x-amz-security-token;x-goog-cloud-target-resource, Signature="), "{json}");
    assert!(json.ends_with(r#""method":"POST","url":"https://sts.eu-west-1.amazonaws.com?Action=GetCallerIdentity&Version=2011-06-15"}"#), "{json}");
    assert!(!json.contains("fake-role-secret"));
}

#[test]
fn an_aws_subject_token_uses_awss_variables_first() {
    let (sts, server) = fake_server(vec![reply(
        "200 OK",
        r#"{"access_token":"sts.env","expires_in":3600}"#,
    )]);
    // Addresses that are never asked: the variables have it all.
    let source = r#"{"environment_id":"aws1","region_url":"http://127.0.0.1:0/zone","url":"http://127.0.0.1:0/creds","imdsv2_session_token_url":"http://127.0.0.1:0/token","regional_cred_verification_url":"https://sts.{region}.amazonaws.com?Action=GetCallerIdentity&Version=2011-06-15"}"#;
    let vars = [
        ("AWS_DEFAULT_REGION", "ap-south-1"),
        ("AWS_ACCESS_KEY_ID", "FAKEENVKEY"),
        ("AWS_SECRET_ACCESS_KEY", "fake-env-secret"),
    ];
    let c = with(&external(&sts, source, ""), &vars).unwrap();
    assert_eq!(
        google::token(&c, SCOPE, Duration::from_secs(5))
            .ok()
            .unwrap(),
        "sts.env"
    );
    let json = decoded(body(&server.join().unwrap()[0]));
    assert!(json.contains("Credential=FAKEENVKEY/"), "{json}");
    assert!(json.contains("sts.ap-south-1.amazonaws.com"), "{json}");
    assert!(!json.contains("x-amz-security-token"), "{json}");
}
