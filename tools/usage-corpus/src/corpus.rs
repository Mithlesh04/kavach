// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which corpus the tool reads: this repository's own `tests/usage`, or
//! with `--root <folder>` another repository's, with its settings
//! (docs/architecture/usage-tests.md, "A corpus outside this
//! repository"): `corpus.toml`, the base project `project.toml`, and
//! `fixtures/`. The tool only reads there; what it makes goes to the
//! output folder (`output.rs`).

use super::case;
use super::output::sum;
use super::runcase::RunCase;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// What `--root`, `--map` and `--output` say, before any command.
#[derive(Default, Debug)]
pub(super) struct Place {
    pub(super) root: Option<PathBuf>,
    /// `--map FROM=TO`: a path in the settings that starts with FROM
    /// starts with TO on this machine.
    pub(super) maps: Vec<(String, String)>,
    pub(super) output: Option<PathBuf>,
}

impl Place {
    /// Takes the flags that say where the corpus is out of `args`.
    pub(super) fn take(args: Vec<String>) -> Result<(Place, Vec<String>), String> {
        let (mut place, mut rest) = (Place::default(), Vec::new());
        let mut args = args.into_iter();
        while let Some(arg) = args.next() {
            if !["--root", "--map", "--output"].contains(&arg.as_str()) {
                rest.push(arg);
                continue;
            }
            let value = args.next().ok_or(format!("{arg} needs a value"))?;
            match arg.as_str() {
                "--root" => place.root = Some(value.into()),
                "--output" => place.output = Some(value.into()),
                _ => {
                    let (from, to) = (value.split_once('='))
                        .ok_or("--map takes FROM=TO, as D:/Projects=/jobs/projects")?;
                    place.maps.push((slashes(from), slashes(to)));
                }
            }
        }
        if place.root.is_none() && !(place.maps.is_empty() && place.output.is_none()) {
            return Err("--map and --output go with --root <folder>".into());
        }
        Ok((place, rest))
    }
}

/// A path with `/` between its parts and none at its end.
fn slashes(path: &str) -> String {
    path.replace('\\', "/").trim_end_matches('/').to_string()
}

/// One corpus and its settings.
#[derive(Default)]
pub(super) struct Corpus {
    /// The folder of the cases: a case's ID is its path from here.
    pub(super) root: PathBuf,
    /// This repository's own corpus, which has no settings.
    pub(super) own: bool,
    /// The repository the corpus belongs to: `{repo}`.
    pub(super) repo: PathBuf,
    pub(super) name: String,
    pub(super) maps: Vec<(String, String)>,
    /// `[dependencies]`: each name, its folder, and its keys as TOML.
    pub(super) dependencies: Vec<(String, PathBuf, String)>,
    /// `project.toml`, the `kavach.toml` of a case without its own.
    pub(super) project: Option<String>,
    /// `[modules]`: files every case gets in `src/`.
    pub(super) modules: Vec<(String, String)>,
    /// Folders that hold no cases: fixtures and modules.
    pub(super) not_cases: Vec<PathBuf>,
    /// The entries of `values.toml`, and of `[values] also`.
    pub(super) values: Vec<Table>,
    /// Categories its own format.md adds.
    pub(super) categories: BTreeSet<String>,
    pub(super) output: Option<PathBuf>,
    /// `[output] shard_lines`: the most lines in one file.
    pub(super) shard_lines: usize,
    /// `[output] min_free_gb`: the space a run leaves free on its disk.
    pub(super) min_free: u64,
    /// `[split] eval_below`.
    pub(super) eval_below: u8,
    /// `[c] libs`: the folders with the C libraries of `Needs: c`.
    pub(super) c_libs: Vec<PathBuf>,
}

/// The tables and keys of `corpus.toml`.
const SETTINGS: [(&str, &[&str]); 5] = [
    ("modules", &["from", "skip"]),
    ("values", &["also"]),
    ("output", &["root", "shard_lines", "min_free_gb"]),
    ("split", &["eval_below"]),
    ("c", &["libs"]),
];

/// The `kavach.toml` of a case in a corpus with `[dependencies]`, when
/// neither the case nor the corpus gives one.
const PROJECT: &str = "[package]\nname = \"usage_case\"\nversion = \"0.1.0\"\nedition = \"2026\"\n";

impl Corpus {
    /// This repository's corpus.
    pub(super) fn own(root: PathBuf) -> Corpus {
        let repo = root.parent().and_then(Path::parent).unwrap_or(&root);
        Corpus {
            own: true,
            repo: repo.to_path_buf(),
            values: case::values(&root),
            not_cases: vec![root.join("fixtures")],
            root,
            ..Corpus::default()
        }
    }

