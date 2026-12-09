# compiler/link (`kavach-link`)

Making the files a build gives: an object file linked with the run-time library into an executable or a shared library ([decision 0016](../../docs/decisions/0016-native-runtime-and-executables.md), [decision 0026](../../docs/decisions/0026-a-library-for-other-languages.md)), with an app's resources, and an app bundle. Both backends link through it, so neither depends on the other ([decision 0164](../../docs/decisions/0164-split-kir-and-linking.md)).

Linking uses MSVC `link.exe` on Windows and `cc` on Linux and macOS. The run-time library is found while the compiler runs (`KAVACH_RUNTIME_LIB`, or next to the `kavach` executable), so this crate depends on no other Kavach crate.

| File | Job |
|---|---|
| `src/lib.rs` | The crate: its modules and what it exports |
| `src/link.rs` | Finding the run-time library and the system linker; linking an executable or a shared library; the temporary folder of a build |
| `src/hardening.rs` | The exploit mitigations every program and library is linked with, no setting (spec 10.17, decision 0194): ASLR, DEP and, on Linux, full RELRO |
| `src/symbols.rs` | The symbol file beside every program and library (spec 10.5, decision 0213): `/DEBUG` and a PDB on Windows, the debug information moved to `<program>.debug` by `objcopy` on Linux |
| `src/c_files.rs` | A package's C files (spec 10.7, decision 0182): the system's C compiler found (MSVC `cl.exe`; else `CC`, `cc`, `clang`, `zig cc`), and each file compiled into `.kavach/tmp/c/`, kept for later builds under a hash of what makes it; for `kavach run --native`, the objects linked into a shared library kept there too |
| `src/resources.rs` | A Windows executable's resources, written as a `.res` file with no SDK: a manifest, and the icon `[build] icon` names (spec 10.5, decision 0120) |
| `src/app_info.rs` | An app's settings from `kavach.toml` (spec 10.17): its name, version and icon, and the version information Windows shows |
| `src/bundle.rs` | An app as each desktop system takes it (spec 10.17, decision 0156): `kavach build --bundle`'s folder; tests in `src/bundle_tests.rs` |
| `src/opens.rs` | The links and files an app opens (spec 10.17): `[build] url_schemes` and `file_types` checked, and written as a `.desktop` file's `MimeType`, a shared MIME info file and `Info.plist` keys |
