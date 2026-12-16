// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A whole run of a made-up corpus, with a shell script in `kavach`'s
//! place that counts how often it is called.

#![cfg(unix)]

use crate::corpus::tests::Temp;
use crate::corpus::{Corpus, Place};
use crate::run::{options, run};
use std::collections::BTreeMap;
use std::os::unix::fs::PermissionsExt as _;

/// `kavach check` finds nothing wrong, and `kavach run` prints what the
/// program says after `// prints: `, with `;` between lines.
const KAVACH: &str = r#"#!/bin/sh
echo "$1 $(ls src) $TMPDIR" >> "CALLS"
[ "$1" = run ] && sed -n 's|^// prints: ||p' src/main.kav | tr ';' '\n'
exit 0
"#;

const MATRIX: &str = r#"item = "pile"
about = "A pile."
stages = "check, run"
trace = "2"
check = ["same-twice", "same-on-every-machine"]
template = '''
// prints: ok;pile Bytes(00000000000000{seed});trace 1 {seed};trace 2 {seed}
'''
expect_output = ["ok"]
[axes]
seed = { range = [10, 20] }
"#;

struct Shop {
    t: Temp,
    corpus: Corpus,
}

fn shop(name: &str) -> Shop {
    let t = Temp::new(name);
    t.write(
        "shop/tests/corpus.toml",
        "name = \"shop\"\n[output]\nmin_free_gb = 0\n",
    );
    t.write("shop/tests/project.toml", "[package]\nname = \"x\"\n");
    t.write("shop/tests/pile/step/scale.matrix.toml", MATRIX);
    t.write(
        "shop/tests/pile/step/basic-wrong.kav",
        "// Stages: run\n// expect output: yes\n\n// prints: no\n",
    );
    let script = KAVACH.replace("CALLS", &t.0.join("calls").to_string_lossy());
    t.write("bin/kavach", &script);
    let kavach = t.0.join("bin/kavach");
    std::fs::set_permissions(kavach, std::fs::Permissions::from_mode(0o755)).unwrap();
    let corpus = opened(&t);
    Shop { t, corpus }
}

fn opened(t: &Temp) -> Corpus {
    let place = Place {
        output: Some(t.0.join("out")),
        ..Place::default()
    };
    Corpus::open(&t.0.join("shop/tests"), &place).unwrap()
}

impl Shop {
    fn run(&self, more: &[&str]) -> String {
        let kavach = self.t.0.join("bin/kavach").to_string_lossy().into_owned();
        let mut args = vec!["pile", "--jobs", "3", "--kavach", &kavach];
        args.extend(more);
        assert!(options(&args).is_ok());
        format!("{:?}", run(&self.corpus, &args))
    }

    /// Every line of one kind of output, by the case's ID.
    fn lines(&self, kind: &str) -> BTreeMap<String, Vec<String>> {
        let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
        for path in crate::files(&self.t.0.join("out").join(kind)) {
            for line in crate::read(&path).lines() {
                let id = line.split('"').nth(3).unwrap_or("").to_string();
                found.entry(id).or_default().push(line.to_string());
            }
        }
        found
    }

    /// The calls of `kavach check` and `kavach run` since the last look.
    fn calls(&self) -> usize {
        let path = self.t.0.join("calls");
        let text = crate::read(&path);
        let _ = std::fs::remove_file(path);
        let stages = text
            .lines()
            .filter(|l| l.starts_with("check ") || l.starts_with("run "));
        stages.count()
    }
}

#[test]
fn a_run_writes_its_lines_and_goes_on_where_it_stopped() {
    let shop = shop("batch");
    let out = shop.t.0.join("out");
    let failed = format!("{:?}", std::process::ExitCode::from(1));
    assert_eq!(shop.run(&["--seeds", "4"]), failed);
    let results = shop.lines("results");
    assert_eq!(results.len(), 5, "{results:?}");
    let wrong = &results["pile/step/basic-wrong"][0];
    assert!(wrong.contains("\"status\": \"FAIL\""), "{wrong}");
    let seed = &results["pile/step/scale#seed=12"][0];
    assert!(seed.contains("\"status\": \"PASS\""), "{seed}");
    assert!(seed.contains("\"same-twice\": \"pass\""), "{seed}");
    // Every second tick, in a line of its own; the same hash twice.
    let traces = shop.lines("traces");
    assert!(traces["pile/step/scale#seed=12"][0].contains("\"trace\": [\"trace 2 12\"]"));
    assert!(!traces.contains_key("pile/step/basic-wrong"));
    let hashes = shop.lines("hashes");
    assert_eq!(hashes.len(), 4);
    assert_ne!(
        hashes["pile/step/scale#seed=10"][0].split("hash").nth(1),
        hashes["pile/step/scale#seed=11"][0].split("hash").nth(1)
    );
    // One check and two runs of each seed, one run of the wrong one.
    assert_eq!(shop.calls(), 4 * 3 + 1);
    assert!(!out.join("work").exists(), "a case's folder is removed");
    assert!(crate::read(&out.join("report.txt")).contains("FAIL    pile/step/basic-wrong"));
    // More of the matrix: only the new cases run, and the counts hold all.
    assert_eq!(shop.run(&[]), failed);
    assert_eq!(shop.calls(), 6 * 3);
    let said = crate::read(&out.join("run.json"));
    assert!(
        said.contains("\"picked\": 11, \"counts\": {\"PASS\": 10, \"FAIL\": 1"),
        "{said}"
    );
    assert!(crate::read(&out.join("report.txt")).contains("as before: results/"));
    // A changed file runs again, and no other.
    shop.t.write(
        "shop/tests/pile/step/basic-wrong.kav",
        "// Stages: run\n// expect output: no\n\n// prints: no\n",
    );
    let passed = format!("{:?}", std::process::ExitCode::SUCCESS);
    assert_eq!(shop.run(&[]), passed);
    assert_eq!(shop.calls(), 1);
    assert_eq!(shop.lines("results")["pile/step/basic-wrong"].len(), 2);
}

#[test]
fn a_full_disk_or_a_missing_package_stops_a_run_before_it_starts() {
    let mut shop = shop("stops");
    let refused = format!("{:?}", std::process::ExitCode::from(2));
    shop.corpus.min_free = u64::MAX;
    assert_eq!(shop.run(&[]), refused);
    shop.corpus.min_free = 0;
    let gone = shop.t.0.join("gone");
    shop.corpus
        .dependencies
        .push(("gone".into(), gone, String::new()));
    assert_eq!(shop.run(&[]), refused);
    assert_eq!(shop.calls(), 0);
}
