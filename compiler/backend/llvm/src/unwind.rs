// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A panic frees what its task held (decision 0160): in a function with
//! heap locals, every call that may unwind is an `invoke`, whose unwind
//! edge goes to one block that releases the function's heap locals, the
//! last made first, and goes on unwinding. Nothing runs there unless a
//! panic passes, so a program that never panics runs the same code.
//!
//! Windows unwinds as C++ does (`__CxxFrameHandler3`, a `cleanuppad`),
//! which a Rust panic goes through; Linux and macOS as C's cleanups do
//! (`__gcc_personality_v0`, a `landingpad … cleanup`).

use crate::func::FnEmit;
use kavach_kir::{Expr, ExprKind, Local, Type};

/// The locals a call's arguments were moved from, and where its values
/// in flight start (`arguments`).
pub(crate) struct Handed(Vec<Local>, usize);

/// Whether `e` gives local `l` a new value.
fn assigns(e: &Expr, l: Local) -> bool {
    kavach_kir::walk::any_expr(
        e,
        &mut |x| matches!(x.kind, ExprKind::Assign(m, _) if m == l),
    )
}

/// `call` instruction `text` as the start of an `invoke` (without its
/// labels), when it is a call that may unwind: not an intrinsic nor
/// `asm`, and not `kv_free`, which never panics (a `drop` waits for a
/// statement's end, spec 6.1).
pub(crate) fn as_invoke(text: &str) -> Option<String> {
    let (lhs, rest) = match text.split_once(" = ") {
        Some((l, r)) if l.starts_with('%') && !l.contains(' ') => (format!("{l} = "), r),
        _ => (String::new(), text),
    };
    let rest = rest.strip_prefix("notail ").unwrap_or(rest);
    let rest = rest.strip_prefix("call ")?;
    if rest.contains("@llvm.") || rest.contains("@kv_free(") || rest.contains(" asm ") {
        return None;
    }
    Some(format!("{lhs}invoke {rest}"))
}

/// The function call instruction `text` names, when it names one.
pub(crate) fn callee(text: &str) -> Option<&str> {
    let at = text.find(" @")? + 2;
    let end = text[at..].find('(')? + at;
    Some(&text[at..end])
}

