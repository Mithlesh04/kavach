# 10.12 Dependencies

A project uses another Kavach package by naming it in `[dependencies]`. The package is a library (`src/lib.kav`, 10.3), found in a folder or in a git repository. There is no package registry yet: a version number such as `stripe = "1.2"` is an error that says so.

```toml
[dependencies]
geometry = { path = "../geometry" }                                   # a folder
money = { git = "https://github.com/example/money", tag = "v1.0.0" }  # a git repository
```

```kavach
use geometry                   // the package's src/lib.kav
use geometry.shapes            // its src/shapes.kav

fn main() {
    print(geometry.area(2.0, 3.5))
}
```

- **Names.** The name in `[dependencies]` is the package's module name: lowercase letters, digits and `_`. Any other name, such as `Money`, is an error that names the entry. Its `src/lib.kav` is the module `geometry`, and `src/shapes.kav` is `geometry.shapes`. Only `pub(out)` items can be used from outside the package (10.1). Inside the package's own project, its `[package] name` names its modules the same way, so `shapes.kav` reaches the root's types with `use geometry.{Shape}` whichever project is built; `lib` names no module. So in a package with a `src/lib.kav`, no module of `src/` may have the package's name, as `use geometry` would name either: a `src/geometry.kav` there is an error, as a module named like a dependency is (10.2). A program with no `src/lib.kav` may have one.
- **Inside a package,** `use shapes` names the package's own module `geometry.shapes` first, so a package's code means the same whichever project uses it.
- **Git.** `tag`, `branch` or `rev` (a commit) says which code to use; without one, the repository's default branch. An entry with two of them is an error that names the entry, as `money = { git = "…", tag = "v1.0.0", branch = "main" }`, and so is a name that isn't lowercase (`Money`). Fetched repositories are kept in `kavach_modules/<name>/` in the project's folder, one folder for each package, as npm keeps `node_modules/`. Packages of one repository at one commit share the folder of the first of them, so it is fetched once; only that commit is fetched, without the repository's history, where the server allows it. Never commit it (`kavach new` puts it in `.gitignore`): `kavach.lock` is enough to fetch it again. A path dependency is read where it is, not copied.
- **A folder of a repository.** `dir` names the folder of the repository that holds the package, when one repository holds several: `router = { git = "https://github.com/example/rath", tag = "v1.0.0", dir = "packages/router" }`. It is a path inside the repository, written with `/`: one that starts with `/` or `-`, or has a `..` part, is refused. `kavach add router --git … --dir packages/router` writes such an entry.
- **`kavach.lock`** records the exact commit of each git dependency, with a SHA-256 sum of its files (and, outside a workspace, the folder of each path one). It is written when a dependency is first fetched, and commit it: every build then uses the same code, and the network is used only when something is missing. `kavach update` fetches each git dependency again and rewrites the lock, with new sums.

  ```toml
  [[package]]
  name = "money"
  git = "https://github.com/example/money"
  commit = "445b5b6140a2ed723cb32e174c86e5295b3bd53b"
  sha256 = "3f0a…"
  ```

