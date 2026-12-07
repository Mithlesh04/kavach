# embed

`embed(path) -> Bytes` takes a file into the program when it is compiled. The path is written as text, with `/`, from the package's root, and stays inside the package; a wrong path is a compile error. It is in the prelude and needs no capability; a function of the program named `embed` hides it. Spec [10.16](../../../../docs/spec/10-modules-and-packages/16-embedded-files.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-bytes-of-a-file](basic-bytes-of-a-file.kav) | basic | positive | a file's bytes |
| [inputs-path-in-backticks](inputs-path-in-backticks.kav) | inputs | positive | the path in backticks, with no `{…}` |
| [nest-index-the-result](nest-index-the-result.kav) | nest | positive | indexed where it is called |
| [chain-bytes-to-text](chain-bytes-to-text.kav) | chain | positive | `.text()`, `trim`, `upper` |
| [edges-unicode-as-utf-8-bytes](edges-unicode-as-utf-8-bytes.kav) | edges | positive | `é` as two bytes |
| [edges-own-function-hides-it](edges-own-function-hides-it.kav) | edges | positive | the program's own `embed` is called instead |
| [mix-compare-two-files](mix-compare-two-files.kav) | mix | positive | two files compared with `==` |
| [misuse-backslash-in-the-path](misuse-backslash-in-the-path.kav) | misuse | negative | `\` in the path |
| [misuse-folder-given](misuse-folder-given.kav) | misuse | negative | a folder instead of a file |
| [misuse-value-in-a-template-path](misuse-value-in-a-template-path.kav) | misuse | negative | a `{…}` in the path |
| [misuse-bytes-used-as-text](misuse-bytes-used-as-text.kav) | misuse | negative | the `Bytes` given where a `String` goes |
| [recipes-tell-a-gif-by-its-header](recipes-tell-a-gif-by-its-header.kav) | recipes | positive | files told apart by their first bytes |
| [stages-file-changed-while-running](stages-file-changed-while-running.kav) | stages | positive | the file rewritten while the program runs: the bytes are the ones compiled in |

Not written: the warning for a file over 16 MiB, too large for a case.. Conformance tests already cover: [embed-gives-a-files-bytes](../../../conformance/10-modules/embed-gives-a-files-bytes/src/main.kav), [embedded-paths-start-at-the-package-root](../../../conformance/10-modules/embedded-paths-start-at-the-package-root/src/main.kav), [embedding-needs-no-capability](../../../conformance/10-modules/embedding-needs-no-capability/src/main.kav), [a-missing-embedded-file-is-a-compile-error](../../../conformance/10-modules/a-missing-embedded-file-is-a-compile-error.kav), [embedded-paths-stay-inside-the-package](../../../conformance/10-modules/embedded-paths-stay-inside-the-package.kav), [embedded-paths-are-not-absolute](../../../conformance/10-modules/embedded-paths-are-not-absolute.kav), [embedded-paths-are-written-as-text](../../../conformance/10-modules/embedded-paths-are-written-as-text.kav).