impl FnEmit<'_> {
    /// Writes the blocks calls unwind to, and gives the function's
    /// `personality` clause.
    pub(crate) fn cleanup(&mut self) -> String {
        let windows = cfg!(windows);
        let personality = if windows {
            "__CxxFrameHandler3"
        } else {
            "__gcc_personality_v0"
        };
        self.m.declare(personality, "i32", &["..."], false);
        self.m.declare("kv_release", "void", &["i64"], false);
        // Windows: a funclet for each block, unwinding to the function's.
        // Elsewhere: a landing pad each, joined in one block.
        let mut from = vec![("kv_unwind".to_string(), "%kv_unwind_t".to_string())];
        let pads = std::mem::take(&mut self.pads);
        for (label, values) in &pads {
            let token = format!("%{label}_t");
            self.write(&format!("{label}:"));
            let bundle = if windows {
                self.write(&format!("  {token} = cleanuppad within none []"));
                format!(" [ \"funclet\"(token {token}) ]")
            } else {
                self.write(&format!("  {token} = landingpad {{ ptr, i32 }} cleanup"));
                String::new()
            };
            for v in values {
                self.write(&format!("  call void @kv_release(i64 {v}){bundle}"));
            }
            if windows {
                self.write(&format!(
                    "  cleanupret from {token} unwind label %kv_unwind"
                ));
            } else {
                self.write("  br label %kv_unwind_all");
                from.push((label.clone(), token));
            }
        }
        self.write("kv_unwind:");
        let bundle = if windows {
            self.write("  %kv_pad = cleanuppad within none []");
            " [ \"funclet\"(token %kv_pad) ]"
        } else {
            self.write("  %kv_unwind_t = landingpad { ptr, i32 } cleanup");
            self.write("  br label %kv_unwind_all");
            self.write("kv_unwind_all:");
            let incoming: Vec<String> = (from.iter())
                .map(|(label, token)| format!("[ {token}, %{label} ]"))
                .collect();
            self.write(&format!(
                "  %kv_pad = phi {{ ptr, i32 }} {}",
                incoming.join(", ")
            ));
            ""
        };
        if self.in_memory {
            self.release_held(bundle);
        } else {
            for l in self.held() {
                let v = self.load_local(l).expect("a heap value");
                self.write(&format!("  call void @kv_release(i64 {v}){bundle}"));
            }
        }
        if windows {
            self.write("  cleanupret from %kv_pad unwind to caller");
        } else {
            self.write("  resume { ptr, i32 } %kv_pad");
        }
        format!(" personality ptr @{personality}")
    }

    /// The value of heap local `l`, which an operation is about to change
    /// in place (`list[i] = v`, `p.x = v`): the local is emptied first, so
    /// a panic inside the operation, which may have let go of it already
    /// (copy on write), doesn't free it again.
    pub(crate) fn take_local(&mut self, l: Local) -> String {
        let v = self.load_local(l).expect("a heap value");
        if self.f.locals[l as usize] != Type::Unit && self.unwinds() {
            self.empty_local(l);
        }
        v
    }

    /// A heap local's last read (`Move`) in a function whose calls unwind,
    /// read without emptying the local: the local keeps the value until
    /// the reader lets go of it or hands it to a call, so a panic in
    /// between frees it once (`emptied_before_release`, `call`).
    pub(crate) fn moved_kept(&mut self, e: &Expr) -> Option<(String, Local)> {
        match e.kind {
            ExprKind::Move(l) if self.unwind_here(l) && e.ty.is_ref() => {
                Some((self.load_local(l)?, l))
            }
            _ => None,
        }
    }

    /// A last read that the reader only borrows and then releases
    /// (`borrow`): the local is emptied where the value is released.
    pub(crate) fn moved_borrowed(&mut self, e: &Expr) -> Option<String> {
        let (v, l) = self.moved_kept(e)?;
        self.moving.push((v.clone(), l));
        Some(v)
    }

    /// Before `p` is released: a local still holding it (`moved_borrowed`)
    /// is emptied, on every path that releases it.
    pub(crate) fn emptied_before_release(&mut self, p: &str) {
        let held: Vec<Local> = (self.moving.iter())
            .filter(|(v, _)| v == p)
            .map(|(_, l)| *l)
            .collect();
        for l in held {
            self.empty_local(l);
        }
    }

    /// Where a call here unwinds to: the function's unwind block, or,
    /// when values are on their way, a block that releases them first.
    pub(crate) fn pad(&mut self) -> String {
        if self.in_flight.is_empty() {
            return "kv_unwind".into();
        }
        // The same values as the last block's: that block serves (each
        // value comes before both calls).
        if let Some((label, values)) = self.pads.last()
            && *values == self.in_flight
        {
            return label.clone();
        }
        let label = format!("kv_pad{}", self.pads.len());
        self.pads.push((label.clone(), self.in_flight.clone()));
        label
    }

    /// A runtime operation's operands, as slots (owned), each heap value
    /// on its way until the operation takes them all.
    pub(crate) fn operands<'e>(&mut self, args: impl IntoIterator<Item = &'e Expr>) -> Vec<String> {
        let from = self.in_flight.len();
        let mut slots = Vec::new();
        for a in args {
            let slot = self.slot_of(a);
            if a.ty.is_ref() && self.unwinds() {
                self.in_flight.push(slot.clone());
            }
            slots.push(slot);
        }
        self.in_flight.truncate(from);
        slots
    }

    /// The slot of `e`, worked out while `v` (owned) is on its way.
    pub(crate) fn slot_holding(&mut self, v: &str, e: &Expr) -> String {
        self.holding(v, |g| g.slot_of(e))
    }

    /// What `work` gives, `v` (an owned heap value) being on its way.
    pub(crate) fn holding<T>(&mut self, v: &str, work: impl FnOnce(&mut Self) -> T) -> T {
        let from = self.in_flight.len();
        if self.unwinds() {
            self.in_flight.push(v.to_string());
        }
        let made = work(self);
        self.in_flight.truncate(from);
        made
    }

    /// A call's arguments, typed, into `list`. A last read of a heap local
    /// keeps its local until the call (`moved_kept`); the other heap values
    /// are in flight until the call takes them (the stack check before it
    /// may panic). What `hand_over` needs, right before the call.
    pub(crate) fn arguments(&mut self, args: &[Expr], list: &mut Vec<String>) -> Handed {
        let mut handed = Vec::new();
        let from = self.in_flight.len();
        for (i, a) in args.iter().enumerate() {
            // Not when a later argument gives the local a new value, which
            // would let go of the value still in it.
            let kept = match a.kind {
                ExprKind::Move(l) => !args[i + 1..].iter().any(|b| assigns(b, l)),
                _ => false,
            };
            let v = match kept.then(|| self.moved_kept(a)).flatten() {
                Some((v, l)) => {
                    handed.push(l);
                    Some(v)
                }
                None => {
                    let v = self.expr(a);
                    if let Some(v) = v.as_ref().filter(|_| a.ty.is_ref() && self.unwinds()) {
                        self.in_flight.push(v.clone());
                    }
                    v
                }
            };
            if let Some(v) = v {
                list.push(format!("{} {v}", crate::module::llvm_type(a.ty)));
            }
        }
        Handed(handed, from)
    }

    /// Right before a call that takes its arguments' values: empties the
    /// locals they were moved from, and they are no longer in flight.
    pub(crate) fn hand_over(&mut self, handed: Handed) {
        for l in handed.0 {
            self.empty_local(l);
        }
        self.in_flight.truncate(handed.1);
    }
}

