// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Every shader checked while the program is built (spec 14.24, decision
//! 0216): each pipeline's module and each GPU op's kernel, as [`attach`]
//! wrote them, is read and validated by `naga`, the same checks `wgpu`
//! makes when the program runs. A shader it refuses is a build error at
//! the Kavach line that made it, instead of a failure while a frame is
//! drawn. So is a pipeline whose shaders couldn't be written.
//!
//! [`attach`]: crate::attach

use kavach_kir::{ExprKind, Program, RtOp, walk};

/// A shader `kavach build` refuses: the Kavach line that made it, what it
/// is, and why.
#[derive(Debug, Clone, PartialEq)]
pub struct Refused {
    /// The line in the program's whole source, as KIR counts lines.
    pub line: u32,
    /// `"pipeline"` or `"kernel"`.
    pub what: &'static str,
    pub reason: String,
}

/// The shaders of `program`, after [`attach`](crate::attach), that `naga`
/// refuses, each once, in the order of the program's functions. A `map`
/// whose kernel couldn't be written runs on the CPU (spec 15.2): its
/// empty text is no error.
pub fn check(program: &Program) -> Vec<Refused> {
    let mut seen = std::collections::HashSet::new();
    let mut out = Vec::new();
    for f in &program.functions {
        walk::any_in_block(&f.body, &mut |e| {
            let ExprKind::Rt(op, args) = &e.kind else {
                return false;
            };
            let what = match op {
                RtOp::DrawPipeline => "pipeline",
                _ if crate::kernel_key(e).is_some() => "kernel",
                _ => return false,
            };
            let Some(ExprKind::Str(text)) = args.get(2).map(|a| &a.kind) else {
                return false;
            };
            if !seen.insert(text.clone()) {
                return false;
            }
            let reason = match (what, text.is_empty()) {
                ("pipeline", true) => Some("its shaders couldn't be written for the GPU".into()),
                (_, true) => None,
                _ => refused(text),
            };
            if let Some(reason) = reason {
                out.push(Refused {
                    line: program.written(e.line),
                    what,
                    reason,
                });
            }
            false
        });
    }
    out
}

