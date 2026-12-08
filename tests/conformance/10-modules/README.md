# 10. Modules and packages

Conformance tests for spec chapter [10. Modules and packages](../../../docs/spec/10-modules-and-packages/README.md). Format: [../README.md](../README.md). Most tests are a small project: a folder with `kavach.toml` and `src/`; the header is in `src/main.kav`, and the other files of `src/` are its modules. A test that needs no other module is one `.kav` file.

| Spec | Test | Rule | Expects |
|---|---|---|---|
| 10.2 | [modules-share-pub-names/](modules-share-pub-names/src/main.kav) | `use` brings in another module; its `pub` names are used through it, or directly. | runs |
| 10.2 | [re-exports-show-names-from-other-files/](re-exports-show-names-from-other-files/src/main.kav) | `pub use` makes names declared in another module part of this one, the same declarations, also when re-exported again. | runs |
| 10.2 | [re-exports-name-items.kav](re-exports-name-items.kav) | `pub use` re-exports names, not a whole module. | compile error |
| 10.2 | [types-named-through-a-standard-module.kav](types-named-through-a-standard-module.kav) | A type written through the standard module that holds it (`regex.Regex`, `fs.FsError`, `wire.Credit`) works in parameters, results and errors, natively too. | runs |
| 10.2 | [a-standard-module-is-not-a-value.kav](a-standard-module-is-not-a-value.kav) | A module brought in with `use` is not a value: use one of its names. | compile error |
| 10.1 | [private-names-stay-private/](private-names-stay-private/src/main.kav) | A name without `pub` can't be used from another module. | compile error |
| 10.1 | [pub-agents-start-from-other-modules/](pub-agents-start-from-other-modules/src/main.kav) | An agent marked `pub` can be started from another module, and its handlers called there. | runs |
| 10.1 | [private-agents-stay-private/](private-agents-stay-private/src/main.kav) | An agent without `pub` can't be started from another module. | compile error |
| 10.1 | [private-methods-stay-in-their-package/](private-methods-stay-in-their-package/src/main.kav) | A method without `pub` can be called anywhere in its own package, but not from another. | compile error |
| 10.1 | [private-fields-stay-private/](private-fields-stay-private/src/main.kav) | A record field without `pub` can't be used from another module. | compile error |
| 10.1 | [records-with-private-fields-stay-in-their-module/](records-with-private-fields-stay-in-their-module/src/main.kav) | A record with a private field can be created only in its own module. | compile error |
| 10.1, 2.12, 2.20 | [decoding-makes-no-private-records/](decoding-makes-no-private-records/src/main.kav) | Outside its module, `json.decode<T>` can't make a record with a private field, such as the key of a sealed value. | compile error |
| 10.1, 2.12 | [decoding-sets-no-pub-read-fields/](decoding-sets-no-pub-read-fields/src/main.kav) | Outside its module, `json.decode<T>` can't make a record with a `pub(read)` field, even inside another type. | compile error |
| 10.1, 2.12 | [generic-decoding-makes-no-private-records/](generic-decoding-makes-no-private-records/src/main.kav) | A generic function that reads its type parameter from JSON can't be given a type with another module's private field. | compile error |
| 10.1, 2.12, 8.4 | [generic-asking-makes-no-private-records/](generic-asking-makes-no-private-records/src/main.kav) | A generic function that asks a model for its type parameter (`ask<T>`) can't be given a type with another module's private field. | compile error |
| 10.1, 2.12, 14.6 | [parsing-makes-no-private-records/](parsing-makes-no-private-records/src/main.kav) | Outside its module, `cli.parse<T>` can't make a record with a private field. | compile error |
| 10.1, 2.12 | [decoding-in-the-types-own-module/](decoding-in-the-types-own-module/src/main.kav) | A type's own module may read it from JSON, and give it to other modules. | runs |
| 10.1, 2.5 | [an-extend-in-the-package-sees-private-fields/](an-extend-in-the-package-sees-private-fields/src/main.kav) | An `extend` of a type in another file of the type's own package may read, change and build its private fields. | runs |
| 10.3 | [only-the-entry-has-main/](only-the-entry-has-main/src/main.kav) | Only the entry file can have `main`. | compile error |
| 10.12 | [dependencies-come-from-a-folder/](dependencies-come-from-a-folder/src/main.kav) | A dependency named by `path` is a package whose `src/lib.kav` is the module of that name; inside it, `use shapes` names its own module first. | runs |
| 10.12 | [a-package-names-its-own-root/](a-package-names-its-own-root/src/main.kav) | Inside a library's own project, its package name names its root module, as where it is a dependency. | runs |
| 10.12 | [dependencies-use-only-granted-capabilities/](dependencies-use-only-granted-capabilities/src/main.kav) | A dependency may use only the capabilities its entry grants in `can`; one without `can` must be pure. | compile error |
| 10.12, 8.1 | [an-interface-in-a-dependency-needs-no-grant-for-its-defaults/](an-interface-in-a-dependency-needs-no-grant-for-its-defaults/src/main.kav) | An interface's method in a dependency needs no grant for its package's default capabilities: only what its implementations use is checked against `can`. | runs |
| 10.12, 8.1 | [a-dependencys-implementation-still-needs-its-grant/](a-dependencys-implementation-still-needs-its-grant/src/main.kav) | An implementation in a dependency that uses a default capability its entry doesn't grant is still refused. | compile error |
| 10.12 | [grants-can-be-part-of-a-capability/](grants-can-be-part-of-a-capability/src/main.kav) | `can` may grant part of a capability: with `can = ["Fs.read"]` a dependency may read files but not write them. | compile error |
| 10.12 | [granted-capabilities-let-a-dependency-act/](granted-capabilities-let-a-dependency-act/src/main.kav) | A dependency whose entry grants a capability in `can` may use it. | runs |
| 10.12 | [dependencies-of-dependencies-get-no-more/](dependencies-of-dependencies-get-no-more/src/main.kav) | A dependency's own dependencies get at most what it was granted, whatever its `kavach.toml` says. | compile error |
| 10.13 | [env-values-are-secret.kav](env-values-are-secret.kav) | A value read with `env(name)` is a secret: it can't be printed unless revealed. | compile error |
| 10.13 | [env-fails-when-a-variable-is-not-set.kav](env-fails-when-a-variable-is-not-set.kav) | `env(name)` fails when the variable is not set, and `reveal` lets a value from it be shown. | runs |
| 10.7 | [c-calls-need-unsafe/](c-calls-need-unsafe/src/main.kav) | A C function is called only inside `unsafe`. | compile error |
| 10.7 | [c-functions-take-c-types/](c-functions-take-c-types/src/main.kav) | A C function takes numbers, booleans, `Ptr`s, records of those and `String`s, and gives numbers, booleans, `Ptr`s, records of those or nothing. | compile error |
| 10.7 | [c-dots-take-numbers-pointers-and-text/](c-dots-take-numbers-pointers-and-text/src/main.kav) | After a C function's `...`, an argument is a number, a `Ptr` or a `String`. | compile error |
| 10.7 | [only-c-functions-take-dots/](only-c-functions-take-dots/src/main.kav) | Only a C function ends its parameters in `...`; a Kavach function takes a list. | compile error |
| 10.7 | [loaded-library-calls-need-unsafe/](loaded-library-calls-need-unsafe/src/main.kav) | A library loaded while running is opened and called inside `unsafe`. | compile error |
| 10.7 | [a-loaded-librarys-functions-keep-their-c-names/](a-loaded-librarys-functions-keep-their-c-names/src/main.kav) | A function of `extern c library` keeps its C name, which need not be snake_case. | output |
| 10.7 | [loaded-library-callbacks-are-named-functions/](loaded-library-callbacks-are-named-functions/src/main.kav) | A callback given to a function of a library loaded while running is the name of a Kavach function that can't fail. | compile error |
| 10.7 | [c-records-hold-c-types/](c-records-hold-c-types/src/main.kav) | A `Ptr` going to C points to a number, a `Bool`, a `Ptr`, or a record of only those (and of records and C unions of them). | compile error |
| 10.7 | [c-callbacks-are-named-functions/](c-callbacks-are-named-functions/src/main.kav) | A C callback is the name of a Kavach function that can't fail; a lambda or closure is a compile error. | compile error |
| 10.7 | [c-callbacks-give-back-plain-values/](c-callbacks-give-back-plain-values/src/main.kav) | A callback takes C's types, records by value too, but gives back only a number, a boolean, a `Ptr` or nothing. | compile error |
| 10.7 | [c-functions-keep-their-c-names/](c-functions-keep-their-c-names/src/main.kav) | A C function or variable is declared by its C name, even one that isn't snake_case. | runs |
| 10.7 | [c-strings-go-as-utf16-only-to-uint16-pointers/](c-strings-go-as-utf16-only-to-uint16-pointers/src/main.kav) | A `String` goes to a C function's `Ptr<UInt16>` parameter as UTF-16 text; a `Ptr` to another type takes no `String`. | compile error |
| 10.7 | [c-pointer-calls-need-unsafe/](c-pointer-calls-need-unsafe/src/main.kav) | A C function is called through its address only inside `unsafe`. | compile error |
| 10.7 | [c-function-pointers-take-c-types/](c-function-pointers-take-c-types/src/main.kav) | A `Ptr` to a function type is a C function's address, so its parameters and result are C's types. | compile error |
| 10.7 | [c-variables-are-pointers/](c-variables-are-pointers/src/main.kav) | A C variable's name is its address, so `const name` in `extern c` has a `Ptr` type. | compile error |
| 10.7 | [c-variables-are-not-called/](c-variables-are-not-called/src/main.kav) | A C variable is not a function: calling it is a compile error. | compile error |
| 10.7 | [c-variables-need-unsafe/](c-variables-need-unsafe/src/main.kav) | A C variable's address is used only inside `unsafe`. | compile error |
| 10.7 | [c-functions-give-back-state-as-optional/](c-functions-give-back-state-as-optional/src/main.kav) | A C function gives back a `Shared` only as `Shared<T>?`, `none` for a null pointer. | compile error |
| 10.7 | [c-union-fields-are-read-inside-unsafe/](c-union-fields-are-read-inside-unsafe/src/main.kav) | Reading a C union's field reads its bytes as that field's type, so it is done only inside `unsafe`. | compile error |
| 10.7 | [c-unions-are-made-from-one-field/](c-unions-are-made-from-one-field/src/main.kav) | A C union is made from exactly one of its fields, named. | compile error |
| 10.7 | [c-unions-are-not-changed-in-place/](c-unions-are-not-changed-in-place/src/main.kav) | A C union isn't copied `with` a new field or changed in place. | compile error |
| 10.15 | [tagged-literals-make-their-type.kav](tagged-literals-make-their-type.kav) | `literal sql: Query check f` declares a tag; `sql"…"` is a `Query` holding its raw text; `` sql`…` `` over lines holds its lines. | runs |
| 10.15 | [triple-quoted-tagged-literals-are-not-kavach.kav](triple-quoted-tagged-literals-are-not-kavach.kav) | `sql"""…"""` is a compile error that says to write `` sql`…` ``. | compile error |
| 10.15 | [a-tagged-template-over-lines.kav](a-tagged-template-over-lines.kav) | A tagged template over lines loses its common indentation, and its checker and value get the text with the placeholders in. | runs |
| 10.15 | [tagged-literals-are-checked-when-compiled.kav](tagged-literals-are-checked-when-compiled.kav) | The compiler runs a tag's checker on each literal, and each problem is a compile error at its place. | compile error |
| 10.15 | [tagged-literal-problems-show-on-their-line.kav](tagged-literal-problems-show-on-their-line.kav) | A problem in a tagged template over lines is shown on its own line, with the placeholders in. | warning |
| 10.15 | [a-tag-checker-uses-nothing.kav](a-tag-checker-uses-nothing.kav) | A tag's checker takes the text, gives `[LiteralProblem]`, and has no `!` and no `uses`. | compile error |
| 10.15 | [tagged-template-parameters-in-order.kav](tagged-template-parameters-in-order.kav) | In a tagged template, the n-th `{…}` is written in the text by the tag's `param` function, and its value goes in `params`, in order. | runs |
| 10.15 | [tagged-template-values-become-json.kav](tagged-template-values-become-json.kav) | When the parameter type is `Json`, each value converts as an item of a `Json` list does. | runs |
| 10.15 | [a-tagged-template-value-must-convert.kav](a-tagged-template-value-must-convert.kav) | A value that doesn't convert to the tag's parameter type is a compile error. | compile error |
| 10.15 | [a-tag-without-param-refuses-braces.kav](a-tag-without-param-refuses-braces.kav) | A tag with no `param` function refuses `{…}` in its tagged template. | compile error |
| 10.15 | [tagged-templates-read-escapes.kav](tagged-templates-read-escapes.kav) | A tagged template reads escapes and spans lines as every template does. | runs |
| 10.15 | [a-tag-checker-sees-the-placeholders.kav](a-tag-checker-sees-the-placeholders.kav) | The checker reads the text with the placeholders in; a problem in one is shown at its `{…}`. | warning |
| 10.15 | [quoted-tagged-literals-stay-raw.kav](quoted-tagged-literals-stay-raw.kav) | `sql"…"` stays exactly what is written, with `params: []`, even when its tag takes parameters. | runs |
| 10.15 | [a-tag-checker-can-give-the-value.kav](a-tag-checker-can-give-the-value.kav) | A checker `fn(text: String) -> T ! [LiteralProblem]` gives the literal's value when the program is compiled; it doesn't run again when the program runs. | runs |
| 10.15 | [a-failed-value-checker-is-an-error.kav](a-failed-value-checker-is-an-error.kav) | Each problem a checker that gives the value fails with is a compile error, even one marked `warning`. | compile error |
| 10.15 | [a-tag-value-must-be-a-constant.kav](a-tag-value-must-be-a-constant.kav) | The type a checker gives must be one a constant can be made of; a map is not. | compile error |
| 10.15 | [a-tag-that-gives-its-value-takes-no-param.kav](a-tag-that-gives-its-value-takes-no-param.kav) | A tag whose checker gives the value takes no `param`. | compile error |
| 10.15 | [a-tag-checker-reads-a-schema-file/](a-tag-checker-reads-a-schema-file/src/main.kav) | A tag with `schema "path"` gives its checker that file's text too, read from the root of the literal's package when the program is compiled. | runs |
| 10.15 | [a-wrong-column-is-a-compile-error/](a-wrong-column-is-a-compile-error/src/main.kav) | A checker that reads the tag's `schema` file can refuse a column the file doesn't declare: a compile error at the literal. | compile error |
| 10.15 | [a-schema-checker-takes-two-texts.kav](a-schema-checker-takes-two-texts.kav) | The checker of a tag with `schema` takes two texts, the literal's and the file's. | compile error |
| 10.15 | [a-missing-schema-file-is-a-compile-error.kav](a-missing-schema-file-is-a-compile-error.kav) | A `schema` file that isn't in the literal's package is a compile error at the literal, naming its path. | compile error |
| 10.15 | [schema-paths-stay-inside-the-package.kav](schema-paths-stay-inside-the-package.kav) | A `schema` path may not leave the package with `..`; the error is where the tag names it. | compile error |
| 10.1, 1.13 | [pub-consts-are-read-from-other-modules/](pub-consts-are-read-from-other-modules/src/main.kav) | A `pub const` is read from other modules; one without `pub` stays in its module. | runs |
| 14.32, 10.1 | [a-modules-members-are-what-it-offers/](a-modules-members-are-what-it-offers/src/main.kav) | `m.members()` of a program's own module lists what it offers to the code that uses it: its `pub` functions, types and constants, sorted by name, not its private ones. | runs |
| 10.1 | [pub-out-is-only-for-libraries.kav](pub-out-is-only-for-libraries.kav) | `pub(out)` offers a name to other packages, so in an application it is a compile error. | compile error |
| 10.1 | [other-packages-use-only-pub-out-names/](other-packages-use-only-pub-out-names/src/main.kav) | A package may use only the `pub(out)` names of another; a plain `pub` name of another package is a compile error. | compile error |
| 10.1, 1.4 | [unused-functions-and-types-are-warned.kav](unused-functions-and-types-are-warned.kav) | A function, type or module constant nothing uses gets a warning, a `pub` one too in an application; `main` and names starting with `_` get none. | warning |
| 10.1 | [pub-read-fields-change-only-in-their-module/](pub-read-fields-change-only-in-their-module/src/main.kav) | A `pub(read)` field is read by other modules, but only the module that declares its type changes it: assigning, changing in place, passing `inout`, `with` and making the record elsewhere are compile errors. | compile error |
| 10.16 | [embed-gives-a-files-bytes/](embed-gives-a-files-bytes/src/main.kav) | `embed(path)` gives a file's contents as `Bytes`, read when the program is compiled. | runs |
| 10.16 | [embed-text-gives-a-files-text/](embed-text-gives-a-files-text/src/main.kav) | `embed_text(path)` gives a file's contents as a `String`, its line ends kept. | runs |
| 10.16 | [embed-dir-gives-each-file-by-its-path/](embed-dir-gives-each-file-by-its-path/src/main.kav) | `embed_dir(path)` gives every file in the folder and its folders, by its path inside the folder with `/`, in order. | runs |
| 10.16 | [embed-dir-skips-names-starting-with-a-dot/](embed-dir-skips-names-starting-with-a-dot/src/main.kav) | `embed_dir` skips files and folders whose name starts with `.`. | runs |
| 10.16 | [embedded-paths-start-at-the-package-root/](embedded-paths-start-at-the-package-root/src/main.kav) | An embedded file's path starts at the package's root, the folder with `kavach.toml`, from every file of the package. | runs |
| 10.16 | [embedding-needs-no-capability/](embedding-needs-no-capability/src/main.kav) | An embedded file is read when the program is compiled, so the call needs no `Fs`: a pure function may use it. | runs |
| 10.16 | [embed-text-needs-utf-8/](embed-text-needs-utf-8/src/main.kav) | `embed_text` needs the file to be UTF-8; a file that isn't is a compile error naming it. | compile error |
| 10.16 | [a-missing-embedded-file-is-a-compile-error.kav](a-missing-embedded-file-is-a-compile-error.kav) | A file `embed` can't find is a compile error that names its path. | compile error |
| 10.16 | [embedded-paths-stay-inside-the-package.kav](embedded-paths-stay-inside-the-package.kav) | An embedded file's path may not leave the package with `..`. | compile error |
| 10.16 | [embedded-paths-are-not-absolute.kav](embedded-paths-are-not-absolute.kav) | An embedded file's path is written from the package's root, never as an absolute path. | compile error |
| 10.16 | [embedded-paths-are-written-as-text.kav](embedded-paths-are-written-as-text.kav) | An embedded file's path must be written as text, so it is known when the program is compiled. | compile error |
| 10.17 | [app-settings-are-kavach-toml-keys/](app-settings-are-kavach-toml-keys/src/main.kav) | `[package] description` and the app settings of `[build]` (`display_name`, `company`, `copyright`, `categories`, `identifier`) are keys of `kavach.toml`. | runs |
