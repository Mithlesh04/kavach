// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! The command list `kavach --help` prints, and each command's own part
//! of it for `kavach <command> --help` (spec 10.5).

use std::process::ExitCode;

pub(crate) const HELP: &str = "kavach: the Kavach programming language

usage:
  kavach new <name>         create a project (spec 10.5); inside one, run, build,
                            test and check need no file: they use src/main.kav,
                            or the main file `[layout]` names (spec 10.3)
  kavach ai-rules [--append]   write the rules for AI tools, AGENTS.md and CLAUDE.md, in a
                            project that is already there; a file of yours is left as it
                            is, or gets them at its end with --append (spec 13.16)
  kavach run <file.kav> [args…]   check a file, then run it with these arguments
  kavach run <file.kav> --fn <name>   run that function, which takes no arguments,
                            instead of main, and print what it gives (spec 10.9);
                            with --native before the file, as native code
  kavach run --native <f>   compile it to machine code first (a growing subset)
  kavach run --dry-run <f>  run it and change nothing outside it: files are read for real,
                            writes go to memory, other capability calls are simulated (spec 8.5)
  kavach run --record <journal> <f>   write down what it gets from outside: the clock,
                            random numbers, environment variables, files read (spec 10.18)
  kavach run --replay <journal> <f>   run it again with the answers the journal holds
  kavach run --watch <f>    run it again each time a file of the project changes (spec 10.5)
  kavach run --hot <f>      swap in changed functions while it runs, keeping its values (spec 10.5);
                            with --native, in native code
  kavach run --tracy <f>    show its spans and GPU work live in the Tracy profiler;
                            `kavach build --tracy` builds a program that does (spec 14.12)
  kavach run --watch-nan <f>   panic at the first float operation that gives NaN;
                            `kavach build --watch-nan` builds a program that does (spec 5.9)
  kavach run --env-file <path> | --env NAME=value | --no-env-file <f>
                            which .env file and which variables the program gets;
                            `test` and `build` take them too (spec 10.13)
  kavach build [--compress[=max]] <file.kav> [-o <out>]   write an executable (named after the file), packed smaller if asked
  kavach build --release <file.kav> [-o <out>]   a release build: only `pub` functions' contracts
                            (spec 7.4), warnings stop it (spec 12.7); [build.release] sets both
  kavach build --debug <file.kav> [-o <out>]   for a debugger: not optimized, so it shows every
                            value; editors pass it (spec 10.5)
  kavach build --bundle <file.kav> [-o <dir>]   write it as an app for this system:
                            a .desktop file on Linux, an .app folder on macOS (spec 10.17)
  kavach build --lib <lib.kav> [-o <dir>]   write a shared library and a C header
                            for other languages (spec 10.10)
  kavach test <file.kav> [--seed N] [--deep]
                            run its examples and `test` blocks, then generated
                            tests for every function (spec 11)
  kavach test <file.kav> --fn <name>   only that function's examples and
                            generated tests; `Type.method` for a method (spec 10.9)
  kavach test <file.kav> --test <name>   only the `test` block of that name (spec 10.9)
  kavach test <place>       only the tests of `orders`, `orders.total_paid` or `orders.test:14`'s (spec 13.14)
  kavach test <file.kav> --real-ai   also the `test` blocks that ask a real model,
                            which costs money (spec 11.8)
  kavach test <file.kav> --keep   found cases that now pass become `example`s
  kavach check <file.kav>   only check it for errors
  kavach eval [--in <module>] \"<expression>\"   work out one expression and print its value: in a
                            project with its modules, or as if in that one (spec 13.14)
  kavach fmt [files or folders] [--check]   set the layout of these, or of every file
                            of the project and its workspace members; --check only lists what isn't (spec 12.7)
  kavach add <name> --path <folder>   add a dependency from a folder (spec 10.12)
  kavach add <name> --git <url> [--tag T | --branch B | --rev C] [--dir <folder in it>] [--unsafe]
                            add one from git; both fetch it and write kavach.lock
  kavach update             fetch every git dependency again, rewrite kavach.lock (spec 10.12)
  kavach audit [--fail-on-unsafe] [--format json]   list unsafe code, revealed secrets, capability
                            use and files with a length limit of their own (spec 10.5)
  kavach audit --panics [--format json]   list each place that can panic, and what generated
                            tests and contracts show of it; exit code 1 if one crashes (spec 11.10)
  kavach audit verify <log> [--key <public key>]   check an audit log's chain and signatures (spec 8.6)
  kavach api check [--against <ref>]   list what would break a library's users since its
                            last git tag, or that tag, branch or commit (spec 12.5)
  kavach approvals                          the requests the project's agents wait on (spec 8.3)
  kavach approve <id> --as <name>           approve one
  kavach deny <id> --as <name> [--reason <text>]   refuse one
  kavach agents list                        the project's agents and their events (spec 8.11)
  kavach agents pause|resume <Agent> --as <name>   pause or resume one
  kavach agents cancel <id> --as <name> [--reason <text>]   end an event for good
  kavach agents retry|drop <id> --as <name>        retry or delete an event set aside
  kavach proto file.kav                     print the .proto file for the program's types (spec 14.14)
  kavach svd chip.svd                       print typed register blocks for the chip it describes (spec 6.5)
  kavach check --format json [--context] <file.kav>   one compact JSON line per message; with
                            --context, the line of code too
  kavach fix [files or folders]   apply the fixes that have one right answer and add no error (spec 12.7)
                            to these, or to every file of the project and its workspace members
  kavach fix <file>:<line> [--option N]   show the ways to fix the crash generated tests find on that
                            line, or write one of them into the file (spec 11.10)

