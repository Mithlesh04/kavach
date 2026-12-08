// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Time zones for `std.time` (spec 14.4, decisions 0064 and 0150): a
//! zone's offset from UTC at a moment, from the IANA database through
//! `jiff`. `jiff::tz::db()` reads the system's database (`TZDIR`, or
//! `/usr/share/zoneinfo`) and, when there is none, the copy built in on
//! Linux and Windows (`Cargo.toml`). The rest of zones is written in
//! Kavach (`stdlib/time/time.kav`); which zone the machine is set to is
//! `kavach_runtime_process::locale`'s.

use jiff::tz::{TimeZone, TimeZoneDatabase};

/// How many seconds zone `name` is ahead of UTC at the moment `ms`
/// (milliseconds since 1970-01-01 UTC), or `None` for a name the database
/// doesn't have. A moment past the years jiff knows (about ±9999) is
/// taken at the nearest one it does.
pub fn offset_seconds(name: &str, ms: i64) -> Option<i64> {
    offset_in(jiff::tz::db(), name, ms)
}

/// The zone Windows is set to, by its IANA name (`time.local_zone()`,
/// spec 14.4): `jiff` reads Windows' own name for it and turns it into
/// IANA's with the Unicode CLDR's table. `None` where it can't, and when
/// `TZ` is set to something `jiff` can't read.
#[cfg(windows)]
pub fn system_name() -> Option<String> {
    let zone = TimeZone::try_system().ok()?;
    zone.iana_name().map(str::to_string)
}

/// `offset_seconds` with the zone looked up in `db`. UTC needs no
/// database (decision 0150): a machine without one still has UTC.
/// Names match in any case of letters, as the database's do.
fn offset_in(db: &TimeZoneDatabase, name: &str, ms: i64) -> Option<i64> {
    let utc = ["UTC", "Etc/UTC"]
        .iter()
        .any(|u| u.eq_ignore_ascii_case(name));
    let zone = match utc {
        true => TimeZone::UTC,
        false => db.get(name).ok()?,
    };
    let at = jiff::Timestamp::from_millisecond(ms).unwrap_or(match ms < 0 {
        true => jiff::Timestamp::MIN,
        false => jiff::Timestamp::MAX,
    });
    Some(i64::from(zone.to_offset(at).seconds()))
}

#[cfg(test)]
mod tests {
    use super::{offset_in, offset_seconds};
    use jiff::tz::TimeZoneDatabase;

    #[test]
    fn offsets_follow_the_zone_and_daylight_saving_time() {
        assert_eq!(offset_seconds("UTC", 0), Some(0));
        assert_eq!(offset_seconds("Asia/Kolkata", 0), Some(19_800));
        // New York: winter (-5 h), then summer (-4 h), in 2026.
        assert_eq!(
            offset_seconds("America/New_York", 1_767_225_600_000),
            Some(-18_000)
        );
        assert_eq!(
            offset_seconds("America/New_York", 1_783_000_000_000),
            Some(-14_400)
        );
        assert_eq!(offset_seconds("Not/A_Zone", 0), None);
        assert!(offset_seconds("Europe/Berlin", i64::MAX).is_some());
    }

    /// A slim Linux container has no zone database (decision 0150): UTC
    /// still works with none. jiff then falls back to the copy built in.
    #[test]
    fn utc_needs_no_database() {
        let none = TimeZoneDatabase::none();
        for utc in ["UTC", "Etc/UTC", "utc", "etc/utc"] {
            assert_eq!(offset_in(&none, utc, 1_783_000_000_000), Some(0), "{utc}");
        }
        assert_eq!(offset_in(&none, "Asia/Kolkata", 0), None);
    }

    /// The copy built in has the named zones, on every system but macOS,
    /// which always has its own.
    #[cfg(not(target_vendor = "apple"))]
    #[test]
    fn the_copy_built_in_has_the_named_zones() {
        let built_in = TimeZoneDatabase::bundled();
        assert!(!built_in.is_definitively_empty());
        assert_eq!(offset_in(&built_in, "Asia/Kolkata", 0), Some(19_800));
        assert_eq!(
            offset_in(&built_in, "America/New_York", 1_783_000_000_000),
            Some(-14_400)
        );
    }
}