    /// The corpus in `root`, with its settings read.
    pub(super) fn open(root: &Path, place: &Place) -> Result<Corpus, String> {
        let root = plain(&std::fs::canonicalize(root).map_err(|e| {
            let shown = root.display();
            format!("--root {shown}: {e}")
        })?);
        let file = root.join("corpus.toml");
        let project = root.join("project.toml");
        if !file.is_file() && !project.is_file() {
            return Err(format!(
                "{} has no corpus.toml and no project.toml: it is no corpus of usage cases",
                root.display()
            ));
        }
        let settings = case::parse(&super::read(&file)).map_err(|e| format!("corpus.toml: {e}"))?;
        known_keys(&settings)?;
        let repo = repository(&root);
        let folder = repo.file_name().map(|n| n.to_string_lossy().into_owned());
        let mut corpus = Corpus {
            name: (settings.get("name").map(case::text)).unwrap_or(folder.unwrap_or_default()),
            not_cases: vec![root.join("fixtures")],
            categories: categories(&super::read(&root.join("format.md"))),
            maps: place.maps.clone(),
            root,
            repo,
            ..Corpus::default()
        };
        let get = |table: &str, key: &str| settings.get(table).and_then(|t| t.get(key));
        let number = |table: &str, key: &str, default: u64| match get(table, key) {
            None => Ok(default),
            Some(v) => (v.as_integer().and_then(|n| u64::try_from(n).ok()))
                .ok_or(format!("corpus.toml: [{table}] {key} is a whole number")),
        };
        corpus.shard_lines = number("output", "shard_lines", 100_000)?.max(1) as usize;
        corpus.min_free = number("output", "min_free_gb", 50)? * 1_000_000_000;
        corpus.eval_below = u8::try_from(number("split", "eval_below", 26)?)
            .map_err(|_| "corpus.toml: [split] eval_below is 0 to 255")?;
        corpus.output = (place.output.clone())
            .or_else(|| get("output", "root").map(|p| corpus.place(&case::text(p))));
        corpus.c_libs = (case::texts(get("c", "libs")).iter())
            .map(|p| corpus.place(p))
            .collect();
        if project.is_file() {
            corpus.project = Some(super::read(&project));
        }
        let dependencies = settings.get("dependencies").and_then(Value::as_table);
        for (name, wanted) in dependencies.into_iter().flatten() {
            let mut keys = wanted.as_table().cloned().unwrap_or_default();
            let Some(path) = keys.get("path").map(case::text) else {
                return Err(format!(
                    "corpus.toml: the dependency `{name}` has no `path`"
                ));
            };
            let path = corpus.place(&path);
            keys.insert("path".into(), slashes(&path.to_string_lossy()).into());
            let text = toml::to_string(&keys).map_err(|e| e.to_string())?;
            corpus.dependencies.push((name.clone(), path, text));
        }
        let skip = case::texts(get("modules", "skip"));
        for from in case::texts(get("modules", "from")) {
            let from = corpus.place(&from);
            if !from.is_dir() {
                return Err(format!(
                    "corpus.toml: [modules] from: no folder {}; --map FROM=TO says where it is on this machine",
                    from.display()
                ));
            }
            for path in super::files(&from) {
                let name = super::rel(&from, &path);
                if !skip.contains(&name) {
                    corpus.modules.push((name, super::read(&path)));
                }
            }
            let from = std::fs::canonicalize(&from).map_err(|e| e.to_string())?;
            corpus.not_cases.push(plain(&from));
        }
        corpus.values = case::values(&corpus.root);
        for also in case::texts(get("values", "also")) {
            let path = corpus.place(&also);
            let found = case::values_in(&path);
            if found.is_empty() {
                return Err(format!(
                    "corpus.toml: [values] also: no values in {}; --map FROM=TO says where it is on this machine",
                    path.display()
                ));
            }
            corpus.values.extend(found);
        }
        Ok(corpus)
    }

    /// A path of the settings on this machine: `--map` first, then from
    /// the repository's folder when it isn't absolute.
    fn place(&self, path: &str) -> PathBuf {
        let mut path = slashes(path);
        for (from, to) in &self.maps {
            if let Some(rest) = path.strip_prefix(from.as_str())
                && (rest.is_empty() || rest.starts_with('/'))
            {
                path = format!("{to}{rest}");
                break;
            }
        }
        // `D:/…` is absolute on every system, so it is never looked for
        // inside the repository where drives have no letters.
        match path.as_bytes() {
            [b'/', ..] | [_, b':', ..] => PathBuf::from(path),
            _ => self.repo.join(path),
        }
    }

