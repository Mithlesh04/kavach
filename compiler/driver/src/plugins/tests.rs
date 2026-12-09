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
    let problems = super::expand(&mut sources);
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
