# embed_dir

`embed_dir(path) -> {String: Bytes}` takes every file of a folder and its folders into the program when it is compiled. Each key is the file's path inside the folder, with `/`; names starting with `.` are skipped; the keys are in the order of their text. The path follows the rules of [embed](../embed/README.md). Spec [10.16](../../../../docs/spec/10-modules-and-packages/16-embedded-files.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-every-file-of-a-folder](basic-every-file-of-a-folder.kav) | basic | positive | two files, two keys |
| [forms.cases.toml](forms.cases.toml) | forms | positive, 5 rows | a path in quotes, in backticks, at the root, three folders down, with a `..` that stays inside |
| [inputs-path-in-backticks](inputs-path-in-backticks.kav) | inputs | positive | the path in backticks, with no `{…}` |
| [nest-index-the-result](nest-index-the-result.kav) | nest | positive | indexed where it is called |
| [chain-keys-joined](chain-keys-joined.kav) | chain | positive | `keys`, then `join` |
| [edges-keys-in-text-order](edges-keys-in-text-order.kav) | edges | positive | `a.txt`, `a/z.txt`, `b.txt` |
| [edges-only-hidden-files](edges-only-hidden-files.kav) | edges | positive | a folder with only `.keep` gives an empty map |
| [edges-nested-icon-and-a-hidden-file](edges-nested-icon-and-a-hidden-file.kav) | edges | positive | a folder inside gives `menu/open.png`, and `.DS_Store` is skipped |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant looked up by a function |
| [mix-for-over-the-paths](mix-for-over-the-paths.kav) | mix | positive | a `for` loop over the keys |
| [misuse-file-given](misuse-file-given.kav) | misuse | negative | a file instead of a folder |
| [misuse-missing-folder](misuse-missing-folder.kav) | misuse | negative | a folder that isn't there |
| [recipes-list-migrations-in-order](recipes-list-migrations-in-order.kav) | recipes | positive | migrations listed in the order of their names |
| [stages-file-added-while-running](stages-file-added-while-running.kav) | stages | positive | a file added while the program runs isn't a key |
| n/a | layout | | made by the tool from the cases above; no line break changes a call's meaning (1.1) |
| n/a | types | | `embed_dir` always gives `{String: Bytes}` (10.16); what the bytes become is the `chain` case |
| n/a | fails | | the folder is read when the program is compiled and never while it runs (10.16), so nothing can fail then: a missing folder or a file given is refused while compiling, as the `misuse` cases show |

Conformance tests already cover: [embed-dir-gives-each-file-by-its-path](../../../conformance/10-modules/embed-dir-gives-each-file-by-its-path/src/main.kav), [embed-dir-skips-names-starting-with-a-dot](../../../conformance/10-modules/embed-dir-skips-names-starting-with-a-dot/src/main.kav).
