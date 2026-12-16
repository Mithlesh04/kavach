# 10.4 kavach.toml

`kavach.toml` is written in [TOML 1.0](https://toml.io/en/v1.0.0), all of it: dotted keys (`package.name = "my-app"`), inline tables, and numbers such as `0x1F4` and `1_000` too.

```toml
[package]
name = "my-app"
version = "0.1.0"
edition = "2026"
description = "A short line on what it does"   # 10.17
unsafe = false            # must be true to use `unsafe` blocks (chapter 6)

[dependencies]
geometry = { path = "../geometry" }
stripe = { git = "https://github.com/example/stripe-kavach", tag = "v1.2.0" }
```

Other sections are described where they are used: where a project's files are (`[layout]`) in 10.3, default capabilities (`[capabilities]`) in 8.1, AI models (`[ai]`) and agents' folder (`[agents]`) in chapter 8, release builds (`[build.release]`) in chapter 7, how an executable is built and shipped as an app (`[build]`) in 10.5 and 10.17, a package's C files (`[c]`) in 10.7, tests (`[test]`) in chapter 11, and limits, workspaces and architecture (`[limits]`, `[workspace]`, `[architecture]`) in chapter 12. Every key, with its values and default, is listed in 10.11.
