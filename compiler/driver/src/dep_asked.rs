// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Who asked for a dependency, and from where (spec 10.12): a package
//! that several others name is used once, the project's entry first.

use crate::deps::Package;
use std::path::{Component, Path, PathBuf};

/// Where a dependency comes from.
#[derive(Clone, Debug, PartialEq)]
pub(crate) enum From {
    Path(PathBuf),
    /// The repository, the tag, branch or commit asked for, and the
    /// package's folder in it (`dir`).
    Git(String, Option<(String, String)>, Option<String>),
}

/// The package whose entry names a dependency, and what it may use.
#[derive(Clone)]
pub(crate) struct Above {
    pub name: String,
    pub granted: Vec<String>,
    pub allow_unsafe: bool,
}

/// The first entry that named a package.
pub(crate) struct Asked {
    pub name: String,
    pub from: From,
    /// The dependency it is in; `None` for the project's own.
    pub by: Option<String>,
}

impl Asked {
    /// Whether the git entry `from` of the package `by` is content with
    /// the one found first; if not, why.
    pub fn again(&self, from: &From, by: &str) -> Result<(), String> {
        let (From::Git(url, want, dir), From::Git(url2, want2, dir2)) = (&self.from, from) else {
            return Err(self.two(from));
        };
        if bare(url) != bare(url2) || dir != dir2 {
            return Err(self.two(from));
        }
        match &self.by {
            Some(first) if want != want2 => Err(format!(
                "`{first}` uses `{0}` at {1}, and `{by}` at {2}: name the one to use in the project's `[dependencies]` (spec 10.12)",
                self.name,
                version(want),
                version(want2)
            )),
            _ => Ok(()),
        }
    }

    fn two(&self, from: &From) -> String {
        format!(
            "two packages are named `{}` ({} and {}): rename one in its `[dependencies]`",
            self.name,
            self.from.shown(),
            from.shown()
        )
    }
}

impl From {
    fn shown(&self) -> String {
        match self {
            From::Path(p) => p.display().to_string(),
            From::Git(url, _, None) => url.clone(),
            From::Git(url, _, Some(dir)) => format!("{url}, folder {dir}"),
        }
    }
}

/// `https://host/money.git` and `https://host/money/` are one repository.
fn bare(url: &str) -> &str {
    let url = url.trim_end_matches('/');
    url.strip_suffix(".git").unwrap_or(url)
}

fn version(want: &Option<(String, String)>) -> String {
    match want {
        Some((kind, name)) => format!("{kind} `{name}`"),
        None => "its default branch".to_string(),
    }
}

/// `path`, written in the package fetched to `from` (one of `found`), as
/// the package of the same repository it names: `git` and `dir` at the
/// commit `from` was fetched at (spec 10.12). A folder outside the
/// repository is refused, as no fetched package reads this computer's.
pub(crate) fn in_repository(
    home: &Path,
    found: &[Package],
    from: &Path,
    path: &Path,
    name: &str,
) -> Result<From, String> {
    let outside = || {
        format!(
            "dependency `{name}` of {} is a folder outside its repository ({}): a fetched package can't name one (spec 10.12)",
            from.display(),
            path.display()
        )
    };
    let owner = found.iter().find(|p| p.root == from);
    let Some((git, repository)) = owner.and_then(|p| {
        Some((
            p.git.as_ref()?,
            crate::git_fetch::repository(home, &p.root)?,
        ))
    }) else {
        return Err(outside());
    };
    // `../core` is read as written: the folder may not be there.
    let mut at = PathBuf::new();
    for part in path.components() {
        match part {
            Component::ParentDir => {
                at.pop();
            }
            Component::CurDir => {}
            part => at.push(part),
        }
    }
    let inside = at.strip_prefix(&repository).map_err(|_| outside())?;
    let parts: Vec<String> = (inside.components())
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    let dir = (!parts.is_empty()).then(|| parts.join("/"));
    let commit = Some(("rev".to_string(), git.commit.clone()));
    Ok(From::Git(git.url.clone(), commit, dir))
}
