# 0161. Hooks: a marker, an id for each call site, and a compile-time check

- **Status:** Accepted (a maintainer's choice, 2026-12-02)
- **Date:** 2026-12-02
- **Changes:** spec [3.11](../spec/03-functions.md#311-hooks), [1.6](../spec/01-basics/06-keywords.md#16-keywords) (`hook`), [10.2](../spec/10-modules-and-packages/02-use.md) (`site_id`); the parser, the checker (`hooks.rs`), the interpreter and KIR

## Context

The UI framework a maintainer plans keeps each component's state the way React does: `use_state(0)` inside a component function. React finds a hook's state by the order of the calls, so a hook under an `if` or in a loop silently gets another hook's state. React checks its "rules of hooks" with a lint; Dioxus and Yew check nothing and panic or give the wrong state. Compose gives each call site an identity in its compiler instead.

A Kavach package can't do either: no function knows where it was called from, and decision 0108 rules out wrappers a program writes itself. It says a need that keeps coming up "becomes a clause the compiler knows and checks". The UI research asked for one (to-do step 7, item 2, ask 24). On 2026-12-02 a maintainer chose a marker on a function, an id the compiler gives each call site, and a compile error for a call under `if`, `match`, a loop or a lambda, each in its smallest form ("do not make Kavach over-engineered").

## Decision

**1. `hook fn` marks a hook.** `hook` is a keyword only before `fn`, as `gpu` and `audited` are, so no word becomes reserved. Only top-level functions can be hooks, and not `main`.

```kavach
hook fn use_label(name: String) -> String {
    `{name}#{site_id()}`
}
```

**2. Any code may call a hook, in its straight-line code.** A call inside an `if` or `if let` branch, a `match` arm, a loop, a lambda or a `spawn` is a compile error with a help line. So is a call in a contract, an `example` or a parameter's default, and a hook used as a function value. The `if`'s condition, the `match`'s value and the `for`'s list run once, so they may call one. No `component` marker is needed: a component is an ordinary function.

**3. `site_id()` reads the id.** A prelude function, only for a hook's own body, giving an `Int`.

**4. The ids.** The compiler numbers every call of a hook, 1, 2, 3 and on, in the order written. Called from code that isn't a hook, the id is the call's number `n`. Called from a hook with id `outer`, it is `outer * 1_000_003 + n`, wrapping. The interpreter keeps a hook's id in its call's frame. KIR gives each hook one more parameter, which every call passes, so both native backends get it with no change of their own.

## Consequences

- A hook under `if` or in a loop is caught before the program runs, with no lint to install.
- A framework can key state by `site_id()` instead of by call order, so a skipped hook can't shift the others.
- Nested hooks get different ids for each place they are reached from. Ids are the same on every run of the same program, but not after an edit that adds a call before them.
- Holes, written in chapter 3's open questions: an early `return`, `and`, `or`, `??` and `catch` before a hook call aren't refused, and a plain function that calls a hook may itself be called in a loop.

## Alternatives considered

- **A hidden parameter the hook names itself** (`hook fn use_state(first: T, site: Site)`). Rejected: the signature would show a parameter no caller writes.
- **`hook.site()`, a standard library module.** Rejected: it needs `use`, and a module for one function.
- **A `Site` type, or the path of call sites as a list.** Rejected: an `Int` is enough to key a dict, and a list would be built on every call.
- **Only hooks may call hooks, with a `component` marker on the outermost.** Rejected: a second marker, and components could no longer be passed as values.
- **One slot per call site with no order rule, as in Compose** (state allowed under `if`, keys for loops). Not chosen: a maintainer chose React's rules; the ids make it possible later.
- **A random-looking hash of each place.** Rejected: numbers in written order are easier to read when debugging, and the same in both backends.

## Note, 2026-12-06

A maintainer settled two of this record's open points (spec [3.11](../spec/03-functions.md#311-hooks)): a function that calls a hook is a hook too, so it gets an id at each place it is called and its callers follow the hook rules (`main` and methods excepted); and a hook call is a compile error after an early `return`, `try` or `fail`, on the right of `and`, `or` or `??`, and inside a `catch`. Keys (`hook(key: k)`, an `Int` or a `String` joined into the id with XXH64) were built on 2026-12-06 (spec 3.11).

Later the same day a maintainer made methods follow the same rule: a method that calls a hook is a hook, with an id at each place it is called. A method that implements an interface's or a capability's method can't call a hook, as a call through the interface, or one the language makes (`drop`, `compare`), can't tell which method runs.
