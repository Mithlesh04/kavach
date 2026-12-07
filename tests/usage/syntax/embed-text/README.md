# embed_text

`embed_text(path) -> String` takes a UTF-8 file into the program as text when it is compiled, its line ends kept. The path follows the rules of [embed](../embed/README.md); a dependency reads from its own root. Spec [10.16](../../../../docs/spec/10-modules-and-packages/16-embedded-files.md).

| Case | Category | Check | About |
|---|---|---|---|
| [basic-text-of-a-file](basic-text-of-a-file.kav) | basic | positive | a file's text |
| [inputs-path-in-backticks](inputs-path-in-backticks.kav) | inputs | positive | the path in backticks, with no `{…}` |
| [nest-as-an-argument](nest-as-an-argument.kav) | nest | positive | passed straight to a function |
| [chain-lines-to-capitals](chain-lines-to-capitals.kav) | chain | positive | `lines`, `map`, `upper`, `join` |
| [edges-unicode-text](edges-unicode-text.kav) | edges | positive | Devanagari text |
| [places-module-constant](places-module-constant.kav) | places | positive | a module constant's value |
| [places-dependency-reads-its-own-root](places-dependency-reads-its-own-root.kav) | places | positive | the same path read by a dependency and by the program |
| [misuse-misspelled-path](misuse-misspelled-path.kav) | misuse | negative | a file that isn't there |
| [misuse-folder-given](misuse-folder-given.kav) | misuse | negative | a folder instead of a file |
| [misuse-text-used-as-bytes](misuse-text-used-as-bytes.kav) | misuse | negative | the `String` given where `Bytes` go |
| [recipes-welcome-message-template](recipes-welcome-message-template.kav) | recipes | positive | a name put into an embedded message |
| [stages-file-changed-while-running](stages-file-changed-while-running.kav) | stages | positive | the file rewritten while the program runs: the text is the one compiled in |

Not written: a file that isn't UTF-8, which a `File:` can't hold. Conformance tests already cover: [embed-text-gives-a-files-text](../../../conformance/10-modules/embed-text-gives-a-files-text/src/main.kav), [embed-text-needs-utf-8](../../../conformance/10-modules/embed-text-needs-utf-8/src/main.kav).
