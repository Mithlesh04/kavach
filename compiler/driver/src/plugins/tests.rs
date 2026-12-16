// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The code a `plugin.load` call becomes checks with no error, keeps
//! every line and column of the file before it, and the text its host
//! checks the plugin with checks too (spec 8.10).

use crate::project::Source;
use crate::{Options, Severity, compile_sources};

const GAME: &str = "use std.plugin

type Spot {
    x: Int
    y: Int
}

type Layout {
    name: String
    minutes: Int
}

type JobError = NoRoom | Denied(reason: String)

capability Jobs {
    fn place_target(at: Spot) -> Int ! JobError
    fn note(text: String) ! JobError
}

interface JobScript {
    fn on_start(self, seed: Int) -> Layout ! JobError
    fn on_alarm(self, guards: Int) ! JobError
}

type GameJobs: Jobs {
    room: Int

    fn place_target(self, at: Spot) -> Int ! JobError {
        at.x * self.room
    }

    fn note(self, text: String) ! JobError {
        if text.len() > self.room {
            fail JobError.NoRoom
        }
    }
}

fn main() {
    const s = plugin.load<JobScript>(\"m.kav\", \"\", Jobs: GameJobs(room: 3)) catch e => return
    const layout = s.on_start(1) catch e => return
    print(layout)
}
";

const MOD: &str = "use host.{Jobs, JobError, Layout, Spot}

pub fn on_start(seed: Int) -> Layout ! JobError uses Jobs {
    const t = try Jobs.place_target(Spot(x: seed, y: 0))
    try Jobs.note(\"hi\")
    Layout(name: `t{t}`, minutes: 1)
}

pub fn on_alarm(guards: Int) ! JobError {
}
";

fn errors(sources: Vec<Source>) -> Vec<String> {
    let c = compile_sources(sources, Options::default());
    let shown: Vec<String> = (c.messages.iter())
        .filter(|m| m.severity == Severity::Error)
        .map(|m| format!("{} at {}", m.text, m.span.start))
        .collect();
    if !shown.is_empty() {
        eprintln!("{}", c.src);
    }
    shown
}

#[test]
fn a_load_becomes_code_that_checks() {
    let mut sources = vec![Source::single("game.kav", GAME)];
    let problems = super::expand(&mut sources).problems;
    assert!(
        problems.is_empty(),
        "{:?}",
        problems.iter().map(|p| &p.text).collect::<Vec<_>>()
    );
    let made = &sources[0].text;
    assert_eq!(
        &made[..GAME.len() - 1],
        &GAME[..GAME.len() - 1]
            .replace("plugin.load<JobScript>", "kv_plugin_1_xxxxxxxxxx")
            .replace("Jobs: GameJobs", "jobs: GameJobs")
    );
    assert_eq!(errors(sources), Vec::<String>::new());
}

#[test]
fn the_host_checks_a_plugin_with_the_game_s_text() {
    let mut sources = vec![Source::single("game.kav", GAME)];
    super::expand(&mut sources);
    // The two texts the load function passes on, as Kavach reads them.
    let made = &sources[0].text;
    let texts: Vec<String> = made
        .split('`')
        .skip(1)
        .step_by(2)
        .filter(|t| t.contains("pub capability") || t.contains("kv_check_"))
        .map(|t| t.replace("\\n", "\n").replace("\\{", "{"))
        .collect();
    assert_eq!(texts.len(), 2, "{made}");
    let load = super::Load {
        name: "m.kav".into(),
        host: texts[0].clone(),
        checks: texts[1].clone(),
        source: MOD.into(),
        steps: 10,
    };
    let (sources, forbidden) = super::child_sources(&load);
    assert!(forbidden.is_empty(), "{forbidden:?}");
    let options = Options {
        defaults: vec![(String::new(), Vec::new())],
        ..Options::default()
    };
    let c = compile_sources(sources, options);
    let rejected = super::rejected(&c, &load);
    if !rejected.is_empty() {
        eprintln!("{}", c.src);
    }
    assert_eq!(rejected, Vec::<String>::new());
}

/// The messages of `program`, each `error`/`warning`, its text and
/// where it starts.
fn messages(program: &str) -> Vec<(Severity, String, usize)> {
    let c = compile_sources(
        vec![Source::single("game.kav", program)],
        Options::default(),
    );
    let own = c.files.get(1).map_or(c.src.len(), |f| f.start as usize);
    (c.messages.iter())
        .filter(|m| (m.span.start as usize) < own || m.severity == Severity::Error)
        .map(|m| (m.severity, m.text.clone(), m.span.start as usize))
        .collect()
}

const SCORER: &str = "use std.plugin

type ScoreError = TooLow | Denied(reason: String)

interface Scorer {
    fn score(self, points: Int) -> Int ! ScoreError
}

fn main() {
    const s = plugin.load<Scorer>(\"score.kav\", \"\") catch _ => return
    print(s.score(3) catch _ => 0)
}
";

/// What a wrong `plugin.load` gets: one error at the call, never one in
/// the code made for it, past the end of the file (spec 8.10).
#[test]
fn a_wrong_load_gets_one_error_at_the_call() {
    let no_denied = SCORER.replace("TooLow | Denied(reason: String)", "TooLow");
    let fs = SCORER
        .replace("use std.plugin", "use std.fs\nuse std.plugin")
        .replace("\"\")", "\"\", Fs: fs.disk())")
        .replace("fn main() {", "fn main() uses Fs {");
    let cases = [
        (
            no_denied.as_str(),
            no_denied.find("plugin.load").unwrap(),
            "`ScoreError`, the error of `Scorer.score`, must have the variant `Denied(reason: String)`",
        ),
        (
            fs.as_str(),
            fs.find("plugin.load").unwrap(),
            "`Fs` must be a capability this program declares",
        ),
    ];
    for (program, at, want) in cases {
        let shown = messages(program);
        assert_eq!(shown.len(), 1, "{shown:?}");
        let (severity, text, start) = &shown[0];
        assert_eq!(*severity, Severity::Error);
        assert!(text.starts_with(want), "{text}");
        assert_eq!(*start, at, "{text}");
    }
}

/// A load that grants nothing, its arguments on lines of their own,
/// checks with no message: the code made for it has none (spec 8.10).
#[test]
fn a_load_granting_nothing_has_no_message() {
    let program = SCORER.replace(
        "plugin.load<Scorer>(\"score.kav\", \"\")",
        "plugin.load<Scorer>(\n        \"score.kav\",\n        \"\",\n    )",
    );
    for p in [SCORER, program.as_str()] {
        assert_eq!(messages(p), Vec::new());
    }
}

/// Two loads of one interface give one type, the interface (spec 8.10).
#[test]
fn two_loads_of_one_interface_have_one_type() {
    let program = SCORER.replace(
        "plugin.load<Scorer>(\"score.kav\", \"\") catch _ => return",
        "if 1.is_odd() {\n        plugin.load<Scorer>(\"a.kav\", \"\") catch _ => return\n    } else {\n        plugin.load<Scorer>(\"b.kav\", \"\") catch _ => return\n    }",
    );
    assert_ne!(program, SCORER);
    assert_eq!(messages(&program), Vec::new());
}

#[test]
fn a_generic_interface_is_refused_by_its_name() {
    for written in ["Greeter<String>", "Greeter<[String]>"] {
        let game = format!(
            "use std.plugin\n\ninterface Greeter<T> {{\n    fn greet(self, who: T) -> String\n}}\n\nfn main() {{\n    const g = plugin.load<{written}>(\"m.kav\", \"\") catch e => return\n    print(g.greet(\"Anna\"))\n}}\n"
        );
        let mut sources = vec![Source::single("game.kav", &game)];
        let problems = super::expand(&mut sources);
        let texts: Vec<&str> = problems.problems.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(texts, [super::glue::GENERIC], "{written}");
    }
}
