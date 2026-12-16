// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Which cases of a corpus `run`, `count` and `export` take: those the
//! IDs, `--spec` and `--find` name, at most `--seeds` numbers of each
//! range axis, or `--sample` cases spread over the files. Only numbers
//! are kept, never the cases.

use super::corpus::Corpus;
use super::run::Options;
use super::runcase::RunCase;
use super::source::CaseFile;

/// A file of cases and the ones taken.
pub(super) struct Picked {
    pub(super) file: CaseFile,
    numbers: Numbers,
}

enum Numbers {
    /// Every case, with at most this many numbers of each range axis.
    All(usize),
    Some(Vec<usize>),
}

impl Picked {
    pub(super) fn len(&self) -> usize {
        match &self.numbers {
            Numbers::All(seeds) => self.file.len(*seeds),
            Numbers::Some(list) => list.len(),
        }
    }

    /// The number, in the file, of the `k`th case taken.
    pub(super) fn at(&self, k: usize) -> usize {
        match &self.numbers {
            Numbers::All(seeds) => self.file.at(k, *seeds),
            Numbers::Some(list) => list[k],
        }
    }

    /// How many cases taken in a row differ only in a range's number.
    pub(super) fn alike(&self) -> usize {
        match &self.numbers {
            Numbers::All(seeds) => self.file.alike(*seeds).max(1),
            Numbers::Some(_) => 1,
        }
    }
}

/// The files with cases taken, in the corpus's order. With nothing named,
/// every case.
pub(super) fn select(corpus: &Corpus, o: &Options) -> Vec<Picked> {
    let seeds = o.seeds.unwrap_or(usize::MAX);
    let everything = o.specs.is_empty() && o.finds.is_empty() && o.ids.is_empty();
    let mut picked: Vec<Picked> = Vec::new();
    for file in CaseFile::all(corpus) {
        let whole = |id: &String| file.id == *id || file.id.starts_with(&format!("{id}/"));
        let inside = |id: &String| id.starts_with(&format!("{}#", file.id));
        let numbers = if everything || o.ids.iter().any(whole) {
            Numbers::All(seeds)
        } else if !o.specs.is_empty() || !o.finds.is_empty() || o.ids.iter().any(inside) {
            let kept = (0..file.len(seeds)).map(|n| file.at(n, seeds));
            Numbers::Some(kept.filter(|&n| picks(o, &file.get(corpus, n))).collect())
        } else {
            continue;
        };
        let found = Picked { file, numbers };
        if found.len() > 0 {
            picked.push(found);
        }
    }
    match o.sample {
        Some(most) => sample(picked, most),
        None => picked,
    }
}

/// At most `most` cases: one of each file, then a second of each, and so
/// on, those of one file spread evenly over it. With more files than
/// cases, files spread evenly over the corpus.
fn sample(mut picked: Vec<Picked>, most: usize) -> Vec<Picked> {
    if picked.len() > most {
        let files = picked.len();
        let keep: Vec<usize> = (0..most).map(|i| i * files / most).collect();
        let mut n = 0;
        picked.retain(|_| {
            n += 1;
            keep.binary_search(&(n - 1)).is_ok()
        });
    }
    let sizes: Vec<usize> = picked.iter().map(Picked::len).collect();
    let mut quotas = vec![0; sizes.len()];
    let mut left = most;
    while left > 0 && quotas.iter().zip(&sizes).any(|(q, s)| q < s) {
        for (quota, size) in quotas.iter_mut().zip(&sizes) {
            if left > 0 && *quota < *size {
                *quota += 1;
                left -= 1;
            }
        }
    }
    for (p, (quota, size)) in picked.iter_mut().zip(quotas.into_iter().zip(sizes)) {
        p.numbers = Numbers::Some((0..quota).map(|j| p.at(j * size / quota)).collect());
    }
    picked
}

/// Whether the options name this case.
pub(super) fn picks(o: &Options, c: &RunCase) -> bool {
    let specs = c.get("Spec").split(',').map(str::trim).collect::<Vec<_>>();
    let by_spec = (o.specs.iter()).any(|want| {
        specs
            .iter()
            .any(|s| s == want || s.starts_with(&format!("{want}.")))
    });
    let by_item = (o.finds.iter()).any(|item| {
        super::find::listed(c.get("Item"), item) || super::find::listed(c.get("Uses"), item)
    });
    let by_id = (o.ids.iter()).any(|id| {
        c.id == *id || c.id.starts_with(&format!("{id}/")) || c.id.starts_with(&format!("{id}#"))
    });
    by_spec || by_item || by_id
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::corpus::tests::Temp;
    use crate::run::options;

    /// Three files: one case, a table of 2 and a matrix of 2 × 100.
    fn corpus(t: &Temp) -> Corpus {
        t.write("tests/project.toml", "[package]\n");
        t.write(
            "tests/a/one/basic-x.kav",
            "// Item: a.one\n// Spec: guide 2\n",
        );
        t.write(
            "tests/a/two/edges.cases.toml",
            "item = \"a.{f}\"\ntemplate = \"x\"\ncolumns = [\"f\"]\nrows = [[\"sin\"], [\"cos\"]]\n",
        );
        t.write(
            "tests/b/three/scale.matrix.toml",
            "item = \"b\"\ntemplate = \"x\"\n[axes]\nk = [\"p\", \"q\"]\nseed = { range = [0, 100] }\n",
        );
        Corpus::open(&t.0.join("tests"), &Default::default()).unwrap()
    }

    fn ids(corpus: &Corpus, args: &[&str]) -> Vec<String> {
        let picked = select(corpus, &options(args).unwrap());
        (picked.iter())
            .flat_map(|p| (0..p.len()).map(|k| p.file.get(corpus, p.at(k)).id))
            .collect()
    }

    #[test]
    fn cases_are_taken_by_name_seeds_and_sample() {
        let t = Temp::new("select");
        let corpus = corpus(&t);
        for (args, want) in [
            (
                vec!["a"],
                vec!["a/one/basic-x", "a/two/edges#sin", "a/two/edges#cos"],
            ),
            (vec!["a/two/edges#cos"], vec!["a/two/edges#cos"]),
            (vec!["--spec", "guide 2"], vec!["a/one/basic-x"]),
            (vec!["--find", "a.cos"], vec!["a/two/edges#cos"]),
            (
                vec!["b/three/scale#k=q,seed=99"],
                vec!["b/three/scale#k=q,seed=99"],
            ),
            (
                vec!["b", "--seeds", "2"],
                vec![
                    "b/three/scale#k=p,seed=0",
                    "b/three/scale#k=p,seed=1",
                    "b/three/scale#k=q,seed=0",
                    "b/three/scale#k=q,seed=1",
                ],
            ),
            // One of each file, then the rest from the ones with more.
            (
                vec!["--sample", "6", "--seeds", "10"],
                vec![
                    "a/one/basic-x",
                    "a/two/edges#sin",
                    "a/two/edges#cos",
                    "b/three/scale#k=p,seed=0",
                    "b/three/scale#k=p,seed=6",
                    "b/three/scale#k=q,seed=3",
                ],
            ),
            (
                vec!["--sample", "2"],
                vec!["a/one/basic-x", "a/two/edges#sin"],
            ),
        ] {
            assert_eq!(ids(&corpus, &args), want, "{args:?}");
        }
        assert_eq!(ids(&corpus, &["b"]).len(), 200);
        assert_eq!(ids(&corpus, &["--sample", "999", "--seeds", "1"]).len(), 5);
    }
}
