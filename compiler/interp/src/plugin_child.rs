// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A plugin's calls, in its host program (spec 8.10, decision 0219). The
//! host checks the plugin, then calls its functions by name, each with
//! its arguments as a JSON object and a budget of steps, and gets back
//! the reply as JSON: `{"Ok":{"value":…}}` (or `"Ok"` for nothing),
//! `{"Err":{"error":…}}`, or `{"Denied":{"reason":…}}`. A capability the
//! plugin calls is answered by the game, through `ask`, in the same
//! shapes. All runs on the thread that calls, which starts no other.

use crate::interp::{Interp, OUT_OF_BUDGET};
use crate::json_encode::json_named;
use crate::tasks;
use crate::value::{Eval, Flow, Value};
use kavach_ast::{FnDecl, Span};
use kavach_driver::Compiled;
use kavach_runtime_core::json::names::Unknown;
use kavach_runtime_core::json::{self, Tree};

/// How the host asks the game: a capability's method, as `Cap.method`,
/// and its arguments as a JSON object; the reply's JSON.
pub type Ask<'h> = Box<dyn FnMut(&str, String) -> String + 'h>;

/// The plugin's functions, ready to call.
pub struct Calls<'p, 'a> {
    i: &'p mut Interp<'a>,
    /// The plugin's own module: only its functions can be called.
    module: String,
    /// Its name, before the reason of each refusal.
    label: String,
}

/// Checks nothing, runs nothing of its own: works out `program`'s module
/// constants, then gives `body` its functions to call, on this thread.
/// A panic in a constant is the reason `body` isn't called.
pub fn serve_plugin<'p>(
    program: &'p Compiled,
    module: &str,
    label: &str,
    ask: Ask<'p>,
    body: impl FnOnce(&mut Calls<'_, 'p>),
) -> Result<(), String> {
    let (spawner, _jobs) = std::sync::mpsc::channel::<tasks::Job<'_>>();
    crate::baton::start_turn();
    let mut i = Interp::new(program);
    let shared = tasks::Tasks::new(spawner);
    i.tasks = Some(shared.clone());
    i.plugin_ask = Some(ask);
    let first = i.module_consts_first();
    let outcome = match first {
        Err(Flow::Panic(m, _)) => Err(format!("panicked: {m}")),
        Err(_) => Err("its constants couldn't be worked out".to_string()),
        Ok(()) => {
            body(&mut Calls {
                i: &mut i,
                module: module.to_string(),
                label: label.to_string(),
            });
            Ok(())
        }
    };
    i.flush();
    let err = std::mem::take(&mut *shared.err.lock().unwrap_or_else(|e| e.into_inner()));
    eprint!("{err}");
    drop(i);
    let sched = shared.sched.clone();
    drop(shared);
    crate::baton::end_turn(&sched, 0);
    outcome
}

impl Calls<'_, '_> {
    /// Calls the plugin's function `name` with `args`, a JSON object of its
    /// parameters by name, running at most `steps` steps: the reply.
    pub fn call(&mut self, name: &str, args: &str, steps: u64) -> String {
        let i = &mut *self.i;
        let module = self.module.as_str();
        let denied = |reason: &str| denied(&format!("{}: {reason}", self.label));
        let f = i.fns.values().copied().find(|f| {
            f.name.name == name && {
                let r = &i.c.resolution;
                r.modules[r.module_at(f.name.span.start)].name == module
            }
        });
        let Some(f) = f else {
            return denied(&format!("the plugin has no function `{name}`"));
        };
        let tree = match json::parse(args, &json::Limits::default()) {
            Ok(Tree::Object(fields)) => fields,
            _ => return denied("its arguments aren't a JSON object"),
        };
        let mut given = Vec::new();
        for p in f.params.iter().filter(|p| p.name.name != "self") {
            let Some(ty) = p.ty.as_ref().and_then(|t| i.ty_of(t)) else {
                return denied(&format!("`{}` has no type it can take", p.name.name));
            };
            let field = tree.iter().find(|(k, _)| *k == p.name.name);
            let Some((_, value)) = field else {
                return denied(&format!("no value for `{}`", p.name.name));
            };
            match i.decode_tree(value, &ty, Unknown::default()) {
                Ok(v) => given.push((None, v)),
                Err(_) => return denied(&format!("`{}` doesn't fit its type", p.name.name)),
            }
        }
        i.steps = 0;
        i.step_limit = Some(steps);
        let result = i.call_fn(f, None, given, f.name.span);
        i.step_limit = None;
        let reply = match result {
            Ok(v) | Err(Flow::Return(v)) => ok(f, &json_named(&v, &i.unions)),
            Err(Flow::Fail(e)) => variant("Err", "error", json_named(&e, &i.unions)),
            Err(Flow::Panic(m, _)) if m == OUT_OF_BUDGET => {
                denied(&format!("it ran out of steps: {steps}"))
            }
            Err(Flow::Panic(m, span)) => {
                eprintln!("panic: {m}");
                denied(&format!("panicked: {m} at {}", place(i, span)))
            }
            Err(_) => denied("it stopped"),
        };
        i.flush();
        reply
    }
}

