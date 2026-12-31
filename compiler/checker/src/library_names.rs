// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Names other languages' libraries have and Kavach's writes another way
//! (spec 13.6): a module (`std.env`), a constant (`math.PI`), a function of
//! a module written in Kavach (`process.exec`), and a method or field of
//! one of its types (`r.status_code`).

use crate::checker::Checker;
use crate::ty::Ty;
use kavach_ast::{Code, Ident, Span};
use kavach_resolver::DefId;

/// Where Kavach has what another language's module `name` does.
pub(crate) fn module_elsewhere(name: &str) -> Option<&'static str> {
    Some(match name {
        "env" | "dotenv" => "a variable is read with `env(\"PORT\")`, with no `use` (spec 10.13)",
        "os" => {
            "write `use std.fs` for files, `use std.process` to run a program and `env(\"PORT\")` for a variable (spec 14)"
        }
        "sys" | "args" | "argparse" | "flag" => {
            "the program's arguments are in `std.cli` (spec 14.6)"
        }
        "file" | "files" | "path" | "pathlib" | "shutil" => "files are in `std.fs` (spec 14.3)",
        "datetime" | "date" | "chrono" => "dates and times are in `std.time` (spec 14.4)",
        "requests" | "urllib" | "fetch" | "axios" | "websocket" => {
            "HTTP and WebSockets are in `std.http` (spec 14.11)"
        }
        "subprocess" | "exec" => "running a program is in `std.process` (spec 14.23)",
        "re" | "regexp" => "patterns are in `std.regex` (spec 14.8)",
        "string" | "strings" | "str" => {
            "text has its methods with no `use`, as in `s.upper()`; more are in `std.text` (spec 14.2)"
        }
        "list" | "dict" | "map" | "itertools" => {
            "lists and dicts have their methods with no `use`; more are in `std.collections` (spec 14.2)"
        }
        "thread" | "threading" | "async" | "asyncio" | "sync" | "concurrent" => {
            "`spawn` runs work at once, with no `use` (spec 9.1)"
        }
        "hash" | "hashlib" | "hmac" | "secrets" => {
            "hashes and keys are in `std.crypto` (spec 14.19)"
        }
        "csv" | "pandas" => "tables, from CSV too, are in `std.table` (spec 14.34)",
        "numpy" | "torch" | "matrix" => "tensors are in `std.tensor` (spec 14.33)",
        "rand" => "random numbers are in `std.random` (spec 14.15)",
        "logging" => "logging is in `std.log` (spec 14.12)",
        "gzip" | "zlib" | "zip" => "compression is in `std.compress` (spec 14.21)",
        "llm" | "openai" | "anthropic" | "agent" => {
            "a model is asked with `ask<T>(prompt)`, with no `use`; more is in `std.ai` (spec 8.4)"
        }
        _ => return None,
    })
}

/// Kavach's way for `module.name`, a constant other languages have.
pub(crate) fn constant_elsewhere(module: &str, name: &str) -> Option<&'static str> {
    Some(match (module, name) {
        ("math", "PI" | "Pi") => "`math.pi`",
        ("math", "E") => "`math.e`",
        ("process" | "cli", "argv" | "args") => "`cli.args()`, with `use std.cli` (spec 14.6)",
        ("process", "env") => "`env(\"PORT\")`, with the variable's name (spec 10.13)",
        _ => return None,
    })
}

/// The end of "`Account` has no function `new`": how one is made.
pub(crate) fn made_with(type_name: &str, name: &str) -> String {
    match (type_name, name) {
        ("Response", "json") => ": write `http.json_response(200, value)` (spec 14.11)".to_string(),
        ("Response", "text" | "ok" | "html") => {
            ": write `http.text(200, body)` (spec 14.11)".to_string()
        }
        ("DateTime" | "Date" | "Time", "parse" | "fromisoformat" | "from_str") => format!(
            ": write `try time.parse_{}(text)` (spec 14.4)",
            type_name.to_lowercase()
        ),
        ("DateTime", "now") => ": write `time.now()` (spec 14.4)".to_string(),
        ("Date", "today") => ": write `time.today()` (spec 14.4)".to_string(),
        (_, "new" | "create" | "make" | "init") => {
            format!(": one is made with `{type_name}(…)`, each field by its name (spec 2.4)")
        }
        _ => String::new(),
    }
}

impl Checker<'_> {
    /// `math.PI`: a constant the module `shown` doesn't have.
    pub(crate) fn no_constant(&mut self, shown: &str, name: &Ident) {
        let (code, why) = match constant_elsewhere(shown, &name.name) {
            Some(k) => (Code::NotKavach, format!(": write {k}")),
            None => (Code::TypeMismatch, String::new()),
        };
        let message = format!("`{shown}` has no constant `{}`{why}", name.name);
        self.error(name.span, code, message);
    }

    /// `process.exec(…)`: a function that a standard library module
    /// written in Kavach doesn't have. `None` for any other module.
    pub(crate) fn no_library_function(&mut self, def: DefId, name: &str, at: Span) -> Option<Ty> {
        let module = &self.res.modules[*self.res.module_defs.get(&def)?].name;
        let module = module.strip_prefix("std.")?.to_string();
        let (code, message) = match crate::other_names::kavach_function(&module, name) {
            Some(k) => (
                Code::NotKavach,
                format!("`std.{module}` has no function `{name}`: Kavach's is `{k}`"),
            ),
            None => (
                Code::TypeMismatch,
                format!("`std.{module}` has no function `{name}` (spec 14)"),
            ),
        };
        self.error(at, code, message);
        Some(Ty::Error)
    }

    /// Kavach's name for a method or field of a standard library type that
    /// other languages name differently: `status_code` is `status`.
    pub(crate) fn library_name(&self, recv: &Ty, name: &str) -> Option<&'static str> {
        let response = self.is_std(recv, "std.http", "Response");
        if response || self.is_std(recv, "std.http", "Request") {
            return Some(match name {
                "text" | "content" | "data" => "r.body.text() ?? \"\"",
                "json" if response => {
                    "json.decode<T>(r.body.text() ?? \"\")`, or for a GET `http.get_json<T>(url)"
                }
                "json" => "http.read_json<T>(r)",
                "status_code" | "statusCode" | "code" if response => "status",
                "ok" | "is_success" if response => "r.status == 200",
                _ => return None,
            });
        }
        if self.is_std(recv, "std.fs", "FileReader") {
            return Some(match name {
                "lines" | "readlines" | "read_lines" => "fs.lines(path)",
                "read" | "read_text" | "text" | "read_to_string" => "fs.read_text(path)",
                _ => return None,
            });
        }
        if ["DateTime", "Date", "Time"]
            .iter()
            .any(|t| self.is_std(recv, "std.time", t))
        {
            return Some(match name {
                "unix" | "timestamp" | "getTime" | "epoch" => "time.now_ms()",
                "strftime" => "format(\"YYYY-MM-DD\")",
                "isoformat" | "toISOString" | "to_iso" | "iso_format" => "iso()",
                _ => return None,
            });
        }
        None
    }
}
