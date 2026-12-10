# std-fs

Usage cases for `std.fs`, files and folders ([spec 14.3](../../../docs/spec/14-standard-library/03-fs.md)), with the narrower `Fs` capabilities of [8.1](../../../docs/spec/08-capabilities-and-agents/01-capabilities.md#narrower-file-access). Format: [format.md](../format.md).

Every case that touches files says `Needs: files` and works only inside a folder it makes itself, `usage-fs-<item>-<case>`, relative to the folder it runs in: it makes the folder first and removes it with `fs.remove_all` last. Cases print only what the spec fixes: never an absolute path, a time, or a size the case didn't write. Unix permissions and owners differ on Windows, so those cases say `Only:`. Cases the conformance tests already have are linked from each item's README, not written again.

| Item | Folder | Cases | Missing |
|---|---|---|---|
| `std.fs.read_text` | [read-text/](read-text/README.md) | 15 (13 positive, 2 negative) | - |
| `std.fs.write_text` | [write-text/](write-text/README.md) | 15 (12 positive, 2 negative, 1 failure) | - |
| `std.fs.append_text` | [append-text/](append-text/README.md) | 11 (9 positive, 1 negative, 1 failure) | - |
| `std.fs.read_bytes` | [read-bytes/](read-bytes/README.md) | 12 (11 positive, 1 negative) | - |
| `std.fs.map` | [map/](map/README.md) | 10 (9 positive, 1 negative) | - |
| `std.fs.open` | [open/](open/README.md) | 11 (10 positive, 1 negative) | - |
| `std.fs.write_bytes` | [write-bytes/](write-bytes/README.md) | 13 (11 positive, 2 negative) | - |
| `std.fs.write_durable` | [write-durable/](write-durable/README.md) | 10 (9 positive, 1 negative) | - |
| `std.fs.lines` | [lines/](lines/README.md) | 9 (6 positive, 2 negative, 1 failure) | - |
| `std.fs.chunks` | [chunks/](chunks/README.md) | 14 (13 positive, 1 negative) | edges: a size of 0 or below (needs-spec) |
| `std.fs.exists` | [exists/](exists/README.md) | 15 (14 positive, 1 negative) | - |
| `std.fs.list` | [list/](list/README.md) | 13 (12 positive, 1 negative) | - |
| `std.fs.remove` | [remove/](remove/README.md) | 11 (9 positive, 1 negative, 1 failure) | - |
| `std.fs.create_dir` | [create-dir/](create-dir/README.md) | 12 (10 positive, 1 negative, 1 failure) | edges: a folder already there, a file in the way (needs-spec) |
| `std.fs.info` | [info/](info/README.md) | 13 (12 positive, 1 negative) | - |
| `std.fs.set_read_only` | [set-read-only/](set-read-only/README.md) | 10 (8 positive, 2 negative) | - |
| `std.fs.set_permissions` | [set-permissions/](set-permissions/README.md) | 13 (10 positive, 1 negative, 2 failure) | - |
| `std.fs.set_owner` | [set-owner/](set-owner/README.md) | 7 (3 positive, 1 negative, 3 failure) | inputs: ids written out need an administrator |
| `std.fs.rename` | [rename/](rename/README.md) | 10 (9 positive, 1 negative) | - |
| `std.fs.copy` | [copy/](copy/README.md) | 11 (10 positive, 1 negative) | fails: copying a folder (needs-spec) |
| `std.fs.copy_all` | [copy-all/](copy-all/README.md) | 8 (7 positive, 1 negative) | - |
| `std.fs.remove_all` | [remove-all/](remove-all/README.md) | 11 (9 positive, 1 negative, 1 failure) | fails: a missing path (needs-spec) |
| `std.fs.symlink` | [symlink/](symlink/README.md) | 7 (6 positive, 1 negative) | edges: a link to nothing, a link where one is (needs-spec) |
| `std.fs.create_writer` | [create-writer/](create-writer/README.md) | 10 (9 positive, 1 negative) | - |
| `std.fs.watch` | [watch/](watch/README.md) | 10 (9 positive, 1 negative) | - |
| `std.fs.FileWriter.write` | [file-writer-write/](file-writer-write/README.md) | 19 (17 positive, 1 negative, 1 failure) | - |
| `std.fs.FileWriter.finish` | [file-writer-finish/](file-writer-finish/README.md) | 16 (15 positive, 1 negative) | fails: only when the system can't write |
| `std.fs.FileReader.read_at` | [file-reader-read-at/](file-reader-read-at/README.md) | 22 (21 positive, 1 negative) | fails: only when the system can't read |
| `std.fs.Watcher.poll` | [watcher-poll/](watcher-poll/README.md) | 9 (8 positive, 1 negative) | changes that arrive while it runs: timing depends on the system |
| `std.fs.Watcher.close` | [watcher-close/](watcher-close/README.md) | 8 (6 positive, 1 negative, 1 warning) | - |
| `stages`, every item | [stages-wrong-half.cases.toml](stages-wrong-half.cases.toml) | 25 (25 negative) | - |
| `stages`, 16 items | [stages-outside-folder.cases.toml](stages-outside-folder.cases.toml) | 16 (16 failure) | - |
| `stages`, 18 items | [stages-fake-disk.cases.toml](stages-fake-disk.cases.toml) | 18 (18 positive) | `set_owner` failing on the fake disk |
| `forms`, 24 items | [forms-named-arguments.cases.toml](forms-named-arguments.cases.toml) | 24 (24 positive) | - |
| `places`, 24 items | [places-in-a-helper.cases.toml](places-in-a-helper.cases.toml) | 24 (24 positive) | - |
| `mix`, 24 items | [mix-in-a-for-loop.cases.toml](mix-in-a-for-loop.cases.toml) | 24 (24 positive) | - |
| `mix`, 16 items | [mix-catch-each-error.cases.toml](mix-catch-each-error.cases.toml) | 19 (19 positive) | - |
| `mix`, 23 items | [mix-in-a-spawned-task.cases.toml](mix-in-a-spawned-task.cases.toml) | 23 (23 positive) | - |
| `mix`, 12 items | [mix-in-a-test-block.cases.toml](mix-in-a-test-block.cases.toml) | 13 (13 positive) | - |
| `mix`, 7 items | [mix-results-in-a-record.cases.toml](mix-results-in-a-record.cases.toml) | 7 (7 positive) | - |

The `stages` tables cover one item per row: what `kavach check` refuses (`Fs.read` and `Fs.write` are checked while compiling), what fails only when the program runs (a folder is checked then, even for a path written out), what a test given `with Fs = fake` does on a disk in memory, and what that disk keeps of read-only, permission bits and links ([stages-fake-disk-keeps-details.cases.toml](stages-fake-disk-keeps-details.cases.toml)).

The `forms`, `places` and `mix` tables cover every item but `symlink`, which works only on Linux and macOS in a case and has its own files. Each row's folder is made from its item's name.
