# shared.weak

`s.weak()` makes a `Weak<T>` that points to a `Shared<T>` without keeping it alive, for back-links that must not form a cycle. `w.shared()` gives the `Shared<T>` back while it lives, and `none` once it was freed. A `Shared` lives to the end of the block that holds it. Spec [6.2](../../../../docs/spec/06-memory.md#62-level-2-shared-state). This folder covers `weak.shared` too.

| Case | Category | Check | About |
|---|---|---|---|
| [basic-follow-a-back-link](basic-follow-a-back-link.kav) | basic | positive | a player's link back to its team |
| n/a | inputs | | takes nothing |
| [conformance: a-weak-gives-back-the-same-shared](../../../conformance/06-memory/a-weak-gives-back-the-same-shared.kav) | nest | conformance | `w.shared()?.get() ?? 0` |
| [conformance: weak-does-not-keep-its-shared](../../../conformance/06-memory/weak-does-not-keep-its-shared.kav) | chain | conformance | `Shared(5).weak().shared()` |
| [conformance: a-weak-gives-back-the-same-shared](../../../conformance/06-memory/a-weak-gives-back-the-same-shared.kav) | edges | conformance | `none` after the block that held the `Shared` ends |
| [misuse-weak-has-no-get](misuse-weak-has-no-get.kav) | misuse | negative | a `Weak` has no `get` |
| [recipes-sessions-that-ended](recipes-sessions-that-ended.kav) | recipes | positive | links to a live session and to one that ended |
| [stages-lives-to-the-end-of-its-block](stages-lives-to-the-end-of-its-block.kav) | stages | positive | the `Shared` lives to its block's end, not its last use, in native code too |

Already in the conformance tests ([tests/conformance/06-memory](../../../conformance/06-memory/README.md)): `a-weak-gives-back-the-same-shared`, `weak-does-not-keep-its-shared`, `a-weak-back-link-leaks-nothing`, `leaked-shared-cycles-are-reported`.
