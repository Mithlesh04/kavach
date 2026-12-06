// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Where AWS credentials are found (spec 8.4, *Signing AWS requests*):
//! the variables, then a profile in AWS's shared files. FAKE files in a
//! folder beside the test binary, and variables from a table (never the
//! real environment), so no real AWS file is read.

use super::super::aws_creds::{find, section};
use super::super::wire::Failure;
use std::path::PathBuf;

/// A test folder of its own, in the build folder.
fn folder(name: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap();
    let dir = (exe.parent().unwrap()).join(format!("kavach-aws-{}-{name}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

/// The key id, secret, token and gate name `find` gave, or its failure.
fn found(vars: &[(&str, String)]) -> Result<(String, String, Option<String>, String), Failure> {
    let get = |n: &str| vars.iter().find(|(k, _)| *k == n).map(|(_, v)| v.clone());
    let (keys, gate) = find(get)?;
    Ok((keys.id, keys.secret, keys.token, gate))
}

const CREDENTIALS: &str = "# a comment
[default]
aws_access_key_id = FAKEDEFAULT
aws_secret_access_key = fake-default-secret

[dev]
AWS_Access_Key_ID=FAKEDEV
; another comment
aws_secret_access_key = fake-dev-secret
s3 =
  aws_session_token = not-this-one
";

const CONFIG: &str = "[default]
region = us-east-1

[profile dev]
aws_session_token = fake-dev-token
aws_secret_access_key = loses-to-the-credentials-file

[profile cfg]
aws_access_key_id = FAKECFG
aws_secret_access_key = fake-cfg-secret

[profile role]
role_arn = arn:aws:iam::123456789012:role/fake
source_profile = default

[profile half]
aws_access_key_id = FAKEHALF
";

#[test]
fn a_section_has_its_settings_with_names_in_lowercase() {
    let dev = section(CREDENTIALS, "dev").unwrap();
    assert_eq!(
        dev,
        vec![
            ("aws_access_key_id".into(), "FAKEDEV".into()),
            ("aws_secret_access_key".into(), "fake-dev-secret".into()),
            ("s3".into(), String::new()),
        ]
    );
    assert!(section(CONFIG, "profile role").is_some());
    assert!(section(CONFIG, "role").is_none());
    assert!(section("[  profile   spaced  ]\na = b", "profile spaced").is_some());
}

#[test]
fn profiles_come_after_the_variables() {
    let dir = folder("profiles");
    let (credentials, config) = (dir.join("credentials"), dir.join("config"));
    std::fs::write(&credentials, CREDENTIALS).unwrap();
    std::fs::write(&config, CONFIG).unwrap();
    let path = |p: &PathBuf| p.to_string_lossy().into_owned();
    let files = vec![
        ("AWS_SHARED_CREDENTIALS_FILE", path(&credentials)),
        ("AWS_CONFIG_FILE", path(&config)),
    ];
    let with = |more: &[(&'static str, &str)]| {
        let mut vars = files.clone();
        vars.extend(more.iter().map(|(k, v)| (*k, v.to_string())));
        found(&vars)
    };
    let keys = |id: &str, secret: &str, token: Option<&str>, gate: &str| {
        Ok((
            id.into(),
            secret.into(),
            token.map(String::from),
            gate.into(),
        ))
    };
    // The variables win over every file.
    let vars = [
        ("AWS_ACCESS_KEY_ID", "FAKEVAR"),
        ("AWS_SECRET_ACCESS_KEY", "s"),
    ];
    assert_eq!(with(&vars), keys("FAKEVAR", "s", None, "AWS_ACCESS_KEY_ID"));
    // A key id without its secret is not taken from a file.
    let only_id = [("AWS_ACCESS_KEY_ID", "FAKEVAR")];
    assert_eq!(
        with(&only_id),
        Err(Failure::NoKey("AWS_SECRET_ACCESS_KEY".into()))
    );
    // Else the default profile.
    let default = keys(
        "FAKEDEFAULT",
        "fake-default-secret",
        None,
        "AWS profile default",
    );
    assert_eq!(with(&[]), default);
    assert_eq!(with(&[("AWS_PROFILE", " ")]), default);
    // A named profile: the credentials file's setting wins over the
    // config file's; a nested setting is not the profile's.
    let dev = keys(
        "FAKEDEV",
        "fake-dev-secret",
        Some("fake-dev-token"),
        "AWS profile dev",
    );
    assert_eq!(with(&[("AWS_PROFILE", "dev")]), dev);
    // Only in the config file, as `[profile name]`.
    let cfg = keys("FAKECFG", "fake-cfg-secret", None, "AWS profile cfg");
    assert_eq!(with(&[("AWS_PROFILE", "cfg")]), cfg);
}

#[test]
fn a_profile_that_cant_be_used_is_a_bad_key() {
    let dir = folder("bad");
    let config = dir.join("config");
    std::fs::write(&config, CONFIG).unwrap();
    let config = config.to_string_lossy().into_owned();
    let nowhere = dir.join("no-such-file").to_string_lossy().into_owned();
    let with = |profile: Option<&str>| {
        let mut vars = vec![
            ("AWS_SHARED_CREDENTIALS_FILE", nowhere.clone()),
            ("AWS_CONFIG_FILE", config.clone()),
        ];
        vars.extend(profile.map(|p| ("AWS_PROFILE", p.to_string())));
        match found(&vars) {
            Err(Failure::BadKey(m)) => m,
            _ => "not a bad key".into(),
        }
    };
    assert_eq!(
        with(Some("missing")),
        "the AWS profile \"missing\" that AWS_PROFILE names is in neither AWS file (spec 8.4)"
    );
    assert_eq!(
        with(Some("role")),
        "the AWS profile \"role\" uses role_arn, which Kavach doesn't read yet (spec 8.4)"
    );
    assert_eq!(
        with(Some("half")),
        "the AWS profile \"half\" has no aws_secret_access_key (spec 8.4)"
    );
    // No message has a file's path.
    assert!(!with(Some("missing")).contains(&config));
}

#[test]
fn no_variables_and_no_profile_is_no_key() {
    let dir = folder("none");
    let nowhere = |f: &str| dir.join(f).to_string_lossy().into_owned();
    let missing = Err(Failure::NoKey("AWS_ACCESS_KEY_ID".into()));
    // Neither file there.
    let vars = [
        ("AWS_SHARED_CREDENTIALS_FILE", nowhere("credentials")),
        ("AWS_CONFIG_FILE", nowhere("config")),
    ];
    assert_eq!(found(&vars), missing);
    // The files in the home folder, with no default profile in them.
    let aws = dir.join(".aws");
    std::fs::create_dir_all(&aws).unwrap();
    std::fs::write(aws.join("config"), "[default]\nregion = eu-west-1\n").unwrap();
    let home = dir.to_string_lossy().into_owned();
    assert_eq!(found(&[("HOME", home.clone())]), missing);
    assert_eq!(found(&[("USERPROFILE", home.clone())]), missing);
    // The home folder's credentials file is read when no variable names one.
    std::fs::write(aws.join("credentials"), CREDENTIALS).unwrap();
    assert!(matches!(found(&[("HOME", home)]), Ok((id, ..)) if id == "FAKEDEFAULT"));
}
