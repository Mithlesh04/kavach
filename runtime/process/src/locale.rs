// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The machine's time zone, and the person's languages and region:
//! `time.local_zone()` (spec 14.4) and `app.languages()` and
//! `app.region()` (spec 14.30). It only reads them.
//!
//! `TZ` names the zone on every system. Then Linux and macOS read the
//! zone `/etc/localtime` links to and the name in `/etc/timezone`, and
//! the languages and region from `LANGUAGE`, `LC_ALL`, `LC_MESSAGES`,
//! `LC_TIME` and `LANG`. Windows asks the system (`locale_windows.rs`).
//! How each is read into a name is here, apart from the reading, so it
//! is tested on every system.

#[cfg(windows)]
#[path = "locale_windows.rs"]
mod system;
#[cfg(not(windows))]
mod system {
    /// The zones the system names, in the order they are tried: where
    /// `/etc/localtime` links to, then `/etc/timezone`'s name (Debian's).
    pub fn zones() -> Vec<String> {
        let link = std::fs::read_link("/etc/localtime").ok();
        let link = link
            .as_ref()
            .and_then(|p| p.to_str())
            .and_then(super::from_link);
        let file = std::fs::read_to_string("/etc/timezone").ok();
        let file = file.as_deref().and_then(super::from_timezone_file);
        link.into_iter().chain(file).collect()
    }
    pub fn languages() -> Vec<String> {
        super::languages_from(|name| std::env::var(name).ok())
    }
    pub fn region() -> String {
        super::region_from(|name| std::env::var(name).ok())
    }
}

/// What `kavach test`'s fakes give (spec 11.5): fact `which` of
/// `machine::text`, the zone (6), the languages (7), the region (8), and
/// the system's interface (9) and fixed-width (10) fonts (spec 14.31.2).
pub fn faked(which: i64) -> &'static str {
    match which {
        6 => "UTC",
        7 => "en-US",
        8 => "US",
        9 => "Noto Sans\n10.0",
        10 => "Noto Sans Mono\n10.0",
        _ => "",
    }
}

/// The machine's zone, by its name in the IANA database: `TZ` when it
/// names a zone the database has, else the system's; `UTC` with none.
pub fn zone() -> String {
    let tz = std::env::var("TZ").ok();
    let mut names: Vec<String> = tz.as_deref().and_then(from_tz).into_iter().collect();
    names.extend(system::zones());
    first_known(&names, |n| {
        kavach_runtime_core::zones::offset_seconds(n, 0).is_some()
    })
}

/// The languages the person reads, most preferred first, as BCP 47 tags
/// (`en-US`); none where the system doesn't say.
pub fn languages() -> Vec<String> {
    system::languages()
}

/// The region whose formats the person chose (`IN`, `419`), or `""`.
pub fn region() -> String {
    system::region()
}

/// The first of `names` that `known` takes, or `UTC`.
fn first_known(names: &[String], known: impl Fn(&str) -> bool) -> String {
    let found = names.iter().find(|n| known(n));
    found.cloned().unwrap_or_else(|| "UTC".to_string())
}

/// The zone `TZ` names: `Europe/Lisbon`, `:Europe/Lisbon`, or a file in a
/// `zoneinfo` folder. `None` for an empty one or another path.
fn from_tz(tz: &str) -> Option<String> {
    let tz = tz.trim();
    let tz = tz.strip_prefix(':').unwrap_or(tz);
    if tz.contains("zoneinfo/") {
        return from_link(tz);
    }
    let path = tz.starts_with('/') || tz.starts_with('.');
    (!tz.is_empty() && !path).then(|| tz.to_string())
}

/// The zone a link into a `zoneinfo` folder names:
/// `/usr/share/zoneinfo/Europe/Berlin` is `Europe/Berlin`. The copies in
/// `posix/` and `right/` are the same zones.
fn from_link(target: &str) -> Option<String> {
    let (_, name) = target.rsplit_once("zoneinfo/")?;
    let name = name.strip_prefix("posix/").unwrap_or(name);
    let name = name.strip_prefix("right/").unwrap_or(name);
    (!name.is_empty()).then(|| name.to_string())
}

