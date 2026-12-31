# 12. Maintainability at scale

Conformance tests for spec chapter [12. Maintainability](../../../docs/spec/12-maintainability.md). Format: [../README.md](../README.md). This folder's [kavach.toml](kavach.toml) sets small limits, so the tests stay short.

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 12.1 | [files-over-the-limit-fail.kav](files-over-the-limit-fail.kav) | A file longer than `file_lines` is a compile error. | compile error |
| 12.1 | [every-line-counts.kav](every-line-counts.kav) | Every line counts toward the file limit, including comments and blank lines. | compile error |
| 12.1 | [long-functions-only-warn.kav](long-functions-only-warn.kav) | A function longer than `fn_lines` is only a warning, even under `level = "error"`; the program still runs. | warning |
| 12.1 | [fn-lines-count-the-body-only.kav](fn-lines-count-the-body-only.kav) | `fn_lines` counts a function's body, from its `{` to its `}`; its signature and contracts don't count. | warning |
| 12.1 | [limit-exceptions-live-in-kavach-toml.kav](limit-exceptions-live-in-kavach-toml.kav) | A file can get its own limit in `[limits.files]` of kavach.toml. | runs |
| 12.1 | [excluded-files-have-no-limit.kav](excluded-files-have-no-limit.kav) | A file that `[limits] exclude` names has no limit, for its lines or its functions'. | runs |
| 12.1 | [included-text-files-are-counted/](included-text-files-are-counted/src/main.kav) | Another text file that `[limits] include` names has the same limit: too long, it is a compile error. | compile error |
| 12.1 | [generated-files-are-not-counted.kav](generated-files-are-not-counted.kav) | A file a Kavach tool made, which says so in its opening comments, isn't counted toward `file_lines`. | runs |
| 12.1 | [generated-files-get-no-unused-warnings.kav](generated-files-get-no-unused-warnings.kav) | A name nothing uses gets no warning in a file a Kavach tool made, which says so in its opening comments. | warning |
| 12.4 | [a-part-uses-only-what-the-architecture-allows](a-part-uses-only-what-the-architecture-allows/) | A `use` that breaks a rule of `[architecture]` is a compile error: a layer uses only itself and the layers after it, and a part with `may_use` only what it lists. | compile error |
| 12.6 | [deprecated-calls-warn.kav](deprecated-calls-warn.kav) | A call to a deprecated function gives a warning that shows its message; the function still works. | warning |
| 12.6 | [deprecated-fix-names-must-exist.kav](deprecated-fix-names-must-exist.kav) | The names in a `fix` expression must exist. | compile error |
| 12.6 | [deprecated-goes-before-a-function.kav](deprecated-goes-before-a-function.kav) | `deprecated` only goes before a function. | compile error |
