# Kavach for VS Code

[Kavach](https://kavachlang.com) is a programming language that is easy to write, fast to run, and safe for AI agents. This extension is for Kavach 1.0.

This extension brings Kavach to VS Code, Cursor and other VS Code-based editors. Syntax highlighting for:

- `.kav` files
- ```` ```kavach ```` code blocks inside Markdown files (the spec and docs are full of them)
- a shield icon for `.kav` files in the explorer and tabs (shown when your file icon theme has no icon of its own for Kavach, which is true for the default theme)
- comment toggling (`Ctrl+/`), bracket matching, auto-closing, auto-indent, and `///` continuing on Enter

And through the language server (`kavach lsp`, `tools/lsp`), started when a `.kav` file opens:

- errors and warnings as you type, each with its code (spec 13.6); saving a file checks the whole program again
- hover: a declaration as written, its `///` docs, its module, how many places use it and a link to it; a variable's type, where its value is freed and whether it is frozen
- go to definition (`F12`), also on a module or a folder in a `use` line; links on the paths of `embed`, `embed_text` and `embed_dir`
- find references (`Shift+F12`), "N uses" above each declaration, the call hierarchy (`Shift+Alt+H`) and rename (`F2`) in every file of the project
- "▶ Run" above `fn main` (`kavach run`), above each `example` line (`kavach test --fn`, that function's tests) and above each `test` block (`kavach test --test`), with the output in the **Kavach: Run** panel
- completion: the names in scope, and after a `.` the fields and methods of the value or a module's `pub` names; modules on a `use` line; letters in order (`tot` finds `order_total`), locals first; another module's `pub` name adds its `use` line
- quick fixes (`Ctrl+.`), the same ones `kavach fix` applies
- colors for names the compiler knows: imported names and standard library methods
- colors inside a tagged literal by the `language` its tag declares (`sql`, `json`, `css`), whatever the tag is called: `script"select 1"` is colored as SQL when `script` is declared with `language "sql"` (spec 10.15)
- debugging (`F5`): breakpoints on Kavach lines, stepping, the call stack and the values of variables, through a native debugger ([Debug](#debug) below)
- the server's own messages in the **Kavach** output channel, and **Kavach: Restart language server** in the command palette; a server that stops starts again once by itself

## Requirements

Highlighting works on its own. Errors, hover, go to definition, completion and the rest need the `kavach` program, which runs the language server:

1. Install Kavach: ready-built releases for Windows and Linux are on the [releases page](https://github.com/Mithlesh04/kavach/releases), and the [install steps](https://github.com/Mithlesh04/kavach#install) cover macOS too.
2. Check that typing `kavach` in a terminal runs it. If it isn't on your `PATH`, set **Kavach: Path** (below) to its full path.
3. Open a `.kav` file. If VS Code says it can't start `kavach lsp`, the path is wrong.

## Settings

| Setting | Default | What it does |
|---|---|---|
| `kavach.path` | `kavach` | The `kavach` program that runs the language server: a full path, or a name found on `PATH` |

To build the extension from this repository instead, follow the steps in [Install](#install) below.

## Files

| File | Job |
|---|---|
| `package.json` | Extension manifest: registers the `kavach` language, the grammars, the restart command and the `kavach.path` setting |
| `debug.js` | The `kavach` debug type: builds the program with `kavach build --debug`, then starts the C/C++ extension's or CodeLLDB's debugger on it |
| `extension.js` | Starts `kavach lsp` and connects it to VS Code: open and saved files, errors, hover, go to definition, references, uses, links, call hierarchy, rename, completion, quick fixes, colors, restarts |
| [`client/`](client/README.md) | The messages to and from the server (JSON-RPC as LSP frames it), in plain Node: no npm packages |
| `syntaxes/kavach.tmLanguage.json` | The grammar: which text is a keyword, string, type, comment… |
| `syntaxes/kavach-contextual.tmLanguage.json` | Words that are keywords only in one place, as `inout` before a parameter or `thread` after `spawn`; the grammar includes it among its keywords |
| `syntaxes/kavach-embedded.tmLanguage.json` | Colors the text of `sql"…"` and `` sql`…` `` as SQL, injected into Kavach code, so it works with no language server too |
| `syntaxes/kavach-markdown.tmLanguage.json` | Highlights ```` ```kavach ```` blocks in Markdown |
| `language-configuration.json` | Comments, brackets, auto-closing, indentation |
| `icons/kavach.svg` | File icon for `.kav` files: a shield (*kavach* means armor) with a K |
| `icons/kavach.png` | The extension's icon on the Marketplace, 128×128, made from the site's icon (`website/app/apple-icon.png`) |
| `tests/` | Grammar tests (each `^` marks a token and the scope it must get), `client.test.js`, which drives the real server through `client/`, and `debug.test.js`, which checks `debug.js` with stand-ins for VS Code |
| `CHANGELOG.md` | What changed in each published version, shown on the Marketplace |
| `LICENSE` | The licenses, shipped inside the package |
| `.vscodeignore` | Files left out of the package: the tests and notes for developers |

## Debug

Press `F5` in a `.kav` file. The extension builds the program with `kavach build --debug` into `.kavach/debug/` and starts a debugger on it. Set a breakpoint by clicking left of a line number; when the program stops there, step with `F10` (over) and `F11` (into), see the call stack by Kavach's functions and lines, and the values of the variables and parameters: numbers as they are, and text, lists, maps, records, unions and optionals as one line of text, as `print` writes them.

Kavach brings no debugger of its own. It uses one of these extensions, so install one:

| System | Extension | Debugger it starts |
|---|---|---|
| Windows | C/C++ (`ms-vscode.cpptools`) | Visual Studio's (`cppvsdbg`), which reads the program's `.pdb` |
| Linux | C/C++ (`ms-vscode.cpptools`), with `gdb` installed | gdb (`cppdbg`), which reads the program's `.debug` file |
| Windows or Linux, without C/C++ | CodeLLDB (`vadimcn.vscode-lldb`) | LLDB |

To give the program arguments or another folder to run in, add a `launch.json` (**Run → Add Configuration… → Kavach**):

```json
{
  "type": "kavach",
  "request": "launch",
  "name": "Debug Kavach program",
  "program": "${workspaceFolder}/src/main.kav",
  "args": ["--fast"],
  "cwd": "${workspaceFolder}"
}
```

What to expect ([spec 10.5](../../docs/spec/10-modules-and-packages/05-command-line.md)):

- `--debug` builds the program without optimizing it, so every line and every value is there; it runs slower than `kavach build` makes it.
- Every variable shows on one line, in full. A list or a record doesn't open as a tree. A `secret` shows as `<secret>`.
- It needs Kavach 1.1 or later. With an older `kavach`, the extension says so.
- macOS: not yet, as `kavach build` writes no symbol file there yet.

## Install

The extension isn't on the Marketplace yet. Each Kavach release has it as a file, `kavach-vscode.vsix`. Two commands download and install it.

Windows, in PowerShell:

```powershell
irm https://github.com/Mithlesh04/kavach/releases/latest/download/kavach-vscode.vsix -OutFile $env:TEMP\kavach-vscode.vsix
code --install-extension $env:TEMP\kavach-vscode.vsix
```

Linux:

```sh
curl -fsSL -o /tmp/kavach-vscode.vsix https://github.com/Mithlesh04/kavach/releases/latest/download/kavach-vscode.vsix
code --install-extension /tmp/kavach-vscode.vsix
```

Then reload VS Code: `Ctrl+Shift+P`, **Developer: Reload Window**. The extension runs the `kavach` program for errors, hover, go to definition and completion, so [install Kavach](https://github.com/Mithlesh04/kavach#install) too. It finds `kavach` on your `PATH`; if yours is elsewhere, see step 4 below. For a newer version, run the same commands again with `--force` at the end of the second.

## Build it from the repository

To try changes, build the extension yourself. Run the commands from the repository's root folder.

**1. Build Kavach.** The extension runs the `kavach` program for errors, hover, go to definition and completion. You need [Rust](https://rustup.rs):

```
cargo build --release -p kavach-cli
```

This makes `target/release/kavach.exe` on Windows, `target/release/kavach` on Linux and macOS.

**2. Package the extension.** No npm is needed:

```
powershell -File scripts/package-vscode.ps1     # Windows
sh scripts/package-vscode.sh                    # Linux, macOS, Git Bash
```

This writes `.kavach/kavach-vscode-1.0.0.vsix`.

**3. Install it in VS Code:**

```
code --install-extension .kavach/kavach-vscode-1.0.0.vsix
```

Or in VS Code: open the Extensions view (`Ctrl+Shift+X`), click `…` at its top, choose **Install from VSIX…**, and pick the file.

**4. Tell the extension where Kavach is.** Skip this if `kavach` is on your `PATH` (typing `kavach` in a terminal runs it). Otherwise open the settings (`Ctrl+,`), search for **Kavach: Path**, and enter the full path of the program from step 1, for example:

```
D:\Projects\kavach\target\release\kavach.exe
```

In `settings.json` this is `"kavach.path": "D:\\Projects\\kavach\\target\\release\\kavach.exe"`.

**5. Reload VS Code:** `Ctrl+Shift+P`, then **Developer: Reload Window**.

**6. Check that it works.** Open a `.kav` file and write a mistake, such as `const x: Int = "text"`: a red line appears under it. Hover over a name to see its type, press `F12` on a name to go to where it is declared, and type a variable's name and `.` to see its fields and methods. If VS Code says it can't start `kavach lsp`, the path in step 4 is wrong.

**After you change Kavach or the extension,** repeat steps 1 and 2, install again with `code --install-extension .kavach/kavach-vscode-1.0.0.vsix --force`, and reload (step 5).

If you have npm, `cd editors/vscode` then `npm run package` makes the same `.vsix` with Microsoft's `vsce` tool.

To work on the grammar or the extension itself, open the `editors/vscode` folder in VS Code and press `F5`: a second window opens with the extension loaded from the folder.

## Test

```
cd editors/vscode
npm test
```

Run them before committing a grammar change. The client test needs only Node and a built `kavach` (`cargo build -p kavach-cli`):

```
node tests/client.test.js ../../target/debug/kavach
```

Run it after changing `extension.js`, `client/` or the language server. After changing `debug.js`, run `node tests/debug.test.js`. When you add a keyword or syntax to the spec, add it to the grammar **and** add a test line for it in `tests/`.

## Scopes

Colors come from your theme. The grammar only names each token, using the standard TextMate scope names so every theme works:

| Kavach | Scope |
|---|---|
| `fn`, `type`, `let`, `agent`, `capability`, `test` | `storage.type` |
| `const` | `storage.type.const` and `variable.other.constant`, so themes colour it apart from `let` |
| `pub`, `secret`, `extern`, `deprecated` | `storage.modifier` |
| `if`, `match`, `for`, `return`, `try`, `catch`, `fail`, `when` | `keyword.control` |
| A loop's label: `outer` in `outer: for` and `break outer` | `entity.name.label` |
| `on cores` and `on threads` before a loop: where its rounds run | `keyword.other.place`, so they stand apart from other keywords |
| `require`, `ensure`, `invariant`, `example`, `fails`, `assert` | `keyword.control.contract` |
| `model`, `settings`, `can`, `limit`, `approve`, `by`, `per`, `on`, `uses` | `keyword.other.agent` |
| `Int`, `String`, `Decimal`, `Json`, … | `support.type.primitive` |
| A unit after a number: `5.seconds`, `250.ms`, `2.minutes`, `1.hours`, `3.days` | `keyword.other.unit` (as CSS's `px`), so it doesn't look like a field |
| `Console`, `Net`, `Ai`, … (built-in capabilities) | `support.class.capability` |
| Other `PascalCase` names | `entity.name.type` |
| `print`, `debug`, `panic`, `ask`, `reveal`, `env` | `support.function.builtin` |
| `self`, `result` | `variable.language` |
| Other names: variables and parameters, also inside `{…}` in a string | `variable.other.readwrite` |
| A field after `.` (`user.name`) | `variable.other.property` |
| `{` and `}` around code in a string (`"{a + b.c}"`) | `punctuation.definition.template-expression` (as JavaScript's `${…}`) |
| The code inside them | `meta.embedded.line`, then its own scopes, so it is coloured like code, not like the string |
| `var` (not Kavach since decision 0034) | `invalid.illegal` |
| The quotes of `"""…"""` and `sql"""…"""` (text over lines is in backticks since decision 0143) | `invalid.illegal.triple-quote` |
| `// note` and `/* note */` | `comment.line.double-slash`, `comment.block` |
| `/// doc comment` | `comment.line.documentation` |

A few colors are the extension's own, as a theme would paint these like their neighbours:

- Doc comments are teal (`#4FA8A8`, and `#1D7A7A` in light themes), next to your theme's plain comments. A `///` is more than a note: on a field of a type given to `ask`, the model reads it (spec 8.4).
- `pub(out)`, what a library offers other packages, is bold amber (`#E5A54B`, light `#A0570A`).
- `on cores` and `on threads`, which move a loop's rounds onto other cores or threads, are bold coral (`#FF8A65`, light `#C2410C`).

Change them with `editor.tokenColorCustomizations` in your settings.

## Where a name comes from

With the language server running (`kavach lsp`), two more colors show what the grammar alone can't tell:

| Name | Semantic token | Color |
|---|---|---|
| A module brought in with `use` (`math` in `math.sqrt`), what is used through it (`sqrt`), and names brought in one by one (`use std.net.{connect}`) | the name's kind, with the modifier `imported` | lavender (`#C3A6FF`, `#7A3E9D` in light themes) |
| A built-in method (`xs.push(2)`, `s.len()`) | `method` with `defaultLibrary` | gold (`#D7BA7D`, `#8A6D00`) |
| A method the program defines (`order.total()`) | `method` | your theme's method color |

So a call shows whether it is the language's or the program's. Inside a tagged literal, the server marks the text of its tag's `language` with the standard `keyword`, `string`, `number`, `comment` and `property` tokens, so your theme's colors apply. Without the server, only the text of a tag called `sql` is colored, as SQL, by the grammar. The colors are the extension's own (`editor.semanticTokenColorCustomizations`), for Kavach files only. The quick fix "Mark `helper` as a `gpu fn`" adds `gpu` to a plain `fn` that a `gpu fn` calls, when it fits the GPU's rules (spec 15.1). "Remove this arm" and "Remove this branch" take out a `match` arm that can't match and an `else if` that can't be true (spec 4.7).

## Publishing

A maintainer publishes the extension to the [VS Code Marketplace](https://marketplace.visualstudio.com/vscode) (VS Code) and [Open VSX](https://open-vsx.org) (Cursor, VSCodium and other editors). Both take the same `.vsix` file.

**Once, for the Marketplace:**

1. Sign in at the [publisher management page](https://marketplace.visualstudio.com/manage) with a Microsoft account and create a publisher whose ID is `Kavach`, the `publisher` in `package.json`. If that ID is taken, use another and change `publisher` in `package.json`.
2. In [Azure DevOps](https://dev.azure.com), open **User settings → Personal access tokens → New Token**. Set **Organization** to **All accessible organizations** and, under **Scopes**, choose **Custom defined**, then **Marketplace → Manage**. Copy the token; it is shown once.

**Once, for Open VSX:**

1. Sign in at [open-vsx.org](https://open-vsx.org) with GitHub, link an Eclipse account in your profile, and sign the Publisher Agreement there.
2. Create an access token in **Settings → Access Tokens**.
3. Create the namespace, the same name as the publisher: `npx --yes ovsx create-namespace Kavach -p <open-vsx-token>`

**Each version.** From `editors/vscode`:

1. Raise `version` in `package.json` (the first one published is 0.2.0) and add its section to `CHANGELOG.md`. Change the file name `kavach-vscode-1.0.0.vsix` in [Install](#install) to match.
2. Run the tests (see [Test](#test)), then package: `npm run package`. This writes `kavach-<version>.vsix` here (git-ignored), with the README's relative links pointing at GitHub. Check that it lists no warnings and only the files the extension needs (`npx --yes @vscode/vsce@3.2.1 ls` lists them).
3. Publish that file to both:

   ```
   npx --yes @vscode/vsce@3.2.1 publish --packagePath kavach-<version>.vsix -p <marketplace-token>
   npx --yes ovsx publish kavach-<version>.vsix -p <open-vsx-token>
   ```

4. Check both pages: the Marketplace takes a few minutes to show a new version. Then install it in VS Code from the Extensions view, open a `.kav` file, and check that errors and hover work.

Never commit a token. The `VSCE_PAT` and `OVSX_PAT` environment variables can hold them instead of `-p`.
