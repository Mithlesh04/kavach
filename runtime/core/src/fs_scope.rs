// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Folders that file access is kept inside (`uses Fs("./data")`, spec
//! 8.1), programs that may be run (`uses Process("git")`, 14.23), and the
//! host and port of `uses Net(host:, port:)` (8.1): one check for the
//! interpreter and native code. Each call of a function so
//! narrowed adds its [`Scope`] while it runs; a task keeps its spawner's.
//!
//! A path is turned into the absolute path it really names: the part that
//! exists is resolved by the operating system, so `..` and symbolic links
//! are followed, and the part that doesn't exist yet (a file about to be
//! written) is added after it. A path is inside a folder when the folder,
//! resolved the same way, starts it.

mod provided;

pub use crate::GpuPlace;
use crate::seeded::Seeded;
use crate::trace::{Finished, SpanId};
pub use provided::{Provided, provided};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// The absolute path `path` names, `..` and symbolic links resolved as far
/// as the path exists.
pub fn resolve(path: &str) -> PathBuf {
    let p = Path::new(path);
    let abs = if p.is_absolute() {
        p.to_path_buf()
    } else {
        std::env::current_dir().unwrap_or_default().join(p)
    };
    let parts: Vec<Component> = abs.components().collect();
    for n in (1..=parts.len()).rev() {
        let existing: PathBuf = parts[..n].iter().collect();
        if let Ok(mut out) = existing.canonicalize() {
            for c in &parts[n..] {
                match c {
                    Component::ParentDir => {
                        out.pop();
                    }
                    Component::Normal(name) => out.push(name),
                    _ => {}
                }
            }
            return out;
        }
    }
    abs
}

/// What one narrowed `uses` allows while its function runs, or what a
/// block given to a call set up (spec 4.8).
#[derive(Clone, Debug)]
pub enum Scope {
    /// `Fs("./data")`, `resolve`d.
    Folder(PathBuf),
    /// `Process("git")`, as written.
    Program(String),
    /// `Net(host: "api.stripe.com", port: 443)`: the host as written and
    /// the port; `None` allows any.
    Host {
        host: Option<String>,
        port: Option<u16>,
    },
    /// `log.span(name) { … }` (14.12): the span, its parent, its name and
    /// when it started.
    Span {
        id: SpanId,
        parent: Option<u64>,
        name: String,
        start_nanos: u128,
    },
    /// `random.seeded(seed) { … }` (14.15): the task's generator there.
    Seeded(Arc<Mutex<Seeded>>),
    /// `on cores(n) x`, `on cpu x`, `on gpu(n) x` and `gpu.on(d) { … }`
    /// (spec 4.9, 15.6): at most `cores` cores (0: no cap), and where the
    /// GPU work goes.
    Place { cores: usize, gpu: GpuPlace },
    /// `provide T = value { … }` (spec 3.12), in native code.
    Provided(Provided),
    /// The `Random` fake (spec 11.5) of a task native code spawned under
    /// `kavach test`: its generator's state, seeded from its spawner's.
    RandomFake(u64),
}

/// Where the code runs now: the fewest cores an `on cores(n)` around it
/// allows (0: no cap), and the innermost GPU choice around it.
pub fn place(scopes: &[Scope]) -> (usize, GpuPlace) {
    let (mut most, mut gpu) = (0, GpuPlace::Any);
    for s in scopes {
        if let Scope::Place { cores, gpu: g } = s {
            if *cores > 0 && (most == 0 || *cores < most) {
                most = *cores;
            }
            if *g != GpuPlace::Any {
                gpu = *g;
            }
        }
    }
    (most, gpu)
}

/// The span the code runs in, if any.
pub fn current_span(scopes: &[Scope]) -> Option<SpanId> {
    scopes.iter().rev().find_map(|s| match s {
        Scope::Span { id, .. } => Some(*id),
        _ => None,
    })
}

/// A new span named `name`: the child of the current one, or of `remote`
/// (a `traceparent` a request brought) when there is none.
pub fn span(scopes: &[Scope], name: &str, remote: Option<SpanId>) -> Scope {
    let parent = current_span(scopes).or(remote);
    let id = crate::trace::child_of(parent);
    crate::profiler::begin(id.span, name);
    Scope::Span {
        id,
        parent: parent.map(|p| p.span),
        name: name.to_string(),
        start_nanos: crate::trace::now_nanos(),
    }
}

/// Renames the innermost span to `name` (`log.name_span`, spec 14.12);
/// `false` outside a span.
pub fn rename_span(scopes: &mut [Scope], name: &str) -> bool {
    match scopes
        .iter_mut()
        .rev()
        .find(|s| matches!(s, Scope::Span { .. }))
    {
        Some(Scope::Span { name: old, .. }) => {
            *old = name.to_string();
            true
        }
        _ => false,
    }
}

/// What a task spawned here keeps: all but the seeds, which belong to the
/// task that runs their block, and the `Random` fake, which each task
/// has its own of.
pub fn inherited(scopes: &[Scope]) -> Vec<Scope> {
    (scopes.iter())
        .filter(|s| !matches!(s, Scope::Seeded(_) | Scope::RandomFake(_)))
        .cloned()
        .collect()
}

/// 64 bits from the innermost `random.seeded` block, if the code is in one.
pub fn seeded_bits(scopes: &[Scope]) -> Option<u64> {
    scopes.iter().rev().find_map(|s| match s {
        Scope::Seeded(g) => Some(g.lock().unwrap_or_else(|e| e.into_inner()).next_u64()),
        _ => None,
    })
}

