# 10.13 Environment variables and .env files

`env(name)` reads an environment variable. It needs `Env` (8.1) and fails when the variable is not set. Its value is a **secret** (8.7): it can't be printed, logged or put in a prompt, since keys and passwords usually come this way. A value that isn't secret, such as a port, is revealed with `reveal(…)`, which is visible in review.

```kavach
fn main() ! Error uses Env, Console {
    const key = try env("STRIPE_KEY")          // a secret String
    print(key)                                 // compile error: a secret
    const port = try Int(reveal(try env("PORT")))  // allowed
    print(`listening on {port}`)
}
```

A **`.env` file** gives a program variables without setting them in the shell. It is never committed: `kavach new` puts it in `.gitignore`.

```
# .env
STRIPE_KEY=sk_test_123
PORT=8080
GREETING="Hello, world"
```

- **Lines** are `NAME=value`, and `export NAME=value` is accepted too. A name is letters, digits and `_`, not starting with a digit. `#` starts a comment line, and blank lines are skipped. A value in double quotes may hold `\n`, `\"` and `\\`; a value in single quotes is taken as written. Nothing is expanded: `$HOME` stays as written. Spaces around the `=` and the value are trimmed. A `#` after a value is part of it, not a comment: `PORT=8080 # web` gives `"8080 # web"`. A name given twice keeps its last value. Any other line is an error that names the file and line. It is reported the first time the program reads a variable, under `kavach run` and `kavach test` as in a built program, and ends the program with exit code 2; `kavach build` copies the file as it is.

  ```
  # .env: the second line has no `=`, so the program's first `env` call ends it with exit code 2
  PORT 8080
  ```
- **The file is UTF-8 text,** with or without a byte order mark. Any other, such as the UTF-16 that `>` writes in Windows PowerShell 5, is an error that says so; it is never read as empty.
- **Which file:** `--env-file <path>`, else `[env] file` in `kavach.toml`, else `.env` beside `kavach.toml`, when there is one. A file `[env] file` or `--env-file` names that is missing is an error; a missing `.env` is not. A lone file outside a project (10.9) reads no `.env`: when the one beside it sets a variable that is not set, the error of `env` says so, and names the `--env-file` that reads it. A dependency's `.env` is never read.
- **Single variables** come from `--env NAME=value` (repeatable) and from `[env.vars]` in `kavach.toml`. They override the file.
- **Values are text,** as environment variables are on every system. In a `.env` file and in `--env`, every value is text: `PORT=8080` gives `"8080"`. In `[env.vars]`, text, a number, `true` or `false`, and a date are accepted, each given as its text (`8080` gives `"8080"`, `1.5` gives `"1.5"`, `true` gives `"true"`). A list or a table is an error: write a list as text, such as `"a,b,c"`, and split it in the program. The program converts what it reads:

  ```kavach
  const port = try Int(reveal(try env("PORT")))              // "8080" → 8080
  const debug = try Bool(reveal(env("DEBUG") catch "false"))  // "true" → true
  const hosts = reveal(try env("HOSTS")).split(",")           // "a,b,c" → ["a", "b", "c"]
  ```
- **`kavach run` and `kavach test`** read the file for the program they start; a program that never calls `env` never sees a wrong line in it.
- **A `test` block** sees none of them but `--env`, unless it says `with Env = real`. It sets its own with `with Env = fake(vars: {"PORT": "3000"})`, which win over `--env` there (11.8).
- **`kavach build`** copies the file, with `[env.vars]` and `--env` written into it, beside the executable: `.kavach/bin/.env`. The executable reads the `.env` beside it the first time it reads a variable, so a program that never calls `env` pays nothing for it; a file it can't read, or a wrong line in it, ends the program there with exit code 2. Its values are never compiled into the executable, which is shared and copied. `--no-env-file` builds without one. A `.env` there that `kavach build` didn't write is never replaced: when it is the project's own, as after `kavach build src/main.kav`, the program reads that one; otherwise the build stops and says so. The same goes for anything there it can't tell is its own: a file it can't read, a folder or a link.
- **A built program** reads the file named by the variable `KAVACH_ENV_FILE` instead, when it is set, so a container can keep the file elsewhere: `docker run -e KAVACH_ENV_FILE=/run/secrets/app.env app`. A relative path is read from the folder the program runs in, not the executable's.
- **Kavach's own variables** (`KAVACH_CORES`, `KAVACH_SERIAL`, `KAVACH_GPU` and the others of 10.11) are read from the real environment, when the program starts. Set in a `.env` file or `[env.vars]`, they are text the program may read with `env`, and change nothing; `[run]` has settings for cores and the GPU.
- **Which value wins,** strongest first: in a `test` block, the variables it sets itself (11.8); then `--env` given to `kavach run` or `kavach test`; then the real environment (the shell, `docker run -e`, a service manager); then `[env.vars]`; then the file. So the place a built program runs always has the last word.

```toml
[env]
file = ".env.local"                # instead of .env
vars = { LOG_LEVEL = "info" }      # overrides the file; not for secrets, as kavach.toml is committed
```

```
kavach run --env-file .env.test --env PORT=9000
kavach build --env LOG_LEVEL=warn
docker run -e PORT=80 my-app       # beats the copied .env
```
