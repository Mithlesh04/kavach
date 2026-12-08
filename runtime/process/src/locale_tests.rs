// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! How `TZ`, `/etc/localtime`, `/etc/timezone` and the locale variables
//! are read into a zone, languages and a region (spec 14.4, 14.30), with
//! the variables given, so no test reads or changes the machine's own.

use super::{
    first_known, from_link, from_timezone_file, from_tz, languages_from, region_from, region_of,
    split_names, tag,
};

/// Variables, by name, as a test gives them.
type Vars = &'static [(&'static str, &'static str)];

/// Variables `pairs` as `std::env::var` would give them.
fn vars(pairs: &[(&str, &str)]) -> impl Fn(&str) -> Option<String> {
    let pairs: Vec<(String, String)> = (pairs.iter())
        .map(|(n, v)| (n.to_string(), v.to_string()))
        .collect();
    move |name: &str| {
        pairs
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    }
}

#[test]
fn tz_names_a_zone_or_a_file_in_zoneinfo() {
    let cases = [
        ("Asia/Kolkata", Some("Asia/Kolkata")),
        (":Europe/Berlin", Some("Europe/Berlin")),
        (
            "/usr/share/zoneinfo/America/New_York",
            Some("America/New_York"),
        ),
        (":/usr/share/zoneinfo/UTC", Some("UTC")),
        ("EST5EDT", Some("EST5EDT")),
        ("", None),
        (":", None),
        ("/etc/my-zone", None),
        ("./zone", None),
    ];
    for (tz, want) in cases {
        assert_eq!(from_tz(tz).as_deref(), want, "TZ={tz:?}");
    }
}

#[test]
fn localtime_links_into_a_zoneinfo_folder() {
    let cases = [
        ("/usr/share/zoneinfo/Europe/Berlin", Some("Europe/Berlin")),
        ("../usr/share/zoneinfo/Asia/Tokyo", Some("Asia/Tokyo")),
        // macOS.
        (
            "/var/db/timezone/zoneinfo/America/Sao_Paulo",
            Some("America/Sao_Paulo"),
        ),
        (
            "/usr/share/zoneinfo/posix/Asia/Kolkata",
            Some("Asia/Kolkata"),
        ),
        ("/usr/share/zoneinfo/right/UTC", Some("UTC")),
        ("/usr/share/zoneinfo/", None),
        ("/etc/zone-copy", None),
    ];
    for (target, want) in cases {
        assert_eq!(from_link(target).as_deref(), want, "{target}");
    }
}

#[test]
fn etc_timezone_is_its_first_line() {
    assert_eq!(
        from_timezone_file("Europe/Paris\n").as_deref(),
        Some("Europe/Paris")
    );
    assert_eq!(
        from_timezone_file("# set by the installer\n\n  Asia/Kolkata  \n").as_deref(),
        Some("Asia/Kolkata")
    );
    assert_eq!(from_timezone_file(""), None);
    assert_eq!(from_timezone_file("\n# none\n"), None);
}

#[test]
fn the_first_known_zone_wins_and_utc_is_the_last() {
    let known = |n: &str| n != "Mars/Olympus" && n != "IST-5:30";
    let names = |ns: &[&str]| ns.iter().map(|n| n.to_string()).collect::<Vec<_>>();
    assert_eq!(
        first_known(&names(&["Mars/Olympus", "Asia/Kolkata"]), known),
        "Asia/Kolkata"
    );
    assert_eq!(
        first_known(&names(&["Europe/Berlin", "Asia/Kolkata"]), known),
        "Europe/Berlin"
    );
    assert_eq!(first_known(&names(&["IST-5:30"]), known), "UTC");
    assert_eq!(first_known(&[], known), "UTC");
}

#[test]
fn a_posix_locale_is_a_bcp_47_tag() {
    let cases = [
        ("en_US.UTF-8", Some("en-US")),
        ("de_DE@euro", Some("de-DE")),
        ("pt_BR", Some("pt-BR")),
        ("hi_IN.utf8", Some("hi-IN")),
        ("fil_PH", Some("fil-PH")),
        ("es_419.UTF-8", Some("es-419")),
        ("DE_de", Some("de-DE")),
        ("fr", Some("fr")),
        ("sr_RS@latin", Some("sr-RS")),
        ("en_XYZ", Some("en")),
        ("C", None),
        ("C.UTF-8", None),
        ("POSIX", None),
        ("", None),
        ("e1_US", None),
    ];
    for (locale, want) in cases {
        assert_eq!(tag(locale).as_deref(), want, "{locale:?}");
    }
}

