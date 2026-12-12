# std-app

Usage tests for `std.app` ([spec 14.30](../../../docs/spec/14-standard-library/30-app.md)): a program's own folders, the system's dialogs, keeping the screen awake, opening links, the secret store and a tray icon. Dialogs, the tray and the screen run only against the fake window, secrets only against the fake store of `kavach test`, and links open nothing under it; a folder is made only in a throwaway Linux container.

| Item | Covers | Cases |
|---|---|---|
| [data-dir](data-dir/README.md) | `app.data_dir` | 2 |
| [open-file](open-file/README.md) | `app.open_file`, `Filter` | 1 |
| [config-dir](config-dir/README.md) | `app.config_dir` | 1 |
| [cache-dir](cache-dir/README.md) | `app.cache_dir` | 1 |
| [crash-reports](crash-reports/README.md) | `app.crash_reports` | 1 |
| [save-file](save-file/README.md) | `app.save_file` | 1 |
| [pick-folder](pick-folder/README.md) | `app.pick_folder` | 1 |
| [keep-awake](keep-awake/README.md) | `app.keep_awake` | 1 |
| [open](open/README.md) | `app.open` | 1 |
| [secret-get](secret-get/README.md) | `app.secret_get` | 1 |
| [secret-set](secret-set/README.md) | `app.secret_set` | 1 |
| [secret-remove](secret-remove/README.md) | `app.secret_remove` | 1 |
| [tray](tray/README.md) | `app.tray`, `tray.events`, `TrayEvent` | 1 |