/// Why `naga` refuses WGSL module `text`, or `None` when it is valid for
/// a GPU with none of `wgpu`'s optional features, as `runtime/gpu` opens
/// one, but those its header says it needs (`// needs subgroups`, `//
/// needs atomics64`), which `gpu.features()` lists (spec 15.8), and a
/// fragment fn's list of textures (spec 15.3), which needs its own.
pub fn refused(text: &str) -> Option<String> {
    use naga::valid::Capabilities;
    let module = match naga::front::wgsl::parse_str(text) {
        Ok(m) => m,
        Err(e) => return Some(e.message().to_string()),
    };
    let flags = naga::valid::ValidationFlags::all();
    let header: Vec<&str> = text.lines().take_while(|l| l.starts_with("//")).collect();
    let mut caps = Capabilities::default();
    if header.contains(&crate::subgroup::NEEDS) {
        caps |= Capabilities::SUBGROUP;
    }
    if header.contains(&crate::wide::NEEDS) {
        caps |= Capabilities::SHADER_INT64 | Capabilities::SHADER_INT64_ATOMIC_ALL_OPS;
    }
    if text.contains("binding_array<") {
        caps |= Capabilities::TEXTURE_AND_SAMPLER_BINDING_ARRAY
            | Capabilities::TEXTURE_AND_SAMPLER_BINDING_ARRAY_NON_UNIFORM_INDEXING;
    }
    match naga::valid::Validator::new(flags, caps).validate(&module) {
        Ok(_) => None,
        Err(e) => {
            // The error and its causes: "Function [2] 'f3' is invalid: …".
            let mut reason = e.as_inner().to_string();
            let mut cause = std::error::Error::source(e.as_inner());
            while let Some(c) = cause {
                reason.push_str(": ");
                reason.push_str(&c.to_string());
                cause = c.source();
            }
            Some(reason)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Refused, check};
    use kavach_kir::{ExprKind, Program, RtOp, walk};

    /// `src` lowered, with its shaders attached, or `None` when it has
    /// errors or the native compiler doesn't take it.
    fn attached(src: &str) -> Option<Program> {
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        if c.has_errors() {
            return None;
        }
        let mut program = kavach_lower::lower(&c).ok()?;
        crate::attach(&mut program);
        Some(program)
    }

    /// The 1-based line of the first `needle` in `src`.
    fn line_of(src: &str, needle: &str) -> u32 {
        let at = src.find(needle).expect(needle);
        src[..at].matches('\n').count() as u32 + 1
    }

    /// Changes the text of the first shader `op` holds with `change`.
    fn change_first(program: &mut Program, op: RtOp, change: impl Fn(&str) -> String) {
        let mut done = false;
        for f in &mut program.functions {
            walk::exprs_mut(&mut f.body, &mut |e| {
                if let ExprKind::Rt(o, args) = &mut e.kind
                    && *o == op
                    && !done
                    && let Some(ExprKind::Str(text)) = args.get_mut(2).map(|a| &mut a.kind)
                {
                    *text = change(text);
                    done = true;
                }
            });
        }
        assert!(done, "no {op:?}");
    }

    /// Every shader of the GPU chapters' conformance tests is valid.
    #[test]
    fn the_conformance_tests_shaders_are_valid() {
        let root = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../tests/conformance/");
        let mut checked = 0;
        for (dir, prefix) in [("15-gpu", ""), ("14-standard-library", "gpu-")] {
            let mut paths: Vec<_> = std::fs::read_dir(format!("{root}{dir}"))
                .unwrap()
                .map(|e| e.unwrap().path())
                .filter(|p| p.extension().is_some_and(|x| x == "kav"))
                .filter(|p| p.file_name().unwrap().to_string_lossy().starts_with(prefix))
                .collect();
            paths.sort();
            for path in paths {
                let src = std::fs::read_to_string(&path).unwrap();
                let Some(program) = attached(&src) else {
                    continue;
                };
                assert_eq!(check(&program), Vec::<Refused>::new(), "{}", path.display());
                checked += 1;
            }
        }
        assert!(checked > 40, "only {checked} programs checked");
    }

    const MASKED: &str =
        include_str!("../../../../tests/conformance/14-standard-library/gpu-mask-limits-draws.kav");

    #[test]
    fn a_broken_pipeline_is_refused_at_its_line() {
        let mut program = attached(MASKED).unwrap();
        change_first(&mut program, RtOp::DrawPipeline, |t| {
            t.replacen("return o;", "return 1;", 1)
        });
        let refused = check(&program);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(refused[0].what, "pipeline");
        assert_eq!(
            refused[0].line,
            line_of(MASKED, "gpu.pipeline(place, solid)")
        );
        assert!(!refused[0].reason.is_empty());
        // One whose shaders couldn't be written.
        change_first(&mut program, RtOp::DrawPipeline, |_| String::new());
        let refused = check(&program);
        assert!(
            refused[0].reason.contains("couldn't be written"),
            "{refused:?}"
        );
    }

    #[test]
    fn a_broken_kernel_is_refused_at_its_line() {
        let src = "gpu fn twice(x: Float32) -> Float32 {\n    x * 2.0\n}\n\nfn main() {\n    let xs: [Float32] = [1.0, 2.0]\n    print(xs.map(twice))\n}\n";
        let mut program = attached(src).unwrap();
        assert_eq!(check(&program), Vec::<Refused>::new());
        // A call of a function the kernel doesn't have.
        change_first(&mut program, RtOp::GpuMap, |t| {
            t.replacen("out[i] = ", "out[i] = nowhere() + ", 1)
        });
        let refused = check(&program);
        assert_eq!(refused.len(), 1, "{refused:?}");
        assert_eq!(refused[0].what, "kernel");
        assert_eq!(refused[0].line, line_of(src, "xs.map(twice)"));
        assert!(refused[0].reason.contains("nowhere"), "{refused:?}");
    }
}
