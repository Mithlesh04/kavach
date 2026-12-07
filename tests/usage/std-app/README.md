# std-app

Usage tests for `std.app` ([spec 14.30](../../../docs/spec/14-standard-library/30-app.md)): a program's own folders and the system's dialogs. Dialogs run only against the fake window; a folder is made only in a throwaway Linux container.

| Item | Covers | Cases |
|---|---|---|
| [data-dir](data-dir/README.md) | `app.data_dir` | 2 |
| [open-file](open-file/README.md) | `app.open_file`, `Filter` | 1 |
