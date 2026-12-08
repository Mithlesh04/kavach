# 0156. App bundles and version information: `kavach build --bundle`

- **Status:** Accepted (chosen while a maintainer was away, 2026-12-01; for review)
- **Date:** 2026-12-01
- **Changes:** spec [10.17](../spec/10-modules-and-packages/17-shipping-an-app.md), 10.4, 10.5 and 10.11; `compiler/backend/cranelift` (`app_info.rs`, `bundle.rs`, `resources.rs`), `compiler/driver`, the command-line tool
- **Note (2026-12-09):** built further under the same choice: `[build] url_schemes` and `file_types` written into the bundles, a `MimeType=` line and a shared MIME file on Linux, `CFBundleURLTypes` and `CFBundleDocumentTypes` on macOS, nothing on Windows until an installer (spec 10.17 "Links and files the app opens").

## Context

The UI framework asked how an app made with Kavach is shipped (to-do step 7, item 2, ask 15). Files inside the executable (`embed`, 10.16) and a Windows icon and manifest ([decision 0120](0120-windows-icon-and-manifest.md)) were done. Two things were left:

- Windows shows a program's version, product name, company, description and copyright in Explorer, and names it in Task Manager by its description. These live in a version resource (`VERSIONINFO`), which a Kavach program lacked.
- Linux finds a desktop program through a `.desktop` file, and macOS shows an app as an `.app` folder with an `Info.plist`. `kavach build` wrote neither.

A maintainer was away and asked for the choices to be made and recorded for review.

## Decision

1. **Version information on Windows, always.** Every executable `kavach build` writes on Windows has a version resource, written by Kavach's own code into the resource file the icon and manifest use. No Windows SDK and no new dependency. A program with no `kavach.toml` gets one too, with its file's name, so Task Manager names it well.
2. **New settings:** `[package] description`, and under `[build]`: `display_name` (default: the package's `name`), `company`, `copyright`, `categories` (Linux menu categories) and `identifier` (the macOS bundle identifier, default `local.<name>`). `display_name` is separate from `name` because `name` is `kebab-case` and people want to see `Notes`, not `notes`.
3. **A flag, `kavach build --bundle`, not a setting.** Whether a build is shipped is a choice made per build, as `--compress` is: a developer builds the plain executable while working, and the bundle to ship. The settings describe the app; the flag says what to write.
4. **A bundle is for the system it is built on.** The program inside is an executable for one system, and `kavach build` makes executables only for the system it runs on. So `--bundle` takes no system name, and a macOS bundle is built on macOS. On Windows the executable already holds its icon and version, so `--bundle` writes only the executable.
5. **Where it goes:** one folder, as for `--lib`: the current folder for one file, `.kavach/bundle/` for a project, or the folder `-o` names. A Linux bundle is three files side by side (`notes`, `notes.desktop`, `notes.png`); a macOS one is `Notes.app` in that folder.
6. **Linux:** `Exec` and `Icon` name the program and the icon without a folder, as installed programs and icons are found by name. The spec says where to copy each file. `Terminal` follows `[build] console`.
7. **macOS:** the icon is an `.icns` file that holds the PNG as it is, under the type for its size. So the icon must be square with a side of 16, 32, 64, 128 or 256 pixels. This is checked only when a macOS bundle is built, so a Windows or Linux app may keep an icon of another size.
8. **Checked everywhere:** `display_name`, `categories`, `identifier` and the version's numbers (at most 65535 each, as Windows keeps them) are checked by every `kavach build`, on every system, so a project that builds on one system builds on the others.
9. **The default identifier `local.<name>`:** no one owns the domain `local`, so the default can't clash with a real company's identifier.

## Consequences

- An app built with Kavach shows its name, version and company in Explorer, and can be put in a Linux menu or the macOS Applications folder, with nothing else installed.
- The bundle code is plain file writing (`compiler/link/src/bundle.rs`), so unit tests check the Linux and macOS files on any system. The macOS bundle has not been opened on a Mac yet, and the Linux one not on a Linux desktop.
- Not done: signing (macOS and Windows), notarizing, an icon with several sizes, AppImage, Flatpak and `.deb` packages, and a Windows installer. Each waits for a need, and is listed in chapter 10's open questions.

## Alternatives considered

- **`[build] bundle = true`:** every build of the project would write a bundle, even while working on it. Rejected: the choice belongs to the build.
- **`--bundle=macos` from any system:** only files, so it could be written anywhere. Rejected: the program inside would be the wrong system's, and an app that can't start is worse than an error.
- **Resizing the icon for macOS:** needs a PNG decoder and encoder, a new dependency. Rejected for now; a fixed set of sizes is enough.
- **A Linux folder laid out like `/usr` (`bin/`, `share/applications/`, `share/icons/hicolor/<size>/apps/`):** copied in one step, but the hicolor theme finds only its listed sizes, so an icon of another size would not show. Rejected for the three files side by side.
- **An identifier such as `dev.kavach.<name>` by default:** looks like Kavach's own domain, which the app is not. Rejected.