    /// The dependencies, modules and libraries that aren't there.
    pub(super) fn missing(&self) -> Vec<String> {
        let wanted = self.dependencies.iter().map(|(name, path, _)| (name, path));
        (wanted.filter(|(_, path)| !path.is_dir()))
            .map(|(name, path)| format!("the dependency `{name}`: no folder {}", path.display()))
            .chain(
                (self.c_libs.iter().filter(|p| !p.is_dir()))
                    .map(|p| format!("[c] libs: no folder {}", p.display())),
            )
            .collect()
    }

    /// The sum of what the corpus gives every case: its settings, its
    /// values, its fixtures and the code of the packages it depends on.
    pub(super) fn sum(&self) -> String {
        let mut text = format!(
            "{:?} {:?} {:?} {:?}",
            self.repo, self.project, self.modules, self.c_libs
        );
        for value in &self.values {
            text.push_str(&format!("{value:?}"));
        }
        for path in super::files(&self.root.join("fixtures")) {
            text.push_str(&super::read(&path));
        }
        let base = self.project.as_deref().unwrap_or("");
        let base = base.replace("{repo}", &slashes(&self.repo.to_string_lossy()));
        let mut left = paths(&case::parse(&base).unwrap_or_default());
        left.extend(self.dependencies.iter().map(|(_, path, _)| path.clone()));
        let mut seen = BTreeSet::new();
        while let Some(dir) = left.pop() {
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            if !seen.insert(dir.clone()) {
                continue;
            }
            code(&dir, &mut text);
            // A package's own packages, by their paths.
            let settings = case::parse(&super::read(&dir.join("kavach.toml"))).unwrap_or_default();
            left.extend(paths(&settings).into_iter().map(|path| dir.join(path)));
        }
        for (name, _, keys) in &self.dependencies {
            text.push_str(&format!("{name} {keys}"));
        }
        sum(text.as_bytes())
    }

    /// Every file of the corpus that may be a case, in order: not its
    /// fixtures, its modules, nor a package (a folder with a
    /// `kavach.toml`, as test support kept beside the cases).
    pub(super) fn files(&self) -> Vec<PathBuf> {
        (self.folders().iter())
            .flat_map(|d| super::entries(d).0.into_iter().map(move |f| d.join(f)))
            .collect()
    }

    /// The folders of `files`.
    pub(super) fn folders(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        self.walk(&self.root, &mut out);
        out
    }

    fn walk(&self, dir: &Path, out: &mut Vec<PathBuf>) {
        out.push(dir.to_path_buf());
        for name in super::entries(dir).1 {
            let sub = dir.join(name);
            let package = !self.own && sub.join("kavach.toml").is_file();
            if !package && !self.not_cases.contains(&sub) {
                self.walk(&sub, out);
            }
        }
    }

    /// Whether every case runs as a project, with the case as
    /// `src/main.kav`.
    pub(super) fn is_project(&self) -> bool {
        self.project.is_some() || !self.dependencies.is_empty() || !self.modules.is_empty()
    }

    /// The text of the fixture `name`.
    pub(super) fn fixture(&self, name: &str) -> Option<String> {
        let path = self.root.join("fixtures").join(format!("{name}.kav"));
        path.is_file().then(|| super::read(&path))
    }

    /// Gives a case what its corpus gives every case: the project, the
    /// modules, its fixtures, `{repo}`, and the stages `Needs: c` leaves.
    pub(super) fn prepare(&self, case: &mut RunCase) {
        let mut shared: BTreeMap<String, String> = BTreeMap::new();
        for (name, text) in &self.modules {
            shared.insert(format!("src/{name}"), text.clone());
        }
        for name in &case.fixtures {
            if let Some(text) = self.fixture(name) {
                shared.insert(format!("src/{name}.kav"), text);
            }
        }
        if !self.own {
            let repo = slashes(&self.repo.to_string_lossy());
            for (_, text) in &mut case.files {
                *text = text.replace("{repo}", &repo);
            }
            let given = case
                .files
                .iter_mut()
                .find(|(path, _)| path == "kavach.toml");
            if let Some((_, text)) = given {
                *text = self.with_dependencies(text);
            } else if self.is_project() {
                let base = self.project.as_deref().unwrap_or(PROJECT);
                let text = self.with_dependencies(&base.replace("{repo}", &repo));
                shared.insert("kavach.toml".into(), text);
            }
        }
        // C runs only in native code (spec 10.7); `kavach test` builds a
        // test that reaches C itself.
        if case.list("Needs").iter().any(|n| n == "c") {
            let mut stages = case.list("Stages");
            if stages.is_empty() {
                stages = ["check", "build", "release"].map(str::to_string).to_vec();
                stages.extend(case.expect.test.map(|_| "test".to_string()));
            }
            stages.retain(|s| s != "run");
            case.headers.insert("Stages".into(), stages.join(", "));
        }
        // The second run `same-twice` compares the first with.
        if case.list("Check").iter().any(|c| c == "same-twice") {
            case.repeat = case.repeat.max(2);
        }
        case.probe = !self.own;
        // A case's own file wins over a shared one.
        shared.retain(|path, _| case.files.iter().all(|(own, _)| own != path));
        case.shared = shared.into_iter().collect();
        if !case.shared.is_empty() || self.is_project() {
            case.main = "src/main.kav".into();
        }
    }