#[test]
fn languages_come_from_language_then_the_locale() {
    let cases: [(Vars, &[&str]); 8] = [
        (&[("LANG", "en_IN.UTF-8")], &["en-IN"]),
        (
            &[("LANG", "en_US.UTF-8"), ("LC_MESSAGES", "de_DE.UTF-8")],
            &["de-DE"],
        ),
        (
            &[("LC_ALL", "fr_FR.UTF-8"), ("LC_MESSAGES", "de_DE.UTF-8")],
            &["fr-FR"],
        ),
        (
            &[("LANGUAGE", "hi_IN:en_GB:en"), ("LANG", "en_GB.UTF-8")],
            &["hi-IN", "en-GB", "en"],
        ),
        // `LANGUAGE` counts only with a language's locale (GNU gettext).
        (&[("LANGUAGE", "de"), ("LANG", "C.UTF-8")], &[]),
        (&[("LANGUAGE", "de")], &[]),
        // An empty variable is not set.
        (&[("LC_ALL", ""), ("LANG", "ja_JP.UTF-8")], &["ja-JP"]),
        (&[], &[]),
    ];
    for (given, want) in cases {
        assert_eq!(languages_from(vars(given)), want, "{given:?}");
    }
}

#[test]
fn the_region_follows_the_formats_then_the_languages() {
    let cases: [(Vars, &str); 7] = [
        (&[("LANG", "en_IN.UTF-8")], "IN"),
        // English shown, German dates (a desktop's "Formats").
        (&[("LANG", "en_US.UTF-8"), ("LC_TIME", "de_DE.UTF-8")], "DE"),
        (
            &[("LC_ALL", "pt_BR.UTF-8"), ("LC_TIME", "de_DE.UTF-8")],
            "BR",
        ),
        (&[("LANG", "es_419.UTF-8")], "419"),
        (&[("LANGUAGE", "fr_CA:fr"), ("LANG", "fr.UTF-8")], "CA"),
        (&[("LANG", "C.UTF-8")], ""),
        (&[], ""),
    ];
    for (given, want) in cases {
        assert_eq!(region_from(vars(given)), want, "{given:?}");
    }
}

#[test]
fn a_tags_region_is_two_letters_or_three_digits() {
    let cases = [
        ("en-US", Some("US")),
        ("zh-Hans-CN", Some("CN")),
        ("es-419", Some("419")),
        ("sr-Latn-RS", Some("RS")),
        ("de", None),
        ("zh-Hant", None),
        ("", None),
    ];
    for (t, want) in cases {
        assert_eq!(region_of(t).as_deref(), want, "{t}");
    }
}

#[test]
fn windows_lists_end_each_name_with_a_zero() {
    let units: Vec<u16> = "en-US\0hi-IN\0\0".encode_utf16().collect();
    assert_eq!(split_names(&units), ["en-US", "hi-IN"]);
    let one: Vec<u16> = "en-IN\0".encode_utf16().collect();
    assert_eq!(split_names(&one), ["en-IN"]);
    assert!(split_names(&[0, 0]).is_empty());
}

/// On this machine, whatever it is set to: a zone the database has, and
/// well-formed tags and region. The values are only read, never printed.
#[test]
fn the_machines_own_values_are_well_formed() {
    let zone = super::zone();
    assert!(
        kavach_runtime_core::zones::offset_seconds(&zone, 0).is_some(),
        "the zone is not one the database has"
    );
    for t in super::languages() {
        assert!(
            t.chars().all(|c| c.is_ascii_alphanumeric() || c == '-'),
            "a language is not a tag"
        );
    }
    let region = super::region();
    assert!(
        region.is_empty() || region_of(&format!("und-{region}")).is_some(),
        "the region is not a region"
    );
}
