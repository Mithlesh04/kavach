// Copyright (c) 2027 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The mark a place by lines needs to be changed (spec 13.13), which says
//! that its lines are still those that were read.

use crate::files::SourceFile;
use crate::places::{Place, What, places, places_or_gaps};

/// The places `asked` names, to change them: lines have the mark of what
/// was read, and `orders:40-80#a3f1/52-54` names some of those.
pub(crate) fn to_change(files: &[SourceFile], asked: &str) -> Result<Vec<Place>, String> {
    let (read, within) = match asked.split_once('#') {
        Some((p, mark)) => match mark.split_once('/') {
            Some((m, lines)) => (&asked[..p.len() + 1 + m.len()], Some(lines)),
            None => (asked, None),
        },
        None => (asked, None),
    };
    let found = places_or_gaps(files, read)?;
    let ([place], true) = (&found[..], found.iter().all(|p| p.what == What::Lines)) else {
        return Ok(found);
    };
    marked(read, place)?;
    let Some(within) = within else {
        return Ok(found);
    };
    let name = read.split_once('#').map_or(read, |(p, _)| p);
    let name = name.rsplit_once(':').map_or(name, |(n, _)| n);
    let some = places(files, &format!("{name}:{within}"))?;
    let ((first, last), (a, b)) = (place.lines(), some[0].lines());
    match first <= a && b <= last {
        true => Ok(some),
        false => Err(format!(
            "`{within}` isn't among the lines {first}-{last} that were read"
        )),
    }
}

/// Refused when the lines aren't those that were read: their mark says so.
fn marked(asked: &str, place: &Place) -> Result<(), String> {
    let now = place.shown();
    let mark = asked.split_once('#').map(|(_, m)| m);
    if mark.is_some_and(|m| now.ends_with(&format!("#{m}"))) {
        return Ok(());
    }
    let why = match mark {
        Some(_) => "these lines changed since they were read",
        None => "lines need the mark `kavach read` gives, so that no others are changed",
    };
    Err(format!(
        "{why}; now:\n{now}\n{}",
        place.to_show().trim_end_matches('\n')
    ))
}
