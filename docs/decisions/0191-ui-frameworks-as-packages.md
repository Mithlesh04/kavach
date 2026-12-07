# 0191. UI frameworks are packages: no `std.ui`

- **Status:** Accepted (a maintainer's choice, 2026-12-08)
- **Date:** 2026-12-08
- **Amends:** [0017](0017-native-platform-and-speed-targets.md), which put a UI toolkit, `std.ui`, in the standard library for Phase 4
- **Changes:** the [roadmap](../vision/roadmap.md)'s Phase 4, [platform](../vision/platform.md)'s "User interfaces", the opening of spec [14.22](../spec/14-standard-library/22-window/README.md), and the [to-do](../vision/todo.md)

## Context

Decision 0017 made a native platform, and its list ended with a UI toolkit, `std.ui`, after the core platform (Phase 4).

Since then, a maintainer has planned a UI framework in its own repository: desktop apps written in an HTML, React and CSS-like style (to-do step 7, item 2). The framework asked Kavach only for what plain Kavach can't do: talk to the system, the GPU, C libraries and the compiler. Each of those asks was built in the module that owns it, not in a UI module:

- windows, input, text input and desktop preferences in `std.window` (spec 14.22);
- clipping, blending and canvases in `std.gpu` (spec 14.24);
- shaping, installed fonts and glyph atlases in `std.font` (spec 14.31);
- dialogs and crash reports in `std.app` (spec 14.30);
- hooks, provided values and tagged literals in the language (spec 3.11, 3.12, 10.15).

Everything else stays in the framework: components, state, layout, styles, widgets and renderers. A `std.ui` would put one framework's choices (its markup, state model and styling) in the standard library, where they can't change without breaking every program, and it would repeat the planned framework's work.

## Decision

1. **There is no `std.ui`.** UI frameworks are packages: components, state, layout, styles, widgets and renderers.
2. **The native parts a UI needs go into the modules that own them:** `std.window`, `std.gpu`, `std.font` and `std.app`, or the language when only the compiler can do it. A new ask goes there too. For example, a screen reader's accessibility tree goes into `std.window`.
3. **Each such part is general.** Games, tools, charts, editors and media apps use the same windows, drawing and fonts.
4. **What changes in 0017:** "a UI toolkit" in its decision 1 and decision 4 now means these native parts, not a toolkit. `std.ui` leaves its list of new modules. Embedded targets, the speed targets and the rest of 0017 stay as they are. Where [0104](0104-windows-through-winit.md) names `std.ui`, read "UI frameworks".

## Consequences

- The standard library stays small, as 0017 already asks for everything else.
- Frameworks change at their own pace, and more than one can exist.
- Every effect is still checked: a framework reaches the system only through the standard library's modules and their capabilities, or through C, which `kavach audit` shows.
- Worse: Kavach ships no UI toolkit of its own. A newcomer picks a package, and packages vary in quality, the risk 0017 named. The parts where safety and speed matter most (the system, the GPU, capabilities) stay in the standard library.
- The roadmap, platform and spec 14.22 no longer promise `std.ui`. Web (WASM) and mobile still need these native parts in Phase 4.

## Alternatives considered

- **`std.ui` in the standard library (0017 as written):** one toolkit for everyone, but its markup, state and styling choices would be fixed there, and it would repeat the planned framework.
- **A small `std.ui` core (layout and a few widgets) with frameworks on top:** it still fixes a layout and widget model for every framework, and none of it needs the system or the compiler.