/// The zone `/etc/timezone` names: its first line that isn't a comment.
#[cfg_attr(windows, allow(dead_code))]
fn from_timezone_file(text: &str) -> Option<String> {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !l.starts_with('#'))?;
    Some(line.to_string())
}

/// The languages, from the variables `var` reads: `LANGUAGE`'s list,
/// split by `:`, then the first of `LC_ALL`, `LC_MESSAGES` and `LANG`
/// that is set. As in GNU gettext, `LANGUAGE` counts only when that
/// locale is a language's, not `C` or `POSIX`.
#[cfg_attr(windows, allow(dead_code))]
fn languages_from(var: impl Fn(&str) -> Option<String>) -> Vec<String> {
    let set = |name: &str| var(name).filter(|v| !v.is_empty());
    let locale = ["LC_ALL", "LC_MESSAGES", "LANG"].into_iter().find_map(set);
    let Some(main) = locale.as_deref().and_then(tag) else {
        return Vec::new();
    };
    let listed = set("LANGUAGE").unwrap_or_default();
    let mut out: Vec<String> = Vec::new();
    for t in listed.split(':').filter_map(tag).chain([main]) {
        if !out.contains(&t) {
            out.push(t);
        }
    }
    out
}

/// The region, from the variables `var` reads: that of the first of
/// `LC_ALL`, `LC_TIME` and `LANG` that is set, as dates are written
/// there, else of the first language that has one; `""` with none.
#[cfg_attr(windows, allow(dead_code))]
fn region_from(var: impl Fn(&str) -> Option<String>) -> String {
    let set = |name: &str| var(name).filter(|v| !v.is_empty());
    let formats = ["LC_ALL", "LC_TIME", "LANG"].into_iter().find_map(set);
    let formats = formats.as_deref().and_then(tag).and_then(|t| region_of(&t));
    let first = || languages_from(&var).iter().find_map(|t| region_of(t));
    formats.or_else(first).unwrap_or_default()
}

/// A POSIX locale's name as a BCP 47 tag: `en_US.UTF-8` is `en-US`,
/// `de` is `de`. Its character set and `@` variant are left out. `None`
/// for `C`, `POSIX` and anything not a language's.
#[cfg_attr(windows, allow(dead_code))]
fn tag(locale: &str) -> Option<String> {
    let name = locale.split(['.', '@']).next()?;
    let mut parts = name.split(['_', '-']);
    let language = parts.next()?;
    let letters =
        (2..=3).contains(&language.len()) && language.chars().all(|c| c.is_ascii_alphabetic());
    if !letters {
        return None;
    }
    let mut out = language.to_ascii_lowercase();
    if let Some(region) = parts.next().filter(|r| is_region(r)) {
        out.push('-');
        out.push_str(&region.to_ascii_uppercase());
    }
    Some(out)
}

/// The region of BCP 47 tag `tag`: `CN` of `zh-Hans-CN`, `419` of
/// `es-419`; `None` for a tag with none (`de`).
pub(crate) fn region_of(tag: &str) -> Option<String> {
    let region = tag.split(['-', '_']).skip(1).find(|p| is_region(p))?;
    Some(region.to_ascii_uppercase())
}

/// Whether `part` is a region: two letters, or three digits (UN M.49).
fn is_region(part: &str) -> bool {
    (part.len() == 2 && part.chars().all(|c| c.is_ascii_alphabetic()))
        || (part.len() == 3 && part.chars().all(|c| c.is_ascii_digit()))
}

/// The names in a list Windows gives: each ended by a 0, the list by
/// another.
#[cfg_attr(not(windows), allow(dead_code))]
pub(crate) fn split_names(units: &[u16]) -> Vec<String> {
    let text = String::from_utf16_lossy(units);
    let names = text.split('\0').filter(|n| !n.is_empty());
    names.map(str::to_string).collect()
}

#[cfg(test)]
#[path = "locale_tests.rs"]
mod tests;