tools for AI assistants (spec 13), which save reading whole files:
  kavach outline <place>… [--short]  (o)    declarations without function bodies, or one line for each
  kavach find <text or pattern> [file or folder] [--comments] [--all]  (f)   declarations, variables and tests by name,
                            or comments by their text
  kavach callers <name> [file or folder] [--all]  (u)   every use of a name
  kavach read <place>…  (r)                 the lines of a place: `orders.total_paid`, its `/doc`, `/sig`,
                            `/body` or `/require`, `orders:40-80`, `src/orders.kav`, or a folder (spec 13.13);
                            --find <text or pattern>, last, shows only the lines that have it
  kavach count <place>… [--kinds]  (n)      its lines of code, of comments and blank; or its functions, types, tests, contracts
  kavach edit replace|before|after|delete <place> [file.kav]  (e)   change a place; the new code is on standard input;
                            lines need the mark `read` gives: `orders:40-80#a3f1`,
                            or `orders:40-80#a3f1/52` for some of them (spec 13.13)
  kavach edit text <place> '<old>' '<new>' [file.kav]   change a text that is in the place exactly once;
                            it needs no mark (spec 13.13)
  kavach edit -             several changes from standard input, all or none: `>>> replace <place>` before
                            each, `>>> end` last; --dry-run shows a change and saves nothing
  kavach move <from> <to>  (mv)             a file, a folder or a module, or a declaration to another module;
                            every `use` and the settings that name it follow (spec 13.13)
  kavach delete <file, folder or name>  (rm) refused while something uses it; --dry-run here and above saves nothing
  kavach run|test|check|eval --short [--limit <seconds>] …  (x, t, c, v)   a short answer: errors in one line,
                            only failed tests, the first and last lines; stopped after 30 s
  kavach output [40-80 | --find <text or pattern>]  (p)   the whole output of the last --short command (spec 13.14)
  kavach query uses <Capability> [file or folder]  functions that can touch it
  kavach query fails <ErrorType> [file or folder] functions that can fail with it
  kavach query type <Name> [file.kav]             a type's fields, variants and methods
  kavach query tokens [--format json] <files or folders>   where each name comes from, one JSON line per file
  kavach context <name> [file.kav] [--budget N]   its code plus what it uses (default 2000 tokens)
                            query and context need no file inside a project,
                            and answer from its index, .kavach/index (spec 13.9)
  kavach rename <name> <new name> [file.kav]   rename a declaration and every use of it: `total_paid`,
                            `Order`, `Order.amount` or `orders.Order` (spec 13.5)
  kavach do \"f total | r && c\"              several commands at once: `|` gives what was found to the next,
                            `&&` goes on only if it worked, `;` always (spec 13.15)
  kavach edit add-field <Type> \"<field>\" [file.kav]   add a field after the type's others;
  kavach edit add-param <fn> \"<parameter>\" [value] [file.kav]   add a parameter, and the value in every call;
                            rename and edit save nothing when the program would not compile
  kavach mcp                                serve all of these to AI assistants over MCP (stdin/stdout)
  kavach lsp                                serve errors as you type to an editor (LSP, stdin/stdout)
  kavach --version                          the compiler's version and commit
  kavach version <program>                  what built an executable, when and how (spec 10.5)
