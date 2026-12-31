// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Other languages' names for a built-in method (spec 13.6, 14.2): where
//! Kavach has a method or form for the same job, the name is a
//! `not-kavach` error that names Kavach's way.

use crate::checker::Checker;
use crate::lost_changes::shown as text;
use crate::ty::{Prim, Ty};
use crate::what_to_write::receiver;
use kavach_ast::{BinaryOp, Code, Expr, ExprKind, Span, StrPart};

/// Kavach's name for a method other languages name differently: `length`
/// is `len`, `append` is `push`. For "has no method" and "has no field".
pub(crate) fn kavach_name(recv: &Ty, name: &str) -> Option<&'static str> {
    let text = matches!(recv, Ty::Prim(Prim::String));
    let number = matches!(recv, Ty::Prim(p) if p.is_numeric());
    let list = matches!(recv, Ty::List(_));
    let builder = matches!(recv, Ty::Builtin("TextBuilder", _));
    let sized = text || list || builder || matches!(recv, Ty::Map(..) | Ty::Set(_));
    // A stream reads its items once, in order, with a list's reading
    // methods (2.22); a ring has `contains` (14.2).
    let stream = matches!(recv, Ty::Builtin("Stream", _));
    let ring = matches!(recv, Ty::Builtin("Ring", _));
    let walks = list || stream || matches!(recv, Ty::Set(_));
    let dict = matches!(recv, Ty::Map(..));
    let float = matches!(recv, Ty::Prim(Prim::Float | Prim::Float32));
    Some(match name {
        "length" | "size" | "count" | "Count" | "len" if sized => "len()",
        "append" | "push_back" | "add" if list || builder => "push(x)",
        "splice" if list => {
            "remove_many(1..4)` for 3 items from 1, `remove(at)` for one, or `insert(at, item)"
        }
        "removeAt" | "remove_at" | "RemoveAt" | "delete_at" | "deleteAt" | "erase" if list => {
            "remove(at)"
        }
        "insertAt" | "insert_at" | "Insert" if list => "insert(at, item)",
        "to_lower" | "to_lowercase" | "lowercase" | "lowercased" | "toLowerCase" | "ToLower"
        | "downcase"
            if text =>
        {
            "lower()"
        }
        "to_upper" | "to_uppercase" | "uppercase" | "uppercased" | "toUpperCase" | "ToUpper"
        | "upcase"
            if text =>
        {
            "upper()"
        }
        "join" if list => "xs.map(x => String(x)).join(\", \")",
        "join" if text => "parts.join(\", \")",
        "pad_start" if text => "pad_left(width)",
        "pad_end" if text => "pad_right(width)",
        "is_digit" | "isdigit" | "is_numeric" | "isnumeric" | "isdecimal" if text => {
            "s.chars().all(c => c.is_digit())"
        }
        "is_letter" | "isalpha" | "is_alpha" | "is_alphabetic" if text => {
            "s.chars().all(c => c.is_letter())"
        }
        "strip" if text => "trim()",
        "isEmpty" | "empty" if sized => "is_empty()",
        "equals" | "Equals" => "==",
        "toFixed" | "to_fixed" if number => "text(places: 2)",
        "toLocaleString" if number => "text(thousands: \",\")",
        "toString" | "ToString" | "to_s" | "to_str" | "to_string" => "String(x)",
        "padStart" | "rjust" | "zfill" if text => "pad_left(width, '0')",
        "padEnd" | "ljust" if text => "pad_right(width, ' ')",
        "trimStart" | "lstrip" if text => "trim_start()",
        "trimEnd" | "rstrip" if text => "trim_end()",
        "replaceAll" if text => "replace(old, new)",
        "format" if text => "a template in backticks, `` `{x} cups` ``",
        "charAt" if text => "s[i]",
        "startswith" | "startsWith" if text => "starts_with(part)",
        "endswith" | "endsWith" if text => "ends_with(part)",
        "some" if walks => "any(test)",
        "every" if walks => "all(test)",
        "includes" if text || walks || ring => "contains(x)",
        "reduce" | "inject" | "foldl" | "foldLeft" | "fold_left" | "Aggregate" if walks => {
            "fold(start, (so_far, x) => …)"
        }
        "intersect" if matches!(recv, Ty::Set(_)) => "intersection(other)",
        "contains" | "has" | "has_key" | "containsKey" | "includes"
            if matches!(recv, Ty::Map(..)) =>
        {
            "contains_key(key)"
        }
        "update" if matches!(recv, Ty::Map(..)) => "a = a.merge(b)",
        "each" | "forEach" | "foreach" if walks => "for_each(f)",
        "findIndex" | "findindex" | "find_first_index" if list || stream => "find_index(test)",
        "findLastIndex" if list => "find_last_index(test)",
        "find" | "indexOf" if text => "index_of(part)",
        "indexOf" if list || stream => "index_of(x)",
        "reversed" | "reverse" if list || text => "xs[::-1]",
        "slice" | "substring" | "substr" if list || text => "a slice, `xs[a:b]`",
        "flat" | "flatten" if list => "collections.flatten(lists)",
        "zip" if list => "collections.zip(xs, ys)",
        "take" if list || text => "a slice, `xs[:n]`",
        "skip" if list || text => "a slice, `xs[n:]`",
        "drop" if list || text => "a slice, `xs[n:]`",
        "partition" if list => "filter(f)`, and for the rest `filter(x => not f(x))",
        "sorted" if list => "sort()",
        "sortBy" | "sort_by_key" if list => "sort_by(key)",
        "sort_unstable" if list => "sort()",
        "sort_desc" | "sort_descending" | "sortDescending" if list => "sort()[::-1]",
        "flatMap" | "flatmap" if walks => "flat_map(f)",
        "count_if" | "countIf" if walks => "count(test)",
        "product" | "prod" if list => "fold(1, (so_far, x) => so_far * x)",
        "head" if list => "first()",
        "tail" if list => "a slice, `xs[1:]`",
        "nth" | "at" if list => "get(n)",
        "step_by" if list => "a slice, `xs[::n]`",
        "truncate" if list || text => "a slice, `xs[:n]`",
        "iter" | "into_iter" | "collect" | "to_list" | "toList" | "toArray" | "to_a" if list => {
            "the list itself"
        }
        "concat" | "add_all" | "addAll" | "extend_from_slice" | "push_many" if list => {
            "xs = xs + other"
        }
        "concat" if text => "a + b",
        "clear" if list => "xs = []",
        "clear" if dict => "d = {:}",
        "shift" | "pop_front" | "popleft" | "dequeue" if list => "remove(0)",
        "unshift" | "push_front" | "appendleft" | "prepend" if list => "insert(0, item)",
        "pop_back" if list => "pop()",
        "retain" | "keep_if" | "remove_if" | "removeIf" if list => "xs = xs.filter(test)",
        "chunks" | "chunked" if list => "collections.chunks(xs, size)",
        "shuffle" | "shuffled" if list => "random.shuffle(xs)",
        "choice" | "sample" if list => "random.pick(xs)",
        "splitlines" | "split_lines" | "splitLines" if text => "lines()",
        "split_whitespace" => "words()",
        "rfind" | "rindex" | "lastIndexOf" if text => "last_index_of(part)",
        "to_int" | "toInt" | "to_i" if text || number => "Int(x)",
        "to_float" | "toFloat" | "to_f" | "toDouble" if text || number => "Float(x)",
        "encode" | "as_bytes" | "to_bytes" | "getBytes" if text => "bytes()",
        "removeprefix" | "strip_prefix" | "trim_prefix" if text => "remove_prefix(p)",
        "removesuffix" | "strip_suffix" | "trim_suffix" if text => "remove_suffix(p)",
        "floor" if float => "math.floor(x)",
        "ceil" if float => "math.ceil(x)",
        "round" if float => "math.round(x)",
        "trunc" if float => "math.trunc(x)",
        "sqrt" if number => "math.sqrt(x)",
        "items" | "entries" | "iter" if dict => "for (key, value) in d",
        "delete" | "del" if dict => "remove(key)",
        "insert" | "push" | "append" if matches!(recv, Ty::Set(_)) => "add(x)",
        "insert" | "put" | "set" if dict => "d[key] = value",
        "get_or" | "getOrDefault" | "get_or_default" if dict => "d[key] ?? default",
        "unwrap_or" | "or_else" | "orElse" | "getOrElse" if matches!(recv, Ty::Optional(_)) => {
            "x ?? default"
        }
        "is_present" | "isPresent" | "has_value" if matches!(recv, Ty::Optional(_)) => "x != none",
        "to_json" | "toJSON" | "toJson" => "json.stringify(x)",
        "clone" | "copy" | "deepcopy" if sized || number || matches!(recv, Ty::Adt(..)) => {
            "plain `b = a`: changing one leaves the other as it was"
        }
        "join" | "await" | "get" | "result" if matches!(recv, Ty::Builtin("Task", _)) => "wait()",
        _ => return None,
    })
}

