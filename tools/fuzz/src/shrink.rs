// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Makes a program that shows a difference smaller, keeping the
//! difference: whole blocks first (a function, a loop, an `if`), then
//! runs of lines, halving their length down to one line, again while
//! something goes.

/// The smallest program found from `src` for which `still` holds, trying
/// at most `tries` candidates.
pub fn shrink(src: &str, tries: usize, mut still: impl FnMut(&str) -> bool) -> String {
    // Empty lines go first, unchecked: generated programs have no text
    // over several lines.
    let mut lines: Vec<String> = src
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect();
    let mut left = tries;
    let mut attempt = |cand: &[String], left: &mut usize| -> bool {
        if *left == 0 {
            return false;
        }
        *left -= 1;
        still(&(cand.join("\n") + "\n"))
    };
    // Each removal may make another possible: go on while one works.
    let mut changed = true;
    while changed && left > 0 {
        changed = false;
        // Blocks: a line ending in `{` up to the line that closes it.
        let mut i = 0;
        while i < lines.len() {
            if let Some(end) = closing(&lines, i) {
                let cand = without(&lines, i, end + 1);
                if attempt(&cand, &mut left) {
                    (lines, changed) = (cand, true);
                    continue;
                }
            }
            i += 1;
        }
        // Runs of lines.
        let mut size = (lines.len() / 2).max(1);
        loop {
            let mut i = 0;
            while i < lines.len() {
                let cand = without(&lines, i, (i + size).min(lines.len()));
                if attempt(&cand, &mut left) {
                    (lines, changed) = (cand, true);
                } else {
                    i += size;
                }
            }
            if size == 1 {
                break;
            }
            size /= 2;
        }
    }
    lines.join("\n") + "\n"
}

fn without(lines: &[String], from: usize, to: usize) -> Vec<String> {
    lines[..from].iter().chain(&lines[to..]).cloned().collect()
}

/// The line that closes the block line `i` opens, if it opens one.
fn closing(lines: &[String], i: usize) -> Option<usize> {
    if !lines[i].trim_end().ends_with('{') {
        return None;
    }
    let mut depth = 0i64;
    for (j, l) in lines.iter().enumerate().skip(i) {
        depth += l.matches('{').count() as i64 - l.matches('}').count() as i64;
        if depth <= 0 {
            return Some(j);
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::shrink;

    #[test]
    fn keeps_only_what_the_difference_needs() {
        let src =
            "fn a() {\n    x\n}\nfn main() {\n    keep\n    y\n    if c {\n        z\n    }\n}\n";
        let small = shrink(src, 1000, |s| {
            s.contains("keep") && s.matches('{').count() == s.matches('}').count()
        });
        assert_eq!(small, "fn main() {\n    keep\n}\n");
    }

    #[test]
    fn stops_after_its_tries() {
        let src = "a\nb\nc\nd\n";
        let mut n = 0;
        let out = shrink(src, 2, |_| {
            n += 1;
            false
        });
        assert_eq!((n, out.as_str()), (2, src));
    }
}