";

/// The commands `kavach` takes, as `main.rs` matches them.
const COMMANDS: &str = "new ai-rules add update audit api approvals approve deny agents proto svd fmt \
    run eval build test check outline find callers read count context query rename edit move delete output do fix mcp lsp version help";

fn commands() -> impl Iterator<Item = &'static str> {
    COMMANDS.split_whitespace()
}

/// Commands spec 10.5 lists that are not built yet.
const NOT_BUILT: &[&str] = &["repl"];

/// Arguments no command takes: an unknown command names the closest one;
/// a known one shows its own usage. Exit code 2 (wrong usage).
pub(crate) fn wrong(args: &[String]) -> ExitCode {
    let Some(command) = args.first().map(String::as_str) else {
        eprint!("{HELP}");
        return ExitCode::from(2);
    };
    if NOT_BUILT.contains(&command) {
        not_built(command);
    } else if let Some(write) = meant(args) {
        eprintln!("error: {write}");
    } else if !commands().any(|c| c == command) {
        let closest = commands()
            .map(|c| (distance(command, c), c))
            .filter(|(d, c)| *d <= 2 && *d < c.len())
            .min();
        match closest {
            Some((_, c)) => eprintln!("error: unknown command `{command}`; did you mean `{c}`?"),
            None => eprintln!("error: unknown command `{command}`"),
        }
        eprintln!("`kavach --help` lists the commands");
    } else {
        eprintln!("error: `kavach {command}` doesn't take these arguments; its usage:");
        eprint!("{}", usage(command));
    }
    ExitCode::from(2)
}

/// What to write for a command line in another tool's words, or with a
/// part missing or in another place.
fn meant(args: &[String]) -> Option<String> {
    let (command, rest) = args.split_first()?;
    let rest = rest.join(" ");
    if command.ends_with(".kav") {
        return Some(format!(
            "to run a program, write `kavach run {}`",
            args.join(" ")
        ));
    }
    let ours = match command.as_str() {
        "init" | "create" => "new",
        "install" | "get" => "add",
        "start" | "exec" => "run",
        "compile" => "build",
        "format" => "fmt",
        "lint" | "vet" => "check",
        "watch" | "dev" => "run --watch",
        "-v" | "-version" => "--version",
        _ if !commands().any(|c| c == command) => return None,
        _ => return misplaced(command, &args[1..]),
    };
    let whole = format!("kavach {ours} {rest}");
    Some(format!(
        "unknown command `{command}`: write `{}`",
        whole.trim_end()
    ))
}

/// A known command whose flag comes after the file, or that has no file
/// and is in no project.
fn misplaced(command: &str, rest: &[String]) -> Option<String> {
    let file = rest.iter().position(|a| a.ends_with(".kav"));
    if let Some(at) = file {
        let own = usage(command);
        let flag = rest[at + 1..]
            .iter()
            .find(|a| a.starts_with("--") && own.contains(&format!("kavach {command} {a}")))?;
        return Some(format!(
            "`{flag}` goes before the file: write `kavach {command} {flag} {}` (spec 10.5)",
            rest[at]
        ));
    }
    let takes_file = matches!(command, "run" | "build" | "check" | "test");
    (rest.is_empty() && takes_file).then(|| {
        format!(
            "give a file, as in `kavach {command} app.kav`, or run it in a project's folder: `kavach new my-app` makes one (spec 10.5)"
        )
    })
}

/// Says that `command`, which spec 10.5 lists, is not built yet.
pub(crate) fn not_built(command: &str) {
    eprintln!("error: `kavach {command}` is not built yet (spec 10.5)");
}

/// How many letters to add, remove or change to make `a` into `b`.
pub(crate) fn distance(a: &str, b: &str) -> usize {
    let b: Vec<char> = b.chars().collect();
    let mut row: Vec<usize> = (0..=b.len()).collect();
    for (i, ca) in a.chars().enumerate() {
        let mut diagonal = row[0];
        row[0] = i + 1;
        for (j, cb) in b.iter().enumerate() {
            let above = row[j + 1];
            row[j + 1] = (diagonal + usize::from(ca != *cb))
                .min(row[j] + 1)
                .min(above + 1);
            diagonal = above;
        }
    }
    row[b.len()]
}

