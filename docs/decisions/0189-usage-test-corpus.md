# 0189. Usage tests: every way to use every item, checked and published

- **Status:** Accepted (a maintainer chose 2026-12-07 and 2026-12-08: in this repo, layout variants made by the tool, a public dataset, and the choices below)
- **Date:** 2026-12-08
- **Changes:** new folder [tests/usage/](../../tests/usage/README.md) with its [format](../../tests/usage/format.md); new [docs/architecture/usage-tests.md](../architecture/usage-tests.md); spec [12.8](../spec/12-maintainability.md#128-stable-and-experimental-features) (decision [0190](0190-stable-and-experimental-features.md)); AGENTS.md sections 5 and 9
- **Note (2026-12-09):** the tool is `kavach-usage-corpus`, a repo-only binary in `tools/usage-corpus/`, not a `kavach usage` command: a maintainer asked that nothing for the repository's own tests be confused with tools for developers who write Kavach. Where this record says `kavach usage`, read `kavach-usage-corpus`.

## Context

The conformance tests check one spec rule per file. They don't check the ways people actually use a feature: a method with every kind of argument, in a chain, inside a task, at its limits, written over several lines, declared with `let` and with `const`, inside a dict of lists. Bugs live where two features meet, and the conformance tests rarely put two together.

A maintainer also wants these programs as training data, so AI models can help developers write Kavach. Each program should be small, correct, checked, and described in one sentence.

The set will be large: about 2,000 items, each used in many ways, and kept for every version after 1.0. It has to stay easy for people to read, cheap for AI tools to search, and it must not repeat itself from one version to the next.

## Decision

1. **A new folder, `tests/usage/`, in this repo.** A case changes in the same commit as the language change that affects it. It is organized by subject: a folder per keyword, operator, type family, method and stdlib module, never deeper than four levels. Everything else a case touches goes in its `Uses:` header.
2. **Fourteen categories for things you call**: `basic`, `forms`, `layout`, `inputs`, `types`, `nest`, `chain`, `places`, `mix`, `edges`, `misuse`, `fails`, `recipes`, `stages`. **Every case runs at every stage** (`check`, `run`, `build`, `release`, `test`), and the stages must agree; `stages` cases show where the stage changes the result, such as a value known while compiling against the same value worked out while running. **Six dimensions for things you store**: `limits`, `literals`, `declare`, `convert`, `ops`, `shapes`. Each item kind has the categories it must cover.
3. **Three kinds of file.** A `.kav` case for one program. A `.cases.toml` table for a family of cases that differ only in values. A `.matrix.toml` matrix for cases that are the product of several choices, made by the tool at a chosen strength: `each`, `pairwise` (the default), `3-wise` (concurrency) or `full` (edge values). A combination holds at most one bad value.
4. **Layout variants are made by the tool**, not stored: spacing, line breaks, comments.
5. **Expected results come from the spec, never from a run.** Generated combinations are checked by their results and by checks such as `engines-agree`. Both engines must print the same. `Source:` says whether a person or an AI wrote the case.
6. **Compile errors are checked by their code** (spec 13.6), never by their wording.
7. **Headers from the start**: `Source`, `Fix` (the corrected code of a `misuse` case), `Known-bug` (a correct case that fails because of a compiler bug; it fails the run when it starts passing), and `Schema`.
8. **Versions.** `Since:` is stamped once, and cases written before 1.0 say `1.0.0`. `Changed:` records each change. Old versions live on release branches, not in folders. After 1.0, a case whose result changes in a minor or patch version is a breaking change, and the check refuses it.
9. **Indexes at three levels**, plus views by spec section, version, gaps and known bugs. Each case's kind (positive, negative, failure, warning) is worked out from its `expect` lines.
10. **Commands answer questions**, so neither people nor AI read folders to search: `kavach usage gaps`, `failing`, `show`, `find`, `affected`, `new`, `check`, `index`, `rewrite` and `export`. Output is one line per fact, and failures are grouped by cause.
11. **The dataset is public.** It is published with each release under the code's license. Wrong code is marked `valid: false`, a `misuse` case's fix is included, and a fixed one case in ten is held out for evaluation.
12. **Limits the spec doesn't give** are not guessed. They go into the chapter's Open questions, and cases wait for them. The first ones found, a maintainer settled (2026-12-08): no limit in the language on parameters, arguments, nesting or sizes but memory, and running out of stack or memory is a panic or a `MemoryError`, never a crash (spec [2.25](../spec/02-types/25-limits.md), [3.13](../spec/03-functions.md#313-no-limit-on-parameters-and-arguments)).
13. **The cases are written now and run before 1.0.** Until the tool is built, nothing runs them.

## Consequences

- Every way of using a feature is written down in one place, with what it must do. Bugs where features meet are found before users find them.
- After 1.0, the cases are the list of what a release must not break.
- Most cases come from a few hundred tables and matrices, not tens of thousands of files.
- AGENTS.md section 5 asks for as few hand-written test files as possible. The corpus is an exception, because it is a dataset as well as tests. Tables, matrices and generated layout variants keep the files written by hand few.
- AGENTS.md section 5 forbids failing tests. A `Known-bug:` case fails on purpose and is not counted as a failure while it does. AGENTS.md now says so.
- Work to do: the `kavach usage` tool, the item catalog, and the coverage of every item on the website first, then of the rest.
- Writing cases from the spec finds places where the spec says too little. Each one becomes an open question.

## Alternatives considered

- **A separate repository.** Rejected: cases would fall behind the language, and a change and its cases couldn't land together.
- **Folders by every dimension** (`types/int8/limits/const/…`). Rejected: a case that combines five things would need five folders or five copies, and the tree would pass four levels.
- **Every combination in full.** Rejected: it never ends. A function's choices alone multiply to about 140,000. Pairwise coverage catches most bugs, which need two things to meet, for about a hundred cases.
- **Expected results copied from a run (snapshots).** Rejected: a bug in today's compiler would become the expected result, and the dataset would teach it.
- **Version folders (`v1/`, `v2/`).** Rejected: every version would copy the last. Release branches keep each version's cases without copies.
- **Checking compile errors by their wording.** Rejected: rewording one message would break hundreds of cases. The codes of 13.6 are stable.