/// Kavach's name for a standard library function other languages name
/// differently: `json.dumps` is `json.stringify`.
pub(crate) fn kavach_function(module: &str, name: &str) -> Option<&'static str> {
    Some(match (module, name) {
        ("time", "parse" | "strptime" | "parse_iso") => {
            "time.parse_datetime(text)`, or `time.parse_date(text)"
        }
        ("json", "dumps" | "encode" | "serialize" | "marshal" | "to_string") => "json.stringify(x)",
        ("json", "loads" | "deserialize" | "unmarshal" | "from_string") => "json.parse(text)",
        ("random", "choice" | "sample") => "random.pick(items)",
        ("random", "randint" | "randrange" | "range" | "integer") => "random.int(from, until)",
        ("random", "random" | "rand" | "uniform") => "random.float()",
        ("fs", "read" | "read_file" | "readFile" | "read_to_string") => "fs.read_text(path)",
        ("fs", "write" | "write_file" | "writeFile") => "fs.write_text(path, text)",
        ("fs", "append" | "append_file" | "appendFile") => "fs.append_text(path, text)",
        ("fs", "delete" | "unlink" | "remove_file") => "fs.remove(path)",
        ("fs", "rmtree" | "remove_dir_all") => "fs.remove_all(path)",
        ("fs", "mkdir" | "makedirs" | "create_dir_all") => "fs.create_dir(path)",
        ("fs", "listdir" | "readdir" | "read_dir" | "list_dir") => "fs.list(folder)",
        ("fs", "move") => "fs.rename(from, to)",
        ("fs", "stat" | "metadata") => "fs.info(path)",
        ("fs", "read_lines" | "readlines" | "readLines") => "fs.lines(path)",
        (
            "process",
            "exec" | "system" | "call" | "check_output" | "spawn" | "popen" | "execute",
        ) => "process.run(program, args)",
        ("process", "exit") => "cli.exit(code)",
        ("http", "put" | "patch" | "delete" | "head" | "fetch") => {
            "http.request(\"PUT\", url, body: …)"
        }
        ("http", "json" | "send_json") => "http.json_response(status, value)",
        ("net", "bind" | "serve") => "net.listen(\"127.0.0.1:8080\")",
        ("math", "random") => "random.float()",
        ("math", "max" | "min") => "x.max(y)` or `x.min(y)",
        ("math", "abs" | "fabs") => "x.abs()",
        ("math", "pow") => "x ** y",
        ("io", "input" | "readline" | "read" | "readLine") => "io.read_line()",
        ("time", "time" | "unix" | "timestamp" | "now_unix") => "time.now_ms()",
        ("time", "monotonic" | "perf_counter") => "time.monotonic_ns()",
        _ => return None,
    })
}