    /// A `kavach.toml` with the corpus's dependencies it doesn't name
    /// itself, each a table at its end, so its own lines keep their
    /// numbers. One that can't be read stays as it is: the case is about
    /// that mistake.
    fn with_dependencies(&self, text: &str) -> String {
        let Ok(table) = case::parse(text) else {
            return text.to_string();
        };
        let named = table.get("dependencies").and_then(Value::as_table);
        let mut out = text.to_string();
        for (name, _, keys) in &self.dependencies {
            if named.is_none_or(|n| !n.contains_key(name)) {
                out.push_str(&format!("\n[dependencies.{name}]\n{keys}"));
            }
        }
        out
    }
}

/// The folders a `kavach.toml` depends on.
fn paths(settings: &Table) -> Vec<PathBuf> {
    let named = settings.get("dependencies").and_then(Value::as_table);
    let values = named.into_iter().flat_map(Table::values);
    let paths = values.filter_map(|d| d.get("path"));
    paths.map(|path| case::text(path).into()).collect()
}

/// Adds the code in a package's folder to `text`, a file's sum each: not
/// what is built in it.
fn code(dir: &Path, text: &mut String) {
    let (files, dirs) = super::entries(dir);
    for name in files {
        if [".kav", ".toml", ".c", ".h"]
            .iter()
            .any(|e| name.ends_with(e))
        {
            let bytes = std::fs::read(dir.join(&name)).unwrap_or_default();
            text.push_str(&format!("{name} {}", sum(&bytes)));
        }
    }
    for name in dirs {
        if !name.starts_with('.') && !["target", "node_modules"].contains(&name.as_str()) {
            code(&dir.join(name), text);
        }
    }
}

/// Windows' `\\?\` form of a path, made plain.
pub(super) fn plain(path: &Path) -> PathBuf {
    let text = path.to_string_lossy();
    PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text))
}

/// The folder that holds the corpus's `tests` folder, or the one above
/// the corpus.
fn repository(root: &Path) -> PathBuf {
    let tests = root.ancestors().find(|d| d.ends_with("tests"));
    let parent = tests.unwrap_or(root).parent();
    parent.unwrap_or(root).to_path_buf()
}

/// A misspelt setting would be a setting that does nothing.
fn known_keys(settings: &Table) -> Result<(), String> {
    for (key, value) in settings {
        if ["schema", "name", "dependencies"].contains(&key.as_str()) {
            continue;
        }
        let Some((_, keys)) = SETTINGS.iter().find(|(table, _)| table == key) else {
            return Err(format!("corpus.toml: unknown table or key `{key}`"));
        };
        let table = value.as_table().cloned().unwrap_or_default();
        if let Some(wrong) = table.keys().find(|k| !keys.contains(&k.as_str())) {
            return Err(format!(
                "corpus.toml: [{key}] has no key `{wrong}`; it takes {}",
                keys.join(", ")
            ));
        }
    }
    Ok(())
}

/// The categories a corpus's format.md adds: the names in `` `…` `` that
/// start a row of a table headed `Category`.
fn categories(format: &str) -> BTreeSet<String> {
    let mut found = BTreeSet::new();
    let mut inside = false;
    for line in format.lines() {
        let mut cells = line.split('|').map(str::trim).skip(1);
        let first = match line.starts_with('|') {
            true => cells.next().unwrap_or(""),
            false => "",
        };
        if first.is_empty() {
            inside = false;
        } else if first == "Category" {
            inside = true;
        } else if inside && let Some(name) = first.strip_prefix('`') {
            found.extend(name.strip_suffix('`').map(str::to_string));
        }
    }
    found
}

#[cfg(test)]
#[path = "corpus_tests.rs"]
pub(crate) mod tests;