fn ok(f: &FnDecl, value: &Tree) -> String {
    if f.ret.is_none() {
        return json::write(&Tree::Text("Ok".into()), 0);
    }
    variant("Ok", "value", value.clone())
}

fn variant(name: &str, field: &str, value: Tree) -> String {
    let inner = Tree::Object(vec![(field.to_string(), value)]);
    json::write(&Tree::Object(vec![(name.to_string(), inner)]), 0)
}

fn denied(reason: &str) -> String {
    variant("Denied", "reason", Tree::Text(reason.to_string()))
}

/// `file:line` of `span`, as panics show it.
fn place(i: &Interp<'_>, span: Span) -> String {
    let files = &i.c.files;
    let at = files
        .partition_point(|f| f.start <= span.start)
        .saturating_sub(1);
    let Some(file) = files.get(at) else {
        return String::new();
    };
    let line = i.c.src[file.start as usize..span.start as usize]
        .matches('\n')
        .count()
        + 1;
    format!("{}:{line}", file.path)
}

impl<'a> Interp<'a> {
    /// A capability call in a plugin (spec 8.10): sent to the game, whose
    /// implementation answers.
    pub(crate) fn plugin_capability(
        &mut self,
        call: &str,
        decl: &'a FnDecl,
        named: Vec<(String, Value<'a>)>,
    ) -> Eval<'a> {
        let fields = (named.iter())
            .map(|(n, v)| (n.clone(), json_named(v, &self.unions)))
            .collect();
        let args = json::write(&Tree::Object(fields), 0);
        let Some(ask) = self.plugin_ask.as_mut() else {
            return Err(self.denied(decl, "no game answers"));
        };
        let reply = ask(call, args);
        let tree = json::parse(&reply, &json::Limits::default()).unwrap_or(Tree::Null);
        let part = |t: &Tree, name: &str| match t {
            Tree::Object(f) => f.iter().find(|(k, _)| k == name).map(|(_, v)| v.clone()),
            _ => None,
        };
        let decode = |me: &mut Self, t: Option<Tree>, ty: Option<&'a kavach_ast::TypeExpr>| {
            let ty = ty.and_then(|t| me.ty_of(t))?;
            me.decode_tree(&t?, &ty, Unknown::default()).ok()
        };
        if matches!(&tree, Tree::Text(t) if t == "Ok") && decl.ret.is_none() {
            return Ok(Value::Unit);
        }
        if let Some(ok) = part(&tree, "Ok") {
            if decl.ret.is_none() {
                return Ok(Value::Unit);
            }
            if let Some(v) = decode(self, part(&ok, "value"), decl.ret.as_ref()) {
                return Ok(v);
            }
        }
        if let Some(err) = part(&tree, "Err")
            && let Some(e) = decode(self, part(&err, "error"), decl.errors.as_ref())
        {
            return Err(Flow::Fail(e));
        }
        if let Some(Tree::Text(reason)) = part(&tree, "Denied").and_then(|d| part(&d, "reason")) {
            return Err(self.denied(decl, &reason));
        }
        Err(self.denied(decl, "the game's answer couldn't be read"))
    }
}