/// What [`kavach_name`] gives, in the message's quotes: the code, or the
/// words with the code they bring quoted already.
pub(crate) fn quoted(name: &str) -> String {
    let words = ["a slice, ", "a template ", "plain ", "the list itself"];
    match words.iter().any(|w| name.starts_with(w)) {
        true => name.to_string(),
        false => format!("`{name}`"),
    }
}

/// Other languages' names for the text of an error, which in Kavach is the
/// error itself (spec 5.5).
pub(crate) fn is_error_text(name: &str) -> bool {
    matches!(
        name,
        "message" | "msg" | "description" | "what" | "text" | "error"
    )
}

/// Signs other languages put between lists, sets, dicts and text, where
/// Kavach has a method (spec 14.2): `"-" * 20`, `a | b`, `xs - ys`.
impl Checker<'_> {
    /// `a | b` and `a - b` on sets, dicts and lists: a method in Kavach.
    /// Whether it was one.
    pub(crate) fn joined_by_sign(&mut self, op: BinaryOp, l: &Expr, r: &Expr, lt: &Ty) -> bool {
        let (what, method) = match (self.inf.resolve(lt), op) {
            (Ty::Set(_), BinaryOp::BitOr | BinaryOp::Add) => ("a set", "union"),
            (Ty::Set(_), BinaryOp::BitAnd) => ("a set", "intersection"),
            (Ty::Set(_), BinaryOp::Sub) => ("a set", "difference"),
            (Ty::Map(..), BinaryOp::BitOr | BinaryOp::Add) => ("a dict", "merge"),
            (Ty::List(_), BinaryOp::Sub) => ("a list", "filter"),
            _ => return false,
        };
        let (a, b, op) = (receiver(l), text(r), op.as_str());
        let write = match method {
            "filter" => format!("`{a}.filter(x => not {}.contains(x))`", receiver(r)),
            _ => format!("`{a}.{method}({b})`"),
        };
        let message = format!("{what} has no `{op}`: write {write} (spec 14.2)");
        let span = Span {
            start: l.span.start,
            end: r.span.end,
        };
        self.error(span, Code::NotKavach, message);
        true
    }

    /// `add(1, 2) | send()`, a shell's pipe: `|>` in Kavach (spec 1.8).
    /// Only where `l | r` can't be a bitwise or: `l` is no whole number, or
    /// the call still misses an argument. Whether it was one.
    pub(crate) fn piped_by_bar(&mut self, l: &Expr, r: &Expr, lt: &Ty) -> bool {
        let ExprKind::Call { callee, args, .. } = &r.kind else {
            return false;
        };
        let misses = match &callee.kind {
            ExprKind::Name(f) => match self.res.uses.get(&f.span.start) {
                Some(def) => self.fns.get(def).is_some_and(|sig| {
                    sig.params.iter().filter(|p| !p.has_default).count() > args.len()
                }),
                None => f.name == "print",
            },
            _ => false,
        };
        let joins = match self.inf.resolve(lt) {
            Ty::Prim(p) => p.is_int() || p == Prim::Bool,
            Ty::Set(_) | Ty::Map(..) | Ty::Error | Ty::Var(_) => true,
            _ => false,
        };
        if joins && !misses {
            return false;
        }
        let message = format!(
            "`|` is the bitwise or: to pass the value on to the call, write `{} |> {}` (spec 1.8)",
            text(l),
            text(r)
        );
        let span = Span {
            start: l.span.start,
            end: r.span.end,
        };
        self.error(span, Code::NotKavach, message);
        true
    }

    /// `"-" * 20` and `[0] * 5`: repeated with a method. Whether it was
    /// one.
    pub(crate) fn repeated_by_times(&mut self, op: BinaryOp, l: &Expr, r: &Expr, lt: &Ty) -> bool {
        if !matches!(op, BinaryOp::Mul | BinaryOp::Rem) {
            return false;
        }
        let write = match (self.inf.resolve(lt), &l.kind) {
            (Ty::Prim(Prim::String), _) if op == BinaryOp::Rem => format!(
                "text has no `%`: write a template, `` {} `` (spec 1.7)",
                template(l, r).unwrap_or_else(|| "`{name} has {n}`".into())
            ),
            _ if op == BinaryOp::Rem => return false,
            (Ty::Prim(Prim::String), _) => format!(
                "text has no `*`: write `{}.repeat({})` (spec 14.2)",
                receiver(l),
                text(r)
            ),
            (Ty::List(_), ExprKind::List(items)) if items.len() == 1 => format!(
                "a list has no `*`: write `(0..{}).map(_ => {})` (spec 2.2)",
                text(r),
                text(&items[0])
            ),
            _ => return false,
        };
        let span = Span {
            start: l.span.start,
            end: r.span.end,
        };
        self.error(span, Code::NotKavach, write);
        true
    }
}

/// `"%d of %s" % (n, what)` as a template, when each mark is a plain one
/// and has its value.
fn template(l: &Expr, r: &Expr) -> Option<String> {
    let ExprKind::Str(parts) = &l.kind else {
        return None;
    };
    let [StrPart::Text(format)] = parts.as_slice() else {
        return None;
    };
    let one = std::slice::from_ref(r);
    let mut values = match &r.kind {
        ExprKind::Tuple(items) => items.as_slice(),
        _ => one,
    }
    .iter();
    let mut pieces = format.split('%');
    let mut out = pieces.next()?.to_string();
    for piece in pieces {
        let rest = piece.strip_prefix(['s', 'd', 'i', 'f'])?;
        out += &format!("{{{}}}{rest}", text(values.next()?));
    }
    values.next().is_none().then(|| format!("`{out}`"))
}
