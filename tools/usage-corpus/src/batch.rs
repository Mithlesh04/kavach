// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! `run --root <folder>`: the cases of a corpus outside this repository,
//! however many. A case is made when a worker takes it and forgotten when
//! its lines are written, so memory doesn't grow with the corpus. What a
//! case came to is also kept in `progress/`, by its file and its number
//! there: a run that was stopped goes on where it was, and a case runs
//! again only when its file, its corpus's settings, a package it uses or
//! `kavach` changed.

use super::corpus::Corpus;
use super::count::{Estimate, estimate, measured, time};
use super::map::quote;
use super::output::{Output, Shards, shard, size, sum, whole_lines};
use super::run::{Done, Options, STATUSES, Status, one, row};
use super::select::{Picked, select};
use super::stages::Ctx;
use std::collections::HashMap;
use std::fs::{File, OpenOptions};
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

/// How many failures standard output lists; `report.txt` has them all.
const MOST_SHOWN: usize = 100;

/// How often the run looks at the space left on the disk.
const LOOK: Duration = Duration::from_secs(20);

/// Raised when the tool makes or judges a case in another way, so results
/// from before don't count.
const RULES: u32 = 1;

/// What every part of a run shares.
struct Batch<'a> {
    corpus: &'a Corpus,
    o: &'a Options,
    ctx: &'a Ctx,
    output: &'a Output,
    picked: &'a [Picked],
    /// The sum of everything but the case file that a result depends on.
    base: String,
    next: Mutex<Next>,
    stop: AtomicBool,
    sink: Mutex<Sink>,
}

/// Where the run is: the next case of which file.
#[derive(Default)]
struct Next {
    file: usize,
    case: usize,
    /// What the file's cases came to before.
    before: HashMap<usize, Status>,
}

/// What the run writes.
struct Sink {
    results: Shards,
    traces: Shards,
    hashes: Shards,
    report: File,
    counts: [usize; STATUSES.len()],
    shown: usize,
    before: usize,
    looked: Instant,
    error: Option<String>,
}

pub(super) fn run(corpus: &Corpus, o: &Options, mut ctx: Ctx) -> ExitCode {
    let fail = |why: String| {
        eprintln!("error: {why}");
        ExitCode::from(2)
    };
    if let Some(why) = corpus.missing().first() {
        return fail(format!(
            "{why}; --map FROM=TO says where it is on this machine"
        ));
    }
    let output = match Output::open(corpus) {
        Ok(output) => output,
        Err(why) => return fail(why),
    };
    let picked = select(corpus, o);
    let (mut all, before) = (Estimate::default(), measured(corpus));
    for p in &picked {
        all += estimate(corpus, p, &before);
    }
    eprintln!(
        "{} cases picked: about {} with --jobs {}, {} on the disk",
        all.cases,
        time(all.ms / o.jobs() as u64),
        o.jobs(),
        size(all.run)
    );
    if let Err(why) = output.room(all.run, corpus.min_free) {
        return fail(why);
    }
    let made = (|| {
        let work = output.cleared("work")?;
        let temp = work.join("tmp");
        let report = output.dir.join("report.txt");
        std::fs::create_dir_all(&temp).map_err(|e| format!("{}: {e}", temp.display()))?;
        std::fs::create_dir_all(output.dir.join("progress")).map_err(|e| e.to_string())?;
        let report = File::create(&report).map_err(|e| format!("{}: {e}", report.display()))?;
        Ok((work, temp, report))
    })();
    let (work, temp, report) = match made {
        Ok(made) => made,
        Err(why) => return fail(why),
    };
    ctx.temp = Some(temp);
    let shards = |kind: &str| Shards::new(output.dir.join(kind), corpus.shard_lines);
    let batch = Batch {
        corpus,
        o,
        ctx: &ctx,
        output: &output,
        picked: &picked,
        base: base(corpus, o, &ctx),
        next: Mutex::default(),
        stop: AtomicBool::new(false),
        sink: Mutex::new(Sink {
            results: shards("results"),
            traces: shards("traces"),
            hashes: shards("hashes"),
            report,
            counts: [0; STATUSES.len()],
            shown: 0,
            before: 0,
            looked: Instant::now(),
            error: None,
        }),
    };
    if let Some(first) = picked.first() {
        held(&batch.next).before = batch.progress(first);
    }
    let start = Instant::now();
    std::thread::scope(|scope| {
        for worker in 0..o.jobs() {
            let (batch, work) = (&batch, &work);
            scope.spawn(move || batch.work(&work.join(worker.to_string())));
        }
    });
    if !o.keep {
        let _ = std::fs::remove_dir_all(&work);
    }
    batch.end(all.cases as usize, start.elapsed())
}

