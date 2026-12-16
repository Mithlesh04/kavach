// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The case files of a corpus, each read once and its cases made one at
//! a time: a hand-written case is one, a table one per row, a matrix one
//! per combination. A case's number in its file never changes while the
//! file stays the same, so a run can remember what it did.

use super::case::{self, Row};
use super::corpus::Corpus;
use super::matrix::Combos;
use super::runcase::{self, RunCase};
use std::path::Path;
use toml::{Table, Value};

enum Cases {
    Lone,
    Rows(Table, Vec<Row>),
    Matrix(Box<Combos>, Runs),
}

/// A matrix's `[run]` axes.
struct Runs {
    cores: Vec<Option<String>>,
    repeat: usize,
}

/// One file of cases.
pub(super) struct CaseFile {
    /// The file's path without its extension: where its cases' IDs start.
    pub(super) id: String,
    /// The file, from the repository's folder in the repository's own
    /// corpus, else from the corpus's.
    pub(super) name: String,
    pub(super) text: String,
    cases: Cases,
}

impl CaseFile {
    /// The case file at `path`; none for any other file, the reason for
    /// one that can't be read.
    pub(super) fn open(corpus: &Corpus, path: &Path) -> Option<Result<CaseFile, String>> {
        let rel = super::rel(&corpus.root, path);
        let ext = case::EXTENSIONS.iter().find(|e| rel.ends_with(**e))?;
        let id = rel[..rel.len() - ext.len()].to_string();
        let text = super::read(path);
        let name = match corpus.own {
            true => format!("tests/usage/{rel}"),
            false => rel,
        };
        if *ext == ".kav" {
            let cases = Cases::Lone;
            return Some(Ok(CaseFile {
                id,
                name,
                text,
                cases,
            }));
        }
        let table = match case::parse(&text) {
            Ok(table) => table,
            Err(_) => {
                return Some(Err(format!(
                    "{name} can't be read; `kavach-usage-corpus check` says why"
                )));
            }
        };
        let cases = if *ext == ".cases.toml" {
            let rows = case::rows(&table, &corpus.values);
            Cases::Rows(table, rows)
        } else {
            let combos = Combos::read(&text, &table, &corpus.values);
            Cases::Matrix(Box::new(combos), Runs::read(&table))
        };
        Some(Ok(CaseFile {
            id,
            name,
            text,
            cases,
        }))
    }

    /// Every case file of the corpus, in order; one that can't be read is
    /// said on standard error.
    pub(super) fn all(corpus: &Corpus) -> impl Iterator<Item = CaseFile> + '_ {
        (corpus.files().into_iter()).filter_map(|path| match CaseFile::open(corpus, &path)? {
            Ok(file) => Some(file),
            Err(why) => {
                eprintln!("warning: {why}");
                None
            }
        })
    }

    /// How many cases the file has, with at most `seeds` numbers of each
    /// range axis.
    pub(super) fn len(&self, seeds: usize) -> usize {
        match &self.cases {
            Cases::Lone => 1,
            Cases::Rows(_, rows) => rows.len(),
            Cases::Matrix(combos, _) => combos.len(seeds),
        }
    }

    /// How many cases in a row differ only in a range axis's number.
    pub(super) fn alike(&self, seeds: usize) -> usize {
        match &self.cases {
            Cases::Matrix(combos, _) => combos.each(seeds),
            _ => 1,
        }
    }

    /// The number, in the whole file, of the `n`th case of those with at
    /// most `seeds` numbers of each range axis.
    pub(super) fn at(&self, n: usize, seeds: usize) -> usize {
        match &self.cases {
            Cases::Matrix(combos, _) => combos.at(n, seeds),
            _ => n,
        }
    }

    /// The file's `n`th case, ready to run.
    pub(super) fn get(&self, corpus: &Corpus, n: usize) -> RunCase {
        let mut case = match &self.cases {
            Cases::Lone => runcase::parse(&self.id, &self.name, &self.text, corpus.is_project()),
            Cases::Rows(table, rows) => self.row(table, &rows[n]),
            Cases::Matrix(combos, runs) => {
                let (table, row) = combos.get(n);
                let mut case = self.row(&table, &row);
                case.cores = runs.cores.clone();
                case.repeat = runs.repeat;
                case
            }
        };
        corpus.prepare(&mut case);
        case
    }

    fn row(&self, table: &Table, row: &Row) -> RunCase {
        let program = super::show::expand(table, row);
        runcase::parse(
            &format!("{}#{}", self.id, row.id),
            &self.name,
            &program,
            true,
        )
    }
}

impl Runs {
    fn read(table: &Table) -> Runs {
        let run = table.get("run").and_then(Value::as_table);
        let cores = match run.and_then(|r| r.get("cores")).and_then(Value::as_array) {
            Some(list) => list
                .iter()
                .map(|v| Some(case::text(v)).filter(|n| n != "all"))
                .collect(),
            None => vec![None],
        };
        let repeat = run
            .and_then(|r| r.get("repeat"))
            .and_then(Value::as_integer)
            .unwrap_or(1);
        Runs {
            cores,
            repeat: usize::try_from(repeat).unwrap_or(1),
        }
    }
}