/// `kavach <command> --help` (or `-h`): the lines of `HELP` about that
/// command, with the lines that go on under them; all of it for a
/// command it doesn't name.
pub(crate) fn for_command(args: &[String]) -> Option<ExitCode> {
    let help = |flag: &String| matches!(flag.as_str(), "--help" | "-h");
    let (command, words) = args.split_first()?;
    // `kavach help run`, and `kavach version` as other tools have it.
    match (command.as_str(), words) {
        ("help", [of]) if commands().any(|c| c == of) => {
            print!("{}", usage(of));
            return Some(ExitCode::SUCCESS);
        }
        ("version", []) => {
            println!("kavach {}", kavach_driver::compiler_version());
            return Some(ExitCode::SUCCESS);
        }
        _ => {}
    }
    // `kavach audit verify` is the one command of two words.
    let asked = match words {
        [second, flag, ..] if command == "audit" && second == "verify" => help(flag),
        [flag, ..] => help(flag),
        [] => false,
    };
    if !asked {
        return None;
    }
    if !commands().any(|c| c == command) {
        return Some(wrong(args));
    }
    print!("{}", usage(command));
    Some(ExitCode::SUCCESS)
}

/// The lines of `HELP` about `command`, with the lines that go on under
/// them; all of it for a command it doesn't name.
pub(crate) fn usage(command: &str) -> String {
    let mut out = String::new();
    let mut inside = false;
    for line in HELP.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with("kavach ") {
            let words = trimmed.split_whitespace().nth(1).unwrap_or("");
            inside = words == command;
        } else if !line.starts_with("    ") {
            inside = false;
        }
        if inside {
            out.push_str(line);
            out.push('\n');
        }
    }
    if out.is_empty() {
        out = HELP.to_string();
    }
    out
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_command_shows_only_its_own_lines() {
        let build = super::usage("build");
        assert!(build.contains("kavach build --lib"), "{build}");
        assert!(
            build.contains("for other languages (spec 10.10)"),
            "{build}"
        );
        assert!(!build.contains("kavach run"), "{build}");
        assert_eq!(super::usage("nosuch"), super::HELP);
    }

    #[test]
    fn a_misspelled_command_finds_the_closest() {
        assert_eq!(super::distance("chek", "check"), 1);
        assert_eq!(super::distance("", "fix"), 3);
        assert_eq!(super::distance("tset", "test"), 2);
    }

    /// Every command `main.rs` matches is in `COMMANDS` and has lines of
    /// its own in the help; every command of spec 10.5 is in the help or
    /// listed as not built.
    #[test]
    fn every_command_has_help() {
        let main = include_str!("main.rs");
        let mut matched: std::collections::BTreeSet<&str> = main
            .lines()
            .filter_map(|l| l.trim_start().strip_prefix("[\""))
            .filter_map(|l| l.split('"').next())
            .filter(|c| !c.starts_with('-'))
            .collect();
        matched.extend(crate::code_tools::SHORT.iter().map(|(_, long)| *long));
        let listed: std::collections::BTreeSet<&str> = super::commands().collect();
        assert_eq!(matched, listed);
        for c in super::commands().filter(|c| *c != "help") {
            assert_ne!(
                super::usage(c),
                super::HELP,
                "`kavach {c}` has no help lines"
            );
        }
        let spec = include_str!("../../../docs/spec/10-modules-and-packages/05-command-line.md");
        for row in spec.lines().filter_map(|l| l.strip_prefix("| `")) {
            let Some(rest) = row.strip_prefix("kavach ") else {
                // A row of options, as `--env-file <path>`.
                let option = row.split([' ', '`']).next().unwrap_or("");
                assert!(
                    super::HELP.contains(option),
                    "10.5 lists `{option}`; the help doesn't"
                );
                continue;
            };
            let word = rest.split([' ', '`']).next().unwrap_or("");
            if word.starts_with('<') || super::NOT_BUILT.contains(&word) {
                continue;
            }
            let named = format!("kavach {word}");
            assert!(
                super::HELP.contains(&named),
                "10.5 lists `{named}`; the help doesn't"
            );
        }
    }
}
