// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `Known-bug:` marks and what they mean for a run. A plain
//! `Known-bug: <reason>` covers every stage of the case. A per-engine
//! mark, `Known-bug: native: <reason>` or `Known-bug: interp: <reason>`,
//! covers only that engine's stages: `build` and `release` for native,
//! `run` and the layout variants for interp. The other engine's stages
//! and the engine-free ones (`check`, `fmt`, `fix`, `test`) are checked
//! as for any case.

use super::stages::Stage;

/// A parsed `Known-bug:` header.
pub(super) struct Mark<'a> {
    /// `native` or `interp`; none covers every engine.
    pub(super) engine: Option<&'a str>,
    pub(super) reason: &'a str,
}

impl<'a> Mark<'a> {
    /// The header's value, or none when the case has no mark.
    pub(super) fn parse(value: &'a str) -> Option<Mark<'a>> {
        let value = value.trim();
        if value.is_empty() {
            return None;
        }
        for engine in ["native", "interp"] {
            if let Some(rest) = value.strip_prefix(engine).and_then(|r| r.strip_prefix(':')) {
                return Some(Mark {
                    engine: Some(engine),
                    reason: rest.trim(),
                });
            }
        }
        Some(Mark {
            engine: None,
            reason: value,
        })
    }

    /// Whether the mark expects the stage `name` to fail.
    pub(super) fn covers(&self, name: &str) -> bool {
        match self.engine {
            None => true,
            Some("native") => name == "build" || name == "release",
            Some(_) => name == "run" || name.starts_with("layout~"),
        }
    }

    /// The mark as the header holds it.
    fn text(&self) -> String {
        match self.engine {
            Some(engine) => format!("{engine}: {}", self.reason),
            None => self.reason.to_string(),
        }
    }
}

/// What a case's stages come to.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Outcome {
    Pass,
    Fail(String),
    Known(String),
    Stale(String),
    /// Nothing ran.
    Skipped,
}

/// The outcome of `stages` under the case's mark, if it has one. A stage
/// the mark covers must fail; every other stage must not.
pub(super) fn judge(stages: &[(String, Stage)], mark: Option<&Mark>) -> Outcome {
    let covered = |name: &str| mark.is_some_and(|m| m.covers(name));
    let failures = |want: bool| -> Vec<String> {
        (stages.iter())
            .filter(|(name, _)| covered(name) == want)
            .filter_map(|(name, s)| match s {
                Stage::Fail(why) => Some(format!("{name}: {why}")),
                _ => None,
            })
            .collect()
    };
    let (other, expected) = (failures(false), failures(true));
    let passed = |want: bool| {
        (stages.iter()).any(|(name, s)| covered(name) == want && matches!(s, Stage::Pass))
    };
    match mark {
        _ if !other.is_empty() => Outcome::Fail(other.join("; ")),
        Some(m) if !expected.is_empty() => {
            Outcome::Known(format!("{} ({})", expected.join("; "), m.reason))
        }
        Some(m) if passed(true) => {
            Outcome::Stale(format!("passes: remove `Known-bug: {}`", m.text()))
        }
        _ if passed(true) || passed(false) => Outcome::Pass,
        _ => Outcome::Skipped,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stage(name: &str, ok: Option<bool>) -> (String, Stage) {
        let s = match ok {
            Some(true) => Stage::Pass,
            Some(false) => Stage::Fail("bad".into()),
            None => Stage::Skip("no".into()),
        };
        (name.to_string(), s)
    }

    #[test]
    fn marks_read_their_engine() {
        let plain = Mark::parse("#12").unwrap();
        assert!(plain.engine.is_none() && plain.reason == "#12");
        let native = Mark::parse("native: not built (spec 1.2)").unwrap();
        assert_eq!(native.engine, Some("native"));
        assert_eq!(native.reason, "not built (spec 1.2)");
        assert_eq!(Mark::parse("interp: #3").unwrap().engine, Some("interp"));
        // A reason that only starts like an engine stays plain.
        assert!(Mark::parse("native-code crash").unwrap().engine.is_none());
        assert!(Mark::parse("https://x/1").unwrap().engine.is_none());
        assert!(Mark::parse("  ").is_none());
    }

    #[test]
    fn a_table_of_what_each_mark_decides() {
        let all = |run, build| {
            vec![
                stage("check", Some(true)),
                stage("run", run),
                stage("build", build),
            ]
        };
        let native = Mark::parse("native: #1");
        let interp = Mark::parse("interp: #2");
        let plain = Mark::parse("#3");
        let cases = [
            // No mark: any failure fails.
            (all(Some(true), Some(true)), None, Outcome::Pass),
            (
                all(Some(true), Some(false)),
                None,
                Outcome::Fail("build: bad".into()),
            ),
            // Native mark: build fails as expected, run is checked.
            (
                all(Some(true), Some(false)),
                native.as_ref(),
                Outcome::Known("build: bad (#1)".into()),
            ),
            (
                all(Some(false), Some(false)),
                native.as_ref(),
                Outcome::Fail("run: bad".into()),
            ),
            (
                all(Some(true), Some(true)),
                native.as_ref(),
                Outcome::Stale("passes: remove `Known-bug: native: #1`".into()),
            ),
            // Interp mark: the build is checked normally.
            (
                all(Some(false), Some(true)),
                interp.as_ref(),
                Outcome::Known("run: bad (#2)".into()),
            ),
            (
                all(Some(true), Some(false)),
                interp.as_ref(),
                Outcome::Fail("build: bad".into()),
            ),
            // Plain mark: every engine.
            (
                all(Some(false), Some(false)),
                plain.as_ref(),
                Outcome::Known("run: bad; build: bad (#3)".into()),
            ),
            (
                all(Some(true), Some(true)),
                plain.as_ref(),
                Outcome::Stale("passes: remove `Known-bug: #3`".into()),
            ),
        ];
        for (n, (stages, mark, want)) in cases.into_iter().enumerate() {
            assert_eq!(judge(&stages, mark), want, "case {n}");
        }
        // The marked engine's stages skipped: the rest decides.
        let skipped = [stage("check", Some(true)), stage("build", None)];
        assert_eq!(judge(&skipped, native.as_ref()), Outcome::Pass);
        assert_eq!(
            judge(&[stage("build", None)], native.as_ref()),
            Outcome::Skipped
        );
    }
}
