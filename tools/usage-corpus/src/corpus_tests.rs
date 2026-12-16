// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The settings of a corpus outside this repository, on a small made-up
//! one: `shop`, with its cases in `shop/tests`.

use super::*;
use crate::runcase::RunCase;
use crate::source::CaseFile;

/// A new folder in the system's temporary one, removed at the end.
pub(crate) struct Temp(pub(crate) PathBuf);

impl Temp {
    pub(crate) fn new(name: &str) -> Temp {
        let dir = std::env::temp_dir().join(format!("kavach-corpus-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Temp(plain(&std::fs::canonicalize(dir).unwrap()))
    }

    pub(crate) fn write(&self, path: &str, text: &str) {
        let path = self.0.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }
}

impl Drop for Temp {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

const KAV: &str = "// Item: prices.total\n// Category: basic\n\nuse prices\n\nfn main() {}\n";

/// `shop/`: a package, its corpus, its support package, and beside it
/// the folders an absolute path names.
fn shop(name: &str) -> Temp {
    let t = Temp::new(name);
    t.write("shop/packages/prices/kavach.toml", "");
    t.write(
        "shop/tests/corpus.toml",
        r#"schema = 1
name = "shop"
[dependencies]
prices = { path = "packages/prices", can = ["Net"] }
tax = { path = "Z:/work/tax" }
[modules]
from = ["Z:/work/helpers"]
skip = ["README.md"]
[values]
also = ["Z:/work/values.toml"]
[output]
root = "Z:/out"
shard_lines = 10
[split]
eval_below = 26
[c]
libs = ["Z:/work/lib"]
"#,
    );
    t.write("work/tax/kavach.toml", "");
    t.write("work/helpers/README.md", "# Helpers\n");
    t.write("work/helpers/near.kav", "// error: none, only words\n");
    t.write(
        "work/values.toml",
        "[[value]]\nname = \"crate\"\nfamily = \"mass\"\nkg = \"20.0\"\n",
    );
    t.write("shop/tests/support/kavach.toml", "");
    t.write("shop/tests/support/src/lib.kav", "fn f() {}\n");
    t.write("shop/tests/prices/total/basic-one.kav", KAV);
    t.write(
        "shop/tests/prices/total/inputs.matrix.toml",
        "item = \"prices.total\"\ntemplate = '''print({mass.kg}, {seed})'''\n\
         [axes]\nmass = { from = \"values\", family = \"mass\" }\nseed = { range = [0, 3] }\n",
    );
    t
}

fn open(t: &Temp) -> Result<Corpus, String> {
    let place = Place {
        root: None,
        maps: vec![("Z:".into(), slashes(&t.0.to_string_lossy()))],
        output: None,
    };
    Corpus::open(&t.0.join("shop/tests"), &place)
}

fn shared<'a>(case: &'a RunCase, path: &str) -> &'a str {
    let found = case.shared.iter().find(|(p, _)| p == path);
    found.map_or("", |(_, text)| text.as_str())
}

#[test]
fn every_case_gets_the_dependencies_and_the_modules() {
    let t = shop("settings");
    let corpus = open(&t).unwrap();
    assert_eq!(corpus.repo, t.0.join("shop"));
    assert_eq!((corpus.shard_lines, corpus.eval_below), (10, 26));
    assert_eq!(corpus.output, Some(corpus.place("Z:/out")));
    assert_eq!(corpus.c_libs.len(), 1);
    let files: Vec<CaseFile> = CaseFile::all(&corpus).collect();
    // The support package's files are no cases.
    let ids: Vec<&str> = files.iter().map(|f| f.id.as_str()).collect();
    assert_eq!(ids, ["prices/total/basic-one", "prices/total/inputs"]);
    let case = files[0].get(&corpus, 0);
    assert_eq!(case.main, "src/main.kav");
    assert_eq!(case.text, "use prices\n\nfn main() {}\n");
    let project = case::parse(shared(&case, "kavach.toml")).unwrap();
    let prices = &project["dependencies"]["prices"];
    let path = slashes(&corpus.repo.join("packages/prices").to_string_lossy());
    assert_eq!(prices["path"].as_str(), Some(path.as_str()));
    assert_eq!(case::texts(prices.get("can")), ["Net"]);
    let tax = case::text(&project["dependencies"]["tax"]["path"]);
    assert!(
        tax.ends_with("/work/tax") && !tax.starts_with("Z:"),
        "{tax}"
    );
    assert!(shared(&case, "src/near.kav").contains("only words"));
    assert_eq!(shared(&case, "src/README.md"), "");
    // A shared file marks nothing.
    assert!(case.marks().is_empty());
    // The other repository's values, and the range.
    assert_eq!(files[1].len(usize::MAX), 3);
    let last = files[1].get(&corpus, 2);
    assert_eq!(last.id, "prices/total/inputs#mass=crate,seed=2");
    assert_eq!(last.text, "print(20.0, 2)\n");
    assert_eq!(corpus.missing().len(), 1, "only the C library is missing");
}

#[test]
fn a_cases_own_kavach_toml_keeps_its_lines_and_gains_dependencies() {
    let t = shop("own-toml");
    let corpus = open(&t).unwrap();
    let mut case = crate::runcase::parse(
        "a/b/basic-x",
        "a/b/basic-x.kav",
        "// File: kavach.toml\n//     [package]\n//     name = \"mine\"\n//     [dependencies]\n\
         //     prices = { path = \"{repo}/mine\" }\n\nfn main() {}\n",
        false,
    );
    corpus.prepare(&mut case);
    assert_eq!(shared(&case, "kavach.toml"), "");
    let text = &case.files[0].1;
    assert!(text.starts_with("[package]\nname = \"mine\"\n[dependencies]\n"));
    let project = case::parse(text).unwrap();
    let mine = case::text(&project["dependencies"]["prices"]["path"]);
    assert_eq!(mine, slashes(&corpus.repo.join("mine").to_string_lossy()));
    assert!(project["dependencies"].get("tax").is_some());
    // A file that can't be read is what the case is about.
    assert_eq!(corpus.with_dependencies("[package"), "[package");
}

#[test]
fn project_toml_is_the_base_project_and_fixtures_are_copied() {
    let t = Temp::new("project");
    t.write(
        "lib/tests/usage/project.toml",
        "[dependencies]\nurl = { path = \"{repo}/packages/url\" }\n",
    );
    t.write(
        "lib/tests/usage/format.md",
        "| Category | It asks |\n|---|---|\n| `attack` | hostile input |\n\n| `other` | no |\n",
    );
    t.write("lib/tests/usage/fixtures/forge.kav", "fn forge() {}\n");
    t.write(
        "lib/tests/usage/url/parse/attack-x.kav",
        &format!("// Fixture: forge\n{KAV}"),
    );
    t.write(
        "lib/tests/usage/url/parse/edges.cases.toml",
        "fixtures = [\"forge\"]\nfiles = { \"a.txt\" = '''{repo} {a}''' }\ntemplate = \"x\"\n\
         columns = [\"a\"]\nrows = [[\"1\"]]\n",
    );
    let corpus = Corpus::open(&t.0.join("lib/tests/usage"), &Place::default()).unwrap();
    assert_eq!(corpus.repo, t.0.join("lib"));
    assert_eq!(corpus.categories.iter().collect::<Vec<_>>(), ["attack"]);
    let files: Vec<CaseFile> = CaseFile::all(&corpus).collect();
    assert_eq!(files.len(), 2, "a fixture is no case");
    let repo = slashes(&corpus.repo.to_string_lossy());
    for file in &files {
        let case = file.get(&corpus, 0);
        assert_eq!(shared(&case, "src/forge.kav"), "fn forge() {}\n");
        assert!(shared(&case, "kavach.toml").contains(&format!("{repo}/packages/url")));
    }
    assert_eq!(files[1].get(&corpus, 0).files[0].1, format!("{repo} 1\n"));
    // `Main:` places a case in a corpus where every case is a project.
    let text = "// Main: app/start.kav\n\nfn main() {}\n";
    let mut placed = crate::runcase::parse("a/b/basic-x", "x", text, true);
    corpus.prepare(&mut placed);
    assert_eq!(placed.main, "app/start.kav");
    // What a case leaves unused of a fixture stops no release build.
    let allows = |text: &str| {
        let mut case = crate::runcase::parse("a/b/basic-x", "x", text, true);
        corpus.prepare(&mut case);
        shared(&case, "kavach.toml").contains("[build.release]\nwarnings = \"allow\"")
    };
    let main = "\nfn main() {}";
    assert!(allows(&format!("// Fixture: forge\n{main}\n")));
    assert!(!allows(&format!("// Item: x\n{main}\n")));
    let warned = format!("// Fixture: forge\n{main} // warning: unused\n");
    assert!(!allows(&warned));
}

/// A result from before counts only while this stays the same.
#[test]
fn the_sum_changes_with_the_code_of_every_package() {
    let t = Temp::new("sum");
    let base = "[dependencies]\nurl = { path = \"{repo}/packages/url\" }\n";
    t.write("lib/tests/project.toml", base);
    t.write(
        "lib/packages/url/kavach.toml",
        "[dependencies]\ntext = { path = \"../text\" }\n",
    );
    t.write("lib/packages/text/src/lib.kav", "fn a() {}\n");
    let sum = || {
        let corpus = Corpus::open(&t.0.join("lib/tests"), &Place::default());
        corpus.unwrap().sum()
    };
    let first = sum();
    assert_eq!(first, sum());
    // What a build leaves there doesn't count.
    t.write("lib/packages/url/.kavach/x.kav", "fn no() {}\n");
    assert_eq!(first, sum());
    t.write("lib/packages/text/src/lib.kav", "fn b() {}\n");
    let second = sum();
    assert_ne!(first, second, "a package's own package");
    t.write("lib/tests/fixtures/f.kav", "fn f() {}\n");
    assert_ne!(second, sum());
}

#[test]
fn settings_that_mean_nothing_are_refused() {
    for (line, want) in [
        ("[outptu]\nroot = \"x\"", "unknown table or key `outptu`"),
        ("[output]\nrot = \"x\"", "[output] has no key `rot`"),
        ("[split]\neval_below = 300", "eval_below is 0 to 255"),
        (
            "[output]\nshard_lines = \"many\"",
            "shard_lines is a whole number",
        ),
        ("[dependencies]\na = { git = \"x\" }", "`a` has no `path`"),
        ("[modules]\nfrom = [\"nowhere\"]", "no folder"),
        ("[values]\nalso = [\"nowhere.toml\"]", "no values in"),
    ] {
        let t = Temp::new("refused");
        t.write("tests/corpus.toml", line);
        let found = Corpus::open(&t.0.join("tests"), &Place::default());
        let why = found.err().unwrap_or_default();
        assert!(why.contains(want), "{line}: {why}");
    }
    let t = Temp::new("no-corpus");
    assert!(Corpus::open(&t.0, &Place::default()).is_err());
}

#[test]
fn the_flags_of_a_place_are_taken_out() {
    let words = |line: &str| line.split(' ').map(str::to_string).collect::<Vec<_>>();
    let (place, rest) = Place::take(words(
        "--root x/tests run --map D:\\Projects\\=/jobs/p a/b --output /jobs/out",
    ))
    .unwrap();
    assert_eq!(rest, ["run", "a/b"]);
    assert_eq!(place.maps, [("D:/Projects".into(), "/jobs/p".into())]);
    assert_eq!(place.output, Some("/jobs/out".into()));
    let corpus = Corpus {
        maps: place.maps,
        repo: "/r".into(),
        ..Corpus::default()
    };
    for (path, want) in [
        ("D:/Projects/a", "/jobs/p/a"),
        ("D:\\Projects\\a\\", "/jobs/p/a"),
        ("D:/Projects2/a", "D:/Projects2/a"),
        ("/x/a", "/x/a"),
        ("a/b", "/r/a/b"),
    ] {
        assert_eq!(
            slashes(&corpus.place(path).to_string_lossy()),
            want,
            "{path}"
        );
    }
    assert!(Place::take(words("check --output x")).is_err());
    assert!(Place::take(words("check --map")).is_err());
    assert!(Place::take(words("--root a --map nothing check")).is_err());
}