/// Ends the scopes above `depth`: gives the spans among them, ended now,
/// marked with `error` when their block failed.
pub fn leave(scopes: &mut Vec<Scope>, depth: usize, error: Option<&str>) -> Vec<Finished> {
    let end_nanos = crate::trace::now_nanos();
    let gone = scopes.split_off(depth.min(scopes.len()));
    let ended: Vec<Finished> = gone
        .into_iter()
        .rev()
        .filter_map(|s| match s {
            Scope::Span {
                id,
                parent,
                name,
                start_nanos,
            } => Some(Finished {
                name,
                id,
                parent,
                start_nanos,
                end_nanos,
                error: error.map(str::to_string),
            }),
            _ => None,
        })
        .collect();
    // To the Chrome trace too, when `KAVACH_TRACE` names one, and to a
    // live profiler (14.12).
    crate::chrome_trace::write(&ended);
    for span in &ended {
        crate::profiler::end(span.id.span);
    }
    ended
}

/// Whether `path` is inside every folder of `scopes`.
pub fn inside(scopes: &[Scope], path: &str) -> bool {
    let mut folders = scopes.iter().filter_map(|s| match s {
        Scope::Folder(f) => Some(f),
        _ => None,
    });
    let Some(first) = folders.next() else {
        return true;
    };
    let p = resolve(path);
    p.starts_with(first) && folders.all(|f| p.starts_with(f))
}

/// Whether `program` is each program of `scopes`: a name matches only the
/// same name, a path only the same path (spec 14.23).
pub fn may_run(scopes: &[Scope], program: &str) -> bool {
    scopes.iter().all(|s| match s {
        Scope::Program(p) => p == program,
        _ => true,
    })
}

/// The `Net(…)` scope written as text, `host:port` with either part
/// empty for any, as native code is given it.
pub fn host_scope(text: &str) -> Scope {
    let (host, port) = text.rsplit_once(':').unwrap_or((text, ""));
    Scope::Host {
        host: (!host.is_empty()).then(|| host.to_string()),
        port: port.parse().ok(),
    }
}

/// A host without the brackets of an IPv6 address.
fn bare(host: &str) -> &str {
    (host.strip_prefix('[').and_then(|h| h.strip_suffix(']'))).unwrap_or(host)
}

/// Whether `address` (`host:port`) has the host and port of each
/// `Net(…)` of `scopes`: hosts compared as text, ignoring case, not
/// looked up (spec 8.1).
pub fn may_reach(scopes: &[Scope], address: &str) -> bool {
    let (h, p) = address.rsplit_once(':').unwrap_or((address, ""));
    scopes.iter().all(|s| match s {
        Scope::Host { host, port } => {
            host.as_deref()
                .is_none_or(|w| bare(w).eq_ignore_ascii_case(bare(h)))
                && port.is_none_or(|w| p.parse::<u16>() == Ok(w))
        }
        _ => true,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_stay_inside_their_folder() {
        let base = std::env::temp_dir().join(format!("kavach-scope-{}", std::process::id()));
        let data = base.join("data");
        std::fs::create_dir_all(data.join("inner")).unwrap();
        let scopes = [Scope::Folder(resolve(data.to_str().unwrap()))];
        let at = |rest: &str| format!("{}/{rest}", data.display());
        assert!(inside(&scopes, &at("a.txt")));
        assert!(inside(&scopes, &at("inner/../b.txt")));
        assert!(inside(&scopes, &at("new/folder/c.txt")));
        assert!(!inside(&scopes, &at("../secrets.txt")));
        assert!(!inside(&scopes, &at("inner/../../x")));
        assert!(!inside(&scopes, &at("new/../../y")));
        // Folders nest: a path must be in all of them.
        let both = [scopes[0].clone(), Scope::Folder(resolve(&at("inner")))];
        assert!(inside(&both, &at("inner/d.txt")));
        assert!(!inside(&both, &at("e.txt")));
        // A program's name narrows nothing about files.
        let named = [scopes[0].clone(), Scope::Program("git".into())];
        assert!(inside(&named, &at("a.txt")));
        std::fs::remove_dir_all(&base).unwrap();
    }

    #[test]
    fn programs_nest_and_each_must_match() {
        let named = |n: &[&str]| {
            n.iter()
                .map(|s| Scope::Program(s.to_string()))
                .collect::<Vec<_>>()
        };
        assert!(may_run(&[], "git"));
        assert!(may_run(&named(&["git"]), "git"));
        assert!(!may_run(&named(&["git"]), "/usr/bin/git"));
        assert!(!may_run(&named(&["git", "make"]), "git"));
        assert!(may_run(&[Scope::Folder(PathBuf::from("/data"))], "git"));
    }

    #[test]
    fn addresses_keep_to_each_host_and_port() {
        let table: [(&str, &str, bool); 9] = [
            ("api.stripe.com:", "api.stripe.com:443", true),
            ("api.stripe.com:", "API.Stripe.com:80", true),
            ("api.stripe.com:", "evil.example:443", false),
            (":8080", "0.0.0.0:8080", true),
            (":8080", "127.0.0.1:0", false),
            ("127.0.0.1:5432", "127.0.0.1:5432", true),
            ("127.0.0.1:5432", "localhost:5432", false),
            ("::1:", "[::1]:9000", true),
            ("[::1]:9000", "[::1]:9001", false),
        ];
        for (scope, address, allowed) in table {
            assert_eq!(
                may_reach(&[host_scope(scope)], address),
                allowed,
                "{scope} {address}"
            );
        }
        // They nest: an address must match both.
        let both = [host_scope("127.0.0.1:"), host_scope(":9000")];
        assert!(may_reach(&both, "127.0.0.1:9000"));
        assert!(!may_reach(&both, "127.0.0.1:9001"));
        assert!(may_reach(&[Scope::Program("git".into())], "x:1"));
    }
}