#[cfg(test)]
mod tests {
    use super::as_invoke;

    #[test]
    fn calls_that_may_unwind_become_invokes() {
        for (call, invoke) in [
            (
                "%v3 = call i64 @kv_list(i64 100, i64 1)",
                Some("%v3 = invoke i64 @kv_list(i64 100, i64 1)"),
            ),
            (
                "notail call void @kv_fn_2(i64 %v1)",
                Some("invoke void @kv_fn_2(i64 %v1)"),
            ),
            (
                "%v9 = notail call i64 %v8(i64 %v1)",
                Some("%v9 = invoke i64 %v8(i64 %v1)"),
            ),
            ("call void @kv_free(i64 %v7)", None),
            ("%v2 = call i64 @llvm.read_register.i64(metadata !0)", None),
            ("store i64 0, ptr %l2", None),
            ("%v5 = load i64, ptr %l0", None),
        ] {
            assert_eq!(as_invoke(call).as_deref(), invoke, "{call}");
        }
        assert_eq!(
            super::callee("%v1 = call i64 @kv_bytes_data(i64 %v0)"),
            Some("kv_bytes_data")
        );
        assert_eq!(super::callee("%v9 = notail call i64 %v8(i64 %v1)"), None);
    }

    /// A function with no heap local lets go of an argument it made when
    /// the next one panics.
    #[test]
    fn a_value_on_its_way_is_freed_with_no_heap_local() {
        let src = "fn count(xs: [Int], n: Int) -> Int {
    xs.len() + n
}

fn twice(n: Int) -> [Int] {
    [n, n]
}

fn both(a: Int, b: Int) -> Int {
    count(twice(a), a / b)
}

fn main() {
    const t = spawn both(1, 0)
    print(t.wait() catch _ => 0)
}
";
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        // `both` isn't inlined, and has only its numbers as locals.
        let program = kavach_lower::lower_without_passes(&c).expect("lowers");
        let i = (program.functions.iter().position(|f| f.name == "both")).expect("both");
        assert!(program.functions[i].locals.iter().all(|t| !t.is_ref()));
        let ir = crate::emit(&program);
        let both = &ir[ir.find(&format!("@kv_fn_{i}(")).expect("its code")..];
        let pad = both.find("kv_pad0:").expect("a block for the list");
        assert!(both[pad..].contains("call void @kv_release(i64"), "{both}");
    }

    /// A function holding a list frees it when an index panics there: the
    /// check's call unwinds to the block that releases the function's
    /// heap locals (decision 0160).
    #[test]
    fn a_function_with_heap_values_frees_them_on_unwinding() {
        let src = "fn third(xs: [Int]) -> Int {
    xs[2]
}

fn main() {
    const t = spawn third([1])
    print(t.wait() catch _ => 0)
}
";
        let c = kavach_driver::compile(src, "main.kav", Default::default());
        let program = kavach_lower::lower(&c).expect("lowers");
        let ir = crate::emit(&program);
        assert!(ir.contains("invoke void @kv_bad_index("), "{ir}");
        assert!(ir.contains("kv_unwind:"), "{ir}");
        assert!(ir.contains("call void @kv_release(i64"), "{ir}");
        // `main` ends the program on a panic: nothing to free.
        let entry = format!("@kv_fn_{}(", program.entry);
        let main = &ir[ir.find(&entry).expect("main")..];
        let main = &main[..main
            .find(
                "
}
",
            )
            .expect("its end")];
        assert!(!main.contains("invoke"), "{main}");
    }
}
