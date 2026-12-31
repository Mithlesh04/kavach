// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Functions: the signature, its parameters and its clauses, in their
//! fixed order (spec 3.5).

use crate::parser::Parser;
use kavach_ast::Code;
use kavach_ast::*;
use kavach_lexer::{Keyword, TokenKind};

/// Signature clauses in the only allowed order (spec 3.5).
const CLAUSES: [&str; 6] = ["->", "!", "uses", "require", "ensure", "example"];

impl Parser<'_> {
    /// Whether `inout` is here as a word before a parameter's name
    /// (spec 3.9), and not as the name itself.
    fn at_inout(&self) -> bool {
        let next = self.nth(1);
        let name = *next == TokenKind::Ident || *next == TokenKind::Keyword(Keyword::Secret);
        self.at_word("inout") && name
    }

    /// `token: secret String`: the words go before the name (spec 3.9).
    fn word_after_colon(&mut self, name: &str) {
        while self.at_kw(Keyword::Secret) || self.at_inout() {
            let word = self.text().to_string();
            self.error_here(
                Code::Syntax,
                format!("`{word}` goes before the name: `{word} {name}: …` (spec 3.9)"),
            );
            self.bump();
        }
    }

    pub(crate) fn fn_decl(&mut self, body_required: bool) -> FnDecl {
        self.bump();
        let name = self.method_ident("a function name");
        self.fn_rest(name, body_required)
    }

    /// Everything after the name: generics, parameters, clauses and body.
    pub(crate) fn fn_rest(&mut self, name: Ident, body_required: bool) -> FnDecl {
        let generics = self.generic_params();
        let (params, c_variadic) = self.params();
        let mut f = self.bare_fn(name);
        f.generics = generics;
        f.params = params;
        f.c_variadic = c_variadic;
        f.ret = self.colon_result();
        self.clauses(&mut f);
        if *self.peek_past_newlines() == TokenKind::LBrace {
            self.skip_newlines();
            f.body = Some(self.block());
        } else if body_required {
            self.error_here(
                Code::Syntax,
                format!("expected `{{` to start the body of `{}`", f.name.name),
            );
        }
        f
    }

    /// A function called `name` with nothing else yet.
    pub(crate) fn bare_fn(&self, name: Ident) -> FnDecl {
        FnDecl {
            generics: Vec::new(),
            params: Vec::new(),
            where_bounds: Vec::new(),
            name,
            ret: None,
            ret_secret: false,
            is_audited: false,
            is_hook: false,
            errors: None,
            uses: Vec::new(),
            fs_scope: None,
            process_scope: None,
            net_scope: None,
            requires: Vec::new(),
            ensures: Vec::new(),
            examples: Vec::new(),
            body: None,
            c_library: None,
            c_variadic: false,
            c_variable: false,
            c_loaded: None,
            is_gpu: false,
            gpu_stage: GpuStage::Compute,
            gpu_device: None,
            is_unsafe: false,
            deprecated: None,
        }
    }

    /// The parameters, and whether `...` ends them: more arguments, as a
    /// C function such as `printf` takes (spec 10.7).
    fn params(&mut self) -> (Vec<Param>, bool) {
        let mut params = Vec::new();
        if !self.expect(&TokenKind::LParen, "`(` and the parameters") {
            return (params, false);
        }
        let mut rest = false;
        while !self.at(&TokenKind::RParen) && !self.at(&TokenKind::Eof) {
            if self.eat(&TokenKind::Ellipsis) {
                rest = true;
                if !self.at(&TokenKind::RParen) {
                    self.error_here(Code::Syntax, "`...` comes after the last parameter");
                }
                break;
            } else if self.at_kw(Keyword::SelfValue)
                || (self.at_word("inout") && *self.nth(1) == TokenKind::Keyword(Keyword::SelfValue))
            {
                // `inout self`: a method that changes its value (spec 2.5).
                let is_inout = !self.at_kw(Keyword::SelfValue);
                if is_inout {
                    self.bump();
                }
                let span = self.span();
                self.bump();
                let name = Ident {
                    name: "self".to_string(),
                    span,
                };
                params.push(Param {
                    name,
                    ty: None,
                    default: None,
                    is_secret: false,
                    is_inout,
                });
            } else {
                // `inout` is a keyword only here, before a name (spec 3.9).
                let mut is_inout = self.at_inout();
                if is_inout {
                    self.bump();
                }
                let is_secret = self.eat_kw(Keyword::Secret);
                if is_secret && self.at_inout() {
                    self.error_here(
                        Code::Syntax,
                        "`inout` comes before `secret`: `inout secret name: Type` (spec 3.9)",
                    );
                    self.bump();
                    is_inout = true;
                }
                if self.rest_parameter() {
                    if self.eat(&TokenKind::Comma) {
                        continue;
                    }
                    break;
                }
                let name = self.ident("a parameter name");
                self.optional_parameter(&name.name);
                let ty = if self.eat(&TokenKind::Colon) {
                    self.word_after_colon(&name.name);
                    Some(self.type_in(true))
                } else {
                    self.error(
                        name.span,
                        Code::Syntax,
                        format!(
                            "write the type of `{}`: parameters always have a type",
                            name.name
                        ),
                    );
                    None
                };
                let default = self.eat(&TokenKind::Eq).then(|| self.expr());
                params.push(Param {
                    name,
                    ty,
                    default,
                    is_secret,
                    is_inout,
                });
            }
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
        self.expect(&TokenKind::RParen, "`)` to close the parameters");
        (params, rest)
    }

    fn clauses(&mut self, f: &mut FnDecl) {
        let mut stage = 0;
        loop {
            // `where T: Floating`, on the signature's line (spec 2.9).
            if self.at_word("where") {
                self.bump();
                self.where_clause(f);
                continue;
            }
            if f.errors.is_none() && self.throws() {
                f.errors = Some(self.type_expr());
                continue;
            }
            let rank = match self.peek_past_newlines() {
                TokenKind::Arrow => 0,
                TokenKind::Bang => 1,
                TokenKind::Keyword(Keyword::Uses) => 2,
                TokenKind::Keyword(Keyword::Require) => 3,
                TokenKind::Keyword(Keyword::Ensure) => 4,
                TokenKind::Keyword(Keyword::Example) => 5,
                // An invariant is a type's (spec 7.8): refused, and read.
                TokenKind::Keyword(Keyword::Invariant) => {
                    self.skip_newlines();
                    self.error_here(
                        Code::Contract,
                        "`invariant` goes in a type's body, after its fields; a function states its rules with `require` and `ensure` (spec 7.8)",
                    );
                    self.bump();
                    let _ = self.expr();
                    continue;
                }
                _ => return,
            };
            self.skip_newlines();
            if rank < stage {
                // A `require` or `ensure` out of its place is a contract's
                // mistake (spec 7.8); the other clauses' order is syntax.
                let contract = [rank, stage].iter().any(|r| (3..=4).contains(r));
                let code = if contract {
                    Code::Contract
                } else {
                    Code::Syntax
                };
                self.error_here(
                    code,
                    format!("`{}` must come before `{}`", CLAUSES[rank], CLAUSES[stage]),
                );
            } else if rank == stage
                && rank <= 2
                && (f.ret.is_some() || f.errors.is_some() || !f.uses.is_empty())
            {
                self.error_here(
                    Code::Syntax,
                    format!("a signature has only one `{}`", CLAUSES[rank]),
                );
            }
            stage = stage.max(rank);
            self.bump();
            match rank {
                0 => {
                    f.ret_secret = self.eat_kw(Keyword::Secret);
                    f.ret = Some(self.type_expr());
                }
                1 => f.errors = self.error_type(f.ret.as_ref()),
                2 => self.uses_clause(f),
                3 => f.requires.push(self.expr()),
                4 => f.ensures.push(self.expr()),
                _ => {
                    let expr = self.expr();
                    let fails = self.at_word("fails").then(|| {
                        self.bump();
                        self.expr()
                    });
                    f.examples.push(Example { expr, fails });
                }
            }
        }
    }

    /// The type after `!`; none, with an error, when the function's body
    /// or its next clause follows: `fn load() -> String ! {`.
    fn error_type(&mut self, ret: Option<&TypeExpr>) -> Option<TypeExpr> {
        let clause = |t: &TokenKind| {
            matches!(
                t,
                TokenKind::Keyword(
                    Keyword::Uses | Keyword::Require | Keyword::Ensure | Keyword::Example
                )
            )
        };
        // A `{` is a dict's type only when the body's own `{` comes later.
        let body = self.at(&TokenKind::LBrace) && {
            let mut i = self.after_close(0).unwrap_or(0);
            while i > 0 && *self.nth(i) == TokenKind::Newline {
                i += 1;
            }
            i == 0 || *self.nth(i) != TokenKind::LBrace && !clause(self.nth(i))
        };
        if !body && !clause(self.kind()) && !self.at(&TokenKind::Newline) {
            return Some(self.type_expr());
        }
        let before = match ret {
            Some(t) => format!("-> {} ", t.span.text(self.src)),
            None => String::new(),
        };
        self.error(
            self.previous_span(),
            Code::Syntax,
            format!(
                "`!` needs the type of the errors after it: write `{before}! Error`, which holds any error, or a type of your own (spec 5.1)"
            ),
        );
        None
    }

    /// `where T: Floating, U: Number`: bounds a method adds to its type's
    /// parameters (spec 2.9).
    fn where_clause(&mut self, f: &mut FnDecl) {
        loop {
            let name = self.ident("a type parameter name");
            let mut bounds = Vec::new();
            if self.expect(&TokenKind::Colon, "`:` and the bound") {
                bounds.push(self.type_expr());
                while self.eat(&TokenKind::Plus) {
                    bounds.push(self.type_expr());
                }
            }
            f.where_bounds.push(GenericParam {
                name,
                bounds,
                default: None,
            });
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
    }

    /// `uses Net, Fs.read("./data"), Process("git")` (spec 8.1, 14.23):
    /// capabilities, the folder file access is kept inside, the one
    /// program that may be run, and the host and port of `Net(…)`.
    fn uses_clause(&mut self, f: &mut FnDecl) {
        loop {
            let path = self.path("a capability");
            let narrowed = match path.segments[0].name.as_str() {
                "Fs" => Some(("the folder", "`Fs(\"./data\")`")),
                "Process" => Some(("the program", "`Process(\"git\")`")),
                _ => None,
            };
            if self.at(&TokenKind::LParen) && path.segments[0].name == "Net" {
                self.bump();
                f.net_scope = Some(Box::new(self.net_scope()));
                self.expect(&TokenKind::RParen, "`)` after the host and port");
            } else if let (true, Some((what, how))) = (self.at(&TokenKind::LParen), narrowed) {
                self.bump();
                match (self.plain_text(), path.segments[0].name.as_str()) {
                    (Some(t), "Fs") => f.fs_scope = Some(t),
                    (Some(t), _) => f.process_scope = Some(t),
                    (None, _) => self.not_constant(format!("write {what} as plain text: {how}")),
                }
                self.expect(&TokenKind::RParen, &format!("`)` after {what}"));
            }
            f.uses.push(path);
            if !self.eat(&TokenKind::Comma) {
                break;
            }
        }
    }

    /// The text of a string with no `{…}` in it, consumed; `None`, with
    /// nothing consumed, at anything else.
    pub(crate) fn plain_text(&mut self) -> Option<String> {
        if !self.at(&TokenKind::StrStart) {
            return None;
        }
        match self.string() {
            ExprKind::Str(parts) => match parts.as_slice() {
                [StrPart::Text(t)] => Some(t.clone()),
                [] => Some(String::new()),
                _ => None,
            },
            _ => None,
        }
    }

    /// At the `,` or `)` after an argument.
    fn ends_argument(&self) -> bool {
        matches!(self.kind(), TokenKind::Comma | TokenKind::RParen)
    }

    /// At a token followed by the `,` or `)` after an argument.
    fn ends_after_one(&self) -> bool {
        matches!(self.nth(1), TokenKind::Comma | TokenKind::RParen)
    }

    /// Reports `message` for an argument of a narrowed `uses` that isn't
    /// written in the code, and skips it.
    fn not_constant(&mut self, message: String) {
        let help = "help: what a function may reach is read from its signature, so it can't come from a value";
        self.wrong_argument(Code::Capability, format!("{message}\n{help}"));
    }

    /// Reports `message` for an argument of a narrowed `uses`, and skips
    /// it, up to its `,` or `)`.
    fn wrong_argument(&mut self, code: Code, message: String) {
        self.error_here(code, message);
        let mut depth = 0;
        loop {
            match self.kind() {
                TokenKind::LParen | TokenKind::LBracket => depth += 1,
                TokenKind::RParen | TokenKind::RBracket if depth > 0 => depth -= 1,
                TokenKind::RParen | TokenKind::Comma if depth == 0 => return,
                TokenKind::Newline | TokenKind::LBrace | TokenKind::Eof => return,
                _ => {}
            }
            self.bump();
        }
    }

    /// `host: "api.stripe.com", port: 443` inside `uses Net(…)` (spec
    /// 8.1): each written in the code, at least one of them.
    fn net_scope(&mut self) -> NetScope {
        let mut scope = NetScope::default();
        let takes =
            "`Net(…)` takes `host:` and `port:`: `Net(host: \"api.example.com\", port: 443)`";
        loop {
            let start = self.span();
            let name = self.text();
            let named = self.at(&TokenKind::Ident) && *self.nth(1) == TokenKind::Colon;
            match (named, name) {
                (true, "host") if scope.host.is_none() => {
                    self.bump();
                    self.bump();
                    match self.plain_text() {
                        Some(t) if !t.is_empty() && self.ends_argument() => scope.host = Some(t),
                        _ => self.not_constant(
                            "write the host as plain text: `Net(host: \"api.example.com\")`".into(),
                        ),
                    }
                }
                (true, "port") if scope.port.is_none() => {
                    self.bump();
                    self.bump();
                    let port = match (self.kind(), self.nth(1)) {
                        (TokenKind::Int(n), TokenKind::Comma | TokenKind::RParen)
                            if (1..=65535).contains(n) =>
                        {
                            Some(*n as u16)
                        }
                        _ => None,
                    };
                    let message =
                        "write the port as a whole number from 1 to 65535: `Net(port: 443)`";
                    let written = matches!(self.kind(), TokenKind::Int(_)) && self.ends_after_one();
                    match port {
                        Some(p) => {
                            scope.port = Some(p);
                            self.bump();
                        }
                        // Written in the code, but no port.
                        None if written => self.wrong_argument(Code::Literal, message.into()),
                        None => self.not_constant(message.into()),
                    }
                }
                _ => {
                    self.error(start, Code::Syntax, takes);
                    while !matches!(
                        self.kind(),
                        TokenKind::RParen | TokenKind::Newline | TokenKind::LBrace | TokenKind::Eof
                    ) {
                        self.bump();
                    }
                    return scope;
                }
            }
            if !self.eat(&TokenKind::Comma) || self.at(&TokenKind::RParen) {
                break;
            }
        }
        scope
    }

    /// `deprecated "message" fix expression` and its line break, before a
    /// function (spec 12.6).
    pub(crate) fn deprecation(&mut self) -> Option<Box<Deprecation>> {
        let start = self.span();
        if !self.eat_kw(Keyword::Deprecated) {
            return None;
        }
        let message = match self.at(&TokenKind::StrStart).then(|| self.string()) {
            Some(ExprKind::Str(parts)) => match parts.as_slice() {
                [StrPart::Text(t)] => t.clone(),
                _ => String::new(),
            },
            _ => {
                self.error(
                    start,
                    Code::Syntax,
                    "say what to use instead, in quotes: `deprecated \"use refund_order instead\"`",
                );
                String::new()
            }
        };
        let fix = self.at_word("fix").then(|| {
            self.bump();
            self.expr()
        });
        let span = self.span_from(start);
        self.skip_newlines();
        Some(Box::new(Deprecation { message, fix, span }))
    }
}
