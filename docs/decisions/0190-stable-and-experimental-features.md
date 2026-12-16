# 0190. Stable and experimental features

- **Status:** Accepted (a maintainer chose 2026-12-08: one list of experimental features in spec 12.8, and its first entries; experimental items get only basic usage tests; changed 2026-12-10, see the note)
- **Date:** 2026-12-08
- **Note (2026-12-10):** a maintainer changed the usage-test point: an experimental feature gets full usage cases, every category, as a stable one does. Being experimental still means it may change in a minor version.
- **Note (2026-12-16):** a stable part changes only with a new edition (spec [10.8](../spec/10-modules-and-packages/08-editions.md)), not with a "major version" as written below.
- **Note (2026-12-16, proposed for 1.0, for a maintainer's review):** the list grew before 1.0. See [the note at the end](#note-of-2026-12-16-the-list-for-10).
- **Changes:** new spec [12.8](../spec/12-maintainability.md#128-stable-and-experimental-features)

## Context

The usage tests ([decision 0189](0189-usage-test-corpus.md)) cover every item in many ways. A feature that is still changing would need its cases rewritten every few weeks. After 1.0, users also need to know which features they can depend on, and which may still change in a minor version.

The spec has no such marker today. Every section reads as equally settled.

## Decision

- Every feature in the spec is **stable** unless spec 12.8 lists it as **experimental**. One list, in one place.
- After 1.0, a stable feature changes only in a new major version, as 12.5 already requires of a package's `pub` API. An experimental feature may change in a minor version.
- A feature leaves the list when it settles. That change is recorded in the release notes.
- Usage tests cover an experimental feature with `basic` cases only, and every category once it is stable. (Changed 2026-12-10: every category from the start; see the note above.)
- A maintainer chose the first list (2026-12-08): GPU drawing, kernels and atomics, agents (chapter 8), `std.window`, `std.audio`, `std.input`, `std.app`, `std.font`, `std.image`, `std.tensor`, `std.table` and `std.vec`.

## Consequences

- Users and AI tools can tell from one list what may still change.
- The usage tests aren't rewritten for every change to a feature still being designed. (Since 2026-12-10 they are: experimental features get full cases.)
- Whether using an experimental feature should warn, or need a setting in `kavach.toml`, is not decided. It is an open question in chapter 12.

## Alternatives considered

- **A marker beside every section.** Rejected: the facts would be spread over fifteen chapters, and hard to check.
- **A compiler warning on every use, as Rust's `#![feature]` gate.** Not decided yet. It is the open question above.
- **No marker; everything stable at 1.0.** Rejected: features designed late, such as the game and UI work, would be frozen before they had any users.

## Note of 2026-12-16: the list for 1.0

Proposed, for a maintainer's review. Once 1.0 is out, a mark can be taken away, but a promise can't. So a feature is marked experimental when any of these is true:

1. **It is new.** It was built in the last weeks, and nobody outside the project has used it: `std.http`'s newer parts ([0300](0300-http-bodies-in-pieces.md) to [0303](0303-websocket-compression-message-by-message.md), [0244](0244-http-client-defaults.md), [0246](0246-http-serving-helpers.md), [0248](0248-http-tests-and-live-connections.md)), plugins, boards, streams, `Unknown`, types made from types, column layouts, `select`, hooks and provided values, recording and replaying, running hot, bindings for other languages, `std.video`.
2. **Its record is still Proposed,** or its spec section says "not built yet" or "for a maintainer's review" about its main rules.
3. **Reading its spec as a user found rules that would hurt to keep:** what a test's fakes hold by default, which results of `std.crypto` are secret, the finer rules of secrets, and the names, types and units of `std.http`'s helpers, the errors of `.wait()` and `.timeout`, and the other small rules the list names one by one.
4. **It depends on the machine or on another program** in ways not tried widely: the whole GPU chapter, not only drawing and kernels, `std.system`, `std.devices`, QUIC.

Kept stable though young, because programs can hardly be written without them: JSON names and unknown fields ([0290](0290-json-names-of-fields.md), [0306](0306-unknown-fields-are-the-developers-choice.md)), numbers in types (`Int<bits: n>`, `Int<range: …>`), distinct types, `on cores` loops, `embed`, `std.process` and `std.log`. They are the doubtful ones.