fn held<T>(lock: &Mutex<T>) -> MutexGuard<'_, T> {
    lock.lock().unwrap_or_else(PoisonError::into_inner)
}

impl Batch<'_> {
    /// Takes cases until there are none, each in the folder `dir`.
    fn work(&self, dir: &Path) {
        while let Some((at, n)) = self.take() {
            let case = self.picked[at].file.get(self.corpus, n);
            let start = Instant::now();
            let done = one(self.ctx, self.o.reference, &case, dir);
            let took = start.elapsed();
            let _ = std::fs::remove_dir_all(dir);
            let (trace, hash) = (case.take_trace(), case.hash_sum());
            let mut sink = held(&self.sink);
            let wrote = || -> std::io::Result<()> {
                let end = format!(", \"ms\": {}", took.as_millis());
                sink.results.add(&case.id, &row(&done, &end))?;
                // A dataset teaches what is right: only a passing case's.
                if done.status == Status::Pass && !trace.is_empty() {
                    let lines: Vec<String> = trace.iter().map(|l| quote(l)).collect();
                    let line = format!(
                        "{{\"id\": {}, \"split\": \"{}\", \"trace\": [{}]}}",
                        quote(&case.id),
                        split(self.corpus, &case.id),
                        lines.join(", ")
                    );
                    sink.traces.add(&case.id, &line)?;
                }
                if let Some(hash) = hash {
                    let line = format!(
                        "{{\"id\":{},\"hash\":\"{hash}\",\"machine\":\"{}\"}}",
                        quote(&case.id),
                        machine()
                    );
                    sink.hashes.add(&case.id, &line)?;
                }
                // Last: a run stopped before this runs the case again.
                let path = self.progress_path(&self.picked[at]);
                let mut file = OpenOptions::new().append(true).open(path)?;
                file.write_all(format!("{n} {}\n", done.status.word()).as_bytes())?;
                sink.tell(&done)
            };
            let wrote = wrote();
            self.look(&mut sink, wrote);
        }
    }

    /// Stops the run when a line can't be written or the disk gets full.
    fn look(&self, sink: &mut Sink, wrote: std::io::Result<()>) {
        let mut wrong = wrote.err().map(|e| format!("can't write the results: {e}"));
        if wrong.is_none() && sink.looked.elapsed() > LOOK {
            sink.looked = Instant::now();
            wrong = self.output.room(0, self.corpus.min_free).err();
        }
        if let Some(why) = wrong {
            sink.error = Some(why);
            self.stop.store(true, Ordering::Relaxed);
        }
    }

    /// The next case that has no result yet: its file, and its number
    /// there.
    fn take(&self) -> Option<(usize, usize)> {
        let mut next = held(&self.next);
        loop {
            let picked = self
                .picked
                .get(next.file)
                .filter(|_| !self.stop.load(Ordering::Relaxed))?;
            if next.case >= picked.len() {
                next.file += 1;
                next.case = 0;
                next.before = match self.picked.get(next.file) {
                    Some(picked) => self.progress(picked),
                    None => HashMap::new(),
                };
                continue;
            }
            let n = picked.at(next.case);
            next.case += 1;
            if let Some(&status) = next.before.get(&n) {
                let id = || picked.file.get(self.corpus, n).id;
                held(&self.sink).again(status, id);
                continue;
            }
            return Some((next.file, n));
        }
    }

    /// What the file's cases came to before, when nothing they depend on
    /// changed since; and its progress file open, to add to.
    fn progress(&self, picked: &Picked) -> HashMap<usize, Status> {
        let key =
            sum(format!("{}\n{}\n{}", self.base, picked.file.id, picked.file.text).as_bytes());
        let path = self.progress_path(picked);
        resume(&path, &key).unwrap_or_else(|e| {
            held(&self.sink).error = Some(format!("{}: {e}", path.display()));
            self.stop.store(true, Ordering::Relaxed);
            HashMap::new()
        })
    }

    fn progress_path(&self, picked: &Picked) -> PathBuf {
        let name = format!("{}.txt", &sum(picked.file.id.as_bytes())[..16]);
        self.output.dir.join("progress").join(name)
    }

    /// The counts, `run.json`, and the exit code.
    fn end(self, cases: usize, took: Duration) -> ExitCode {
        let sink = self
            .sink
            .into_inner()
            .unwrap_or_else(PoisonError::into_inner);
        let count = |s: Status| {
            STATUSES
                .iter()
                .position(|t| *t == s)
                .map_or(0, |i| sink.counts[i])
        };
        let counts: Vec<String> = (STATUSES.iter())
            .map(|s| format!("{} {}", count(*s), s.word()))
            .collect();
        let ran: usize = sink.counts.iter().sum();
        println!(
            "{ran} cases: {}{}",
            counts.join(", "),
            match sink.before {
                0 => String::new(),
                n => format!(" ({n} of them from before)"),
            }
        );
        let json: Vec<String> = (STATUSES.iter())
            .map(|s| format!("{}: {}", quote(s.word()), count(*s)))
            .collect();
        let cores = std::thread::available_parallelism().map_or(0, |n| n.get());
        let json = format!(
            "{{\"corpus\": {}, \"kavach\": {}, \"machine\": \"{}\", \"cores\": {cores}, \"jobs\": {}, \"seconds\": {}, \"picked\": {cases}, \"counts\": {{{}}}}}\n",
            quote(&self.corpus.name),
            quote(&self.ctx.kavach.to_string_lossy()),
            machine(),
            self.o.jobs(),
            took.as_secs(),
            json.join(", ")
        );
        let written = std::fs::write(self.output.dir.join("run.json"), json);
        let wrong = (sink.error).or(written.err().map(|e| format!("can't write run.json: {e}")));
        eprintln!("results in {}", self.output.dir.display());
        if let Some(why) = wrong {
            eprintln!(
                "error: stopped after {ran} of {cases} cases: {why}; the same command goes on"
            );
            return ExitCode::from(2);
        }
        ExitCode::from(u8::from(count(Status::Fail) + count(Status::Stale) > 0))
    }
}