- **A changed copy is refused.** Every build checks each folder in `kavach_modules/` against its sum, so a file changed, added or removed there after it was fetched stops the build, with a message that names the file. Deleting the folder fetches it again at the locked commit. A copy fetched at the locked commit whose files differ from the sum is refused the same way.

  ```
  error: dependency `money` no longer matches its sum in kavach.lock: kavach_modules/money/src/lib.kav (changed). Delete kavach_modules/money to fetch it again at its locked commit (spec 10.12)
  ```

  The sum covers every file of the fetched repository except git's own `.git/` folder: it is the SHA-256 of a list with one line per file, the file's SHA-256 in hex, two spaces and its path written with `/`, sorted by path. Files are fetched as the repository holds them, with no line endings changed and links kept as plain files holding the path they point to, so a lock written on Linux matches a copy fetched on Windows (for a maintainer's review). The sum is computed with `sha2` ([decision 0195](../../decisions/0195-dependency-sums-through-sha2.md)).
- **Code from outside is handled with care.** Fetching a dependency only copies its files: none of its code runs then, as Kavach packages have no install scripts. A `git` source must be `https://`, `ssh://`, `user@host:path` or a folder; `http://`, `git://` and other transports are refused, since they are unencrypted or run commands. A URL holding a password or token is refused too, as `kavach.toml` and `kavach.lock` are committed: git finds the credentials for a private repository itself, from a credential helper or an SSH key. A fetched package can't name a folder of this computer: a `path` outside its own repository, or a folder as its `git` source. A `path` to another folder of its repository names that package as `git` and `dir` would, at the commit it was fetched at: in `packages/router`, `core = { path = "../core" }` is the repository's `packages/core`, fetched and locked as any git dependency. A name that Windows keeps for a device (`con`, `nul`, `com1`…) is refused, so every project builds on every system.

  ```toml
  money = { git = "https://github.com/example/money" }              # fetched
  money = { git = "http://github.com/example/money" }               # error: unencrypted
  money = { git = "https://me:token@github.com/example/money" }     # error: the token would be committed
  ```

- **Dependencies of dependencies** are used too, from a folder or from git, and kept in the same `kavach_modules/` and `kavach.lock`. When the project and a dependency name the same repository with another `tag`, `branch` or `rev`, the project's entry decides. When only dependencies name it and they differ, building stops and says so: name the one to use in the project's `[dependencies]`. Two different packages with one name are an error: rename one in its `[dependencies]`. A module in `src/` with a dependency's name is an error too (10.2).
- **`unsafe`.** A package that sets `unsafe = true` (6.4) is used only when the project allows it in its entry: `geometry = { path = "../geometry", unsafe = true }`. Otherwise building stops and says so. A fetched package can allow it for a dependency of its own only when its own entry allows it too, so no `unsafe` code comes in unseen.
- **Allowing `unsafe` grants every capability** (a maintainer, 2026-12-08). The package's unsafe code and its C (10.7) can do anything the program can: read files, use the network, start programs. Nothing checks them against `can`, so `can` is no limit on such a package. A package with `[c] sources` must set `unsafe = true` (10.7), so this covers it too, and a dependency of a dependency allowed `unsafe` the same way. `can` is still checked on the package's Kavach code, as for any dependency, so it keeps saying what that code uses (for a maintainer's review). `kavach add --unsafe` and `kavach audit` (10.5) say it in plain words:

  ```
  geometry: unsafe = true: may do anything, its unsafe code and C are not checked
  ```
- **Warnings** in a dependency's code are not shown: they are its authors' to fix. Errors are.
- A dependency's tests (`*.test.kav`) and `src/main.kav` are not compiled into the project that uses it, and `kavach test` runs none of its examples or generated tests: they are its own package's to run.
- **Capabilities are granted per dependency.** A dependency may use only the capabilities (8.1) its entry lists in `can`; an entry without `can` grants none, so the package must be pure (its unsafe code and C aside, above). Using one more is a compile error that names the function and the capability. `can` may grant part of a capability, as `uses` names it (8.1): with `can = ["Fs.read"]`, the package may read files but not write them. A dependency's own dependencies get at most what it was granted. A package's default capabilities (8.1) are what an interface's method may use without `uses`, in a dependency only those its entry grants: so a dependency granted `can = ["Net"]` may declare an interface without granting `Console`, and an implementation of it that prints is still the error above (a maintainer, 2026-12-06). `kavach add` lists the capabilities the package uses and writes them into `can`, so the person adding it sees them ([decision 0084](../../decisions/0084-environment-variables-and-granted-capabilities.md)).

  ```toml
  [dependencies]
  money = { git = "https://github.com/example/money", tag = "v1.0.0", can = ["Net"] }
  geometry = { path = "../geometry" }          # pure: no capabilities
  ```