impl Sink {
    fn add(&mut self, status: Status) {
        if let Some(i) = STATUSES.iter().position(|s| *s == status) {
            self.counts[i] += 1;
        }
    }

    /// Counts a case, and says it when it needs a look.
    fn tell(&mut self, done: &Done) -> std::io::Result<()> {
        self.add(done.status);
        if done.status == Status::Pass {
            return Ok(());
        }
        let line = format!("{:<7} {}  {}", done.status.word(), done.id, done.reason);
        writeln!(self.report, "{line}")?;
        if matches!(done.status, Status::Fail | Status::Stale) {
            match self.shown {
                n if n < MOST_SHOWN => println!("{line}"),
                MOST_SHOWN => println!("… more in report.txt"),
                _ => {}
            }
            self.shown += 1;
        }
        Ok(())
    }

    /// Counts a case with a result from before.
    fn again(&mut self, status: Status, id: impl Fn() -> String) {
        self.add(status);
        self.before += 1;
        if matches!(status, Status::Fail | Status::Stale) {
            let id = id();
            let shard = shard(&id);
            let line = format!("{:<7} {id}  as before: results/{shard:02x}", status.word());
            let _ = writeln!(self.report, "{line}");
            if self.shown < MOST_SHOWN {
                println!("{line}");
            }
            self.shown += 1;
        }
    }
}

/// A progress file: its key, then one line per case, `<number> <status>`.
/// With another key it starts again.
fn resume(path: &Path, key: &str) -> std::io::Result<HashMap<usize, Status>> {
    let mut file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(path)?;
    whole_lines(&mut file)?;
    let text = super::read(path);
    let mut lines = text.lines();
    if lines.next() != Some(key) {
        let mut file = File::create(path)?;
        file.write_all(format!("{key}\n").as_bytes())?;
        return Ok(HashMap::new());
    }
    let before = lines.filter_map(|line| {
        let (n, word) = line.split_once(' ')?;
        let status = STATUSES.into_iter().find(|s| s.word() == word)?;
        Some((n.parse().ok()?, status))
    });
    Ok(before.collect())
}

/// Everything a result depends on but the case's file: the corpus, the
/// packages, `kavach` with its runtime library, and what the run asks.
fn base(corpus: &Corpus, o: &Options, ctx: &Ctx) -> String {
    let mut text = format!(
        "{RULES} {} {} {} {} {:?} {:?}",
        machine(),
        o.container_ok,
        o.layouts,
        o.reference,
        ctx.only,
        ctx.release
    );
    let folder = ctx.kavach.parent().unwrap_or(Path::new("."));
    for name in super::entries(folder).0 {
        let path = folder.join(&name);
        if (path == ctx.kavach || name.contains("kavach_native"))
            && let Ok(about) = std::fs::metadata(&path)
        {
            text.push_str(&format!(
                "\n{name} {} {:?}",
                about.len(),
                about.modified().ok()
            ));
        }
    }
    text.push_str(&corpus.sum());
    sum(text.as_bytes())
}

/// `linux-x86_64`.
fn machine() -> String {
    format!("{}-{}", std::env::consts::OS, std::env::consts::ARCH)
}

/// `train` or `eval`: by the hash of the ID, so a case stays where it is.
pub(super) fn split(corpus: &Corpus, id: &str) -> &'static str {
    match shard(id) < corpus.eval_below {
        true => "eval",
        false => "train",
    }
}

#[cfg(test)]
#[path = "batch_tests.rs"]
mod tests;
