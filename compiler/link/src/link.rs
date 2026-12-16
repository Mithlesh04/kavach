// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! Linking an object file with the runtime library into an executable,
//! or a shared library (decision 0026), using the platform's linker
//! (decision 0016): MSVC `link.exe` on Windows, the C compiler driver
//! `cc` elsewhere.

use std::path::{Path, PathBuf};
use std::process::Command;

/// The file name of the runtime library that cargo builds.
const RUNTIME_LIB: &str = if cfg!(windows) {
    "kavach_runtime_native.lib"
} else {
    "libkavach_runtime_native.a"
};

/// Where the runtime library is: `KAVACH_RUNTIME_LIB`, or next to the
/// `kavach` executable.
fn runtime_lib() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("KAVACH_RUNTIME_LIB") {
        return Ok(PathBuf::from(path));
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let dir = exe.parent().ok_or("the kavach executable has no folder")?;
    // Next to the executable (an installed Kavach), or in a cargo build
    // folder's `deps/`, with a hash in the name. Several builds can leave
    // copies, so the newest one is the current build.
    let (stem, ext) = RUNTIME_LIB.split_once('.').unwrap_or((RUNTIME_LIB, ""));
    let in_deps = std::fs::read_dir(dir.join("deps"))
        .into_iter()
        .flatten()
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            let name = p
                .file_name()
                .map_or(String::new(), |n| n.to_string_lossy().to_string());
            name.starts_with(&format!("{stem}-")) && name.ends_with(&format!(".{ext}"))
        });
    // An installed Kavach keeps it in `lib/` beside `bin/` (decision
    // 0080): `<root>/bin/kavach` with `<root>/lib/<RUNTIME_LIB>`.
    let in_lib = [Some(dir), dir.parent()]
        .into_iter()
        .flatten()
        .map(|root| root.join("lib").join(RUNTIME_LIB));
    let newest = std::iter::once(dir.join(RUNTIME_LIB))
        .chain(in_lib)
        .chain(in_deps)
        .filter(|p| p.is_file())
        .max_by_key(|p| p.metadata().and_then(|m| m.modified()).ok());
    if let Some(path) = newest {
        return Ok(path);
    }
    Err(format!(
        "can't find the runtime library `{RUNTIME_LIB}` next to `{}`; build it with `cargo build -p kavach-runtime-features` or set KAVACH_RUNTIME_LIB",
        exe.display()
    ))
}

/// Where `build_folder` puts its folders, once `set_build_root` named it.
static BUILD_ROOT: std::sync::Mutex<Option<PathBuf>> = std::sync::Mutex::new(None);

/// Puts this process's build folders in `dir`: a project's
/// `.kavach/tmp/` (spec 10.3). Without it, they go in the system's
/// temporary folder.
pub fn set_build_root(dir: &Path) {
    if let Ok(mut root) = BUILD_ROOT.lock() {
        *root = Some(dir.to_path_buf());
    }
}

/// The temporary folder a build of this process works in,
/// `<root>/<prefix>-<pid>`, `<root>` being `set_build_root`'s folder or
/// the system's temporary folder. A build stopped half way (Ctrl+C)
/// leaves its folder behind, so the folders with this prefix older than
/// a day go first: their builds ended long ago.
pub fn build_folder(prefix: &str) -> PathBuf {
    let root = build_root();
    remove_old(&root, prefix, std::time::Duration::from_secs(86_400));
    root.join(format!("{prefix}-{}", std::process::id()))
}

/// `set_build_root`'s folder, or the system's temporary folder.
pub(crate) fn build_root() -> PathBuf {
    let root = BUILD_ROOT.lock().ok().and_then(|r| r.clone());
    root.unwrap_or_else(std::env::temp_dir)
}

/// The C libraries to link by name: not `"c"` and `"m"`, which are always
/// there, nor a package's own C files (`c_files.rs`), which are objects.
fn by_name(libs: &[String]) -> Vec<&String> {
    let bundled = crate::c_files::bundled_libraries();
    (libs.iter())
        .filter(|l| *l != "c" && *l != "m" && !bundled.contains(l))
        .collect()
}

/// Removes the folders `<prefix>-<pid>` in `dir` older than `age`.
fn remove_old(dir: &Path, prefix: &str, age: std::time::Duration) {
    for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let ours = name
            .strip_prefix(prefix)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|pid| !pid.is_empty() && pid.bytes().all(|b| b.is_ascii_digit()));
        let elapsed = entry
            .metadata()
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok());
        if ours && elapsed.is_some_and(|e| e >= age) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// What `kavach.toml` asks of an executable (spec 10.5, 10.17): the
/// app's settings, or none for a program built only to be run (tests),
/// which is a console program with no icon or version information.
#[derive(Clone, Copy, Debug, Default)]
pub struct Exe<'a> {
    pub app: Option<&'a crate::AppInfo>,
}

/// Links `objects`, the program's own first, with the runtime, the C
/// libraries `libs` and the packages' C files and libraries (spec 10.7) into the executable `out`: `"c"` and
/// `"m"` are always there; another `"z"` is `-lz`, or `z.lib` on Windows.
/// On
/// Windows it also gets its resources: a manifest, and the app's icon
/// and version information (spec 10.5, 10.17, `resources.rs`); with
/// `console` false, it is a window program, which starts with no console
/// window.
pub fn link(objects: &[&Path], out: &Path, libs: &[String], exe: Exe) -> Result<(), String> {
    let libs = by_name(libs);
    let lib = runtime_lib()?;
    let c_objects = crate::c_files::inputs()?;
    let mut cmd = linker()?;
    cmd.args(crate::hardening::PROGRAM);
    if cfg!(windows) {
        set_aside(out);
        let object = objects.first().ok_or("no object file to link")?;
        let res = object.with_extension("res");
        let file = out.file_name().map(|f| f.to_string_lossy().into_owned());
        let version = (exe.app)
            .map(|app| crate::app_info::version_resource(app, file.as_deref().unwrap_or("")));
        let icon = exe.app.and_then(|app| app.icon.as_deref());
        std::fs::write(
            &res,
            crate::resources::resource_file(icon, version.as_deref()),
        )
        .map_err(|e| e.to_string())?;
        cmd.arg("/NOLOGO");
        // A window program still starts at the C runtime's `main`.
        match exe.app.is_none_or(|app| app.console) {
            true => cmd.arg("/SUBSYSTEM:CONSOLE"),
            false => cmd.args(["/SUBSYSTEM:WINDOWS", "/ENTRY:mainCRTStartup"]),
        };
        cmd
            // The manifest is the one in `res`, not one of the linker's.
            .arg("/MANIFEST:NO")
            .arg(format!("/OUT:{}", out.display()))
            .args(objects)
            .args(&c_objects)
            .arg(&res)
            .arg(&lib)
            .args(WINDOWS_LIBS)
            .args(crate::symbols::windows_options(out));
        cmd.args(libs.iter().map(|l| format!("{l}.lib")));
        cmd.args(crate::c_files::cpp_runtime());
    } else {
        cmd.args(objects)
            .args(&c_objects)
            .arg(&lib)
            .arg("-o")
            .arg(out);
        cmd.args(libs.iter().map(|l| format!("-l{l}")));
        cmd.args(crate::c_files::cpp_runtime());
        if cfg!(target_os = "linux") {
            // Drops the runtime code the program never calls, as the
            // Windows linker does (decision 0024). The debug information
            // goes to the symbol file after (`symbols.rs`).
            cmd.args(["-Wl,--gc-sections", "-lpthread", "-ldl", "-lm"]);
        }
    }
    run(cmd).and_then(|()| made(out))?;
    crate::symbols::split(out)
}

/// Moves an old program at `out` out of the linker's way on Windows. A
/// program that is running, or that ended a moment ago and whose file the
/// system or a virus scanner still holds, can't be overwritten (LNK1104),
/// but it can be renamed: so it is removed, or else renamed beside itself
/// and removed by a later build. Rebuilding a program while it runs then
/// works, as with Cargo.
fn set_aside(out: &Path) {
    let Some(dir) = out.parent() else { return };
    let name = out
        .file_name()
        .map(|f| f.to_string_lossy().into_owned())
        .unwrap_or_default();
    // Old copies set aside by earlier builds, now free to remove.
    if let Ok(entries) = std::fs::read_dir(dir) {
        for e in entries.flatten() {
            let file = e.file_name().to_string_lossy().into_owned();
            if file.starts_with(&format!("{name}.old-")) {
                let _ = std::fs::remove_file(e.path());
            }
        }
    }
    if out.exists() && std::fs::remove_file(out).is_err() {
        let aside = dir.join(format!("{name}.old-{}", std::process::id()));
        let _ = std::fs::rename(out, aside);
    }
}

/// What the Rust standard library inside the runtime needs on Windows,
/// the system's random numbers for TLS (`bcrypt`, `advapi32`), and the
/// windows of `std.window` (`user32` to `dwmapi`, decision 0104). A
/// library a program calls nothing from adds nothing to it.
///
/// The C runtime's start, `vcruntime` and the C++ standard library are
/// linked in (`libcmt`, `libvcruntime`, `libcpmt`), so a program needs no
/// `VCRUNTIME140.dll` or `MSVCP140.dll`, which a fresh Windows may lack;
/// the Universal CRT (`ucrt`) stays a DLL, as every Windows from 10 on
/// has it (spec 10.7). Every C and C++ object in the program links with
/// these, whether built with `/MD` (the runtime's dependencies, Tracy's
/// client among them) or `/MT` (packages' C files).
const WINDOWS_LIBS: [&str; 22] = [
    "kernel32.lib",
    "ntdll.lib",
    "userenv.lib",
    "ws2_32.lib",
    "dbghelp.lib",
    "/NODEFAULTLIB:msvcrt.lib",
    "/NODEFAULTLIB:vcruntime.lib",
    "/NODEFAULTLIB:libucrt.lib",
    "/NODEFAULTLIB:msvcprt.lib",
    "libcmt.lib",
    "libvcruntime.lib",
    "libcpmt.lib",
    "ucrt.lib",
    "bcrypt.lib",
    "advapi32.lib",
    "user32.lib",
    "imm32.lib",
    "ole32.lib",
    "oleaut32.lib",
    "uxtheme.lib",
    "gdi32.lib",
    "dwmapi.lib",
];

/// Links `object` with the runtime library into the shared library
/// `out`, exporting only `exports` (decision 0026): the runtime inside
/// stays hidden, so a program that loads the library keeps its own.
pub fn link_library(
    object: &Path,
    out: &Path,
    exports: &[&str],
    libs: &[String],
) -> Result<(), String> {
    let libs = by_name(libs);
    let lib = runtime_lib()?;
    let c_objects = crate::c_files::inputs()?;
    let mut cmd = linker()?;
    cmd.args(crate::hardening::LIBRARY);
    if cfg!(windows) {
        // A library a program loaded a moment ago is held as a program is.
        set_aside(out);
        // A DLL exports only what `/EXPORT` names; next to it, the import
        // library (`.lib`) that programs link with.
        cmd.arg("/NOLOGO")
            .arg("/DLL")
            .arg(format!("/OUT:{}", out.display()))
            .arg(object)
            .args(&c_objects)
            .arg(&lib)
            .args(WINDOWS_LIBS);
        cmd.args(crate::symbols::windows_options(out));
        cmd.args(exports.iter().map(|e| format!("/EXPORT:{e}")));
        cmd.args(libs.iter().map(|l| format!("{l}.lib")));
        cmd.args(crate::c_files::cpp_runtime());
    } else {
        let shared = if cfg!(target_os = "macos") {
            "-dynamiclib"
        } else {
            "-shared"
        };
        cmd.arg(shared).arg(object).args(&c_objects);
        cmd.arg(&lib).arg("-o").arg(out);
        cmd.args(libs.iter().map(|l| format!("-l{l}")));
        cmd.args(crate::c_files::cpp_runtime());
        if cfg!(target_os = "linux") {
            // The runtime's symbols become local to the library.
            cmd.args([
                "-Wl,--exclude-libs,ALL",
                "-Wl,--gc-sections",
                "-lpthread",
                "-ldl",
                "-lm",
            ]);
        }
    }
    run(cmd).and_then(|()| made(out))?;
    crate::symbols::split(out)
}

/// Whether the linker left `out` where it was asked to: a build never
/// says it made a file that isn't there.
fn made(out: &Path) -> Result<(), String> {
    match out.is_file() {
        true => Ok(()),
        false => Err(format!(
            "the linker ended without an error, but {} isn't there",
            out.display()
        )),
    }
}

pub(crate) fn run(mut cmd: Command) -> Result<(), String> {
    let output = cmd.output().map_err(|e| match e.kind() {
        std::io::ErrorKind::NotFound => missing_linker(&cmd),
        _ => format!("can't run the linker: {e}"),
    })?;
    if output.status.success() {
        return Ok(());
    }
    // Its exit status too: a linker stopped from outside (by another
    // program, or for want of memory) prints nothing.
    Err(format!(
        "the linker failed ({}):\n{}{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    ))
}

/// What to install when the linker `cmd` runs isn't there (decision
/// 0080: the linker is checked and named, not bundled).
fn missing_linker(cmd: &Command) -> String {
    let name = cmd.get_program().to_string_lossy();
    let install = if cfg!(windows) {
        "install the Visual Studio Build Tools with the C++ workload: https://visualstudio.microsoft.com/visual-cpp-build-tools/"
    } else if cfg!(target_os = "macos") {
        "install Xcode's command-line tools: xcode-select --install"
    } else {
        "install a C compiler: sudo apt install build-essential (Debian, Ubuntu) or sudo dnf install gcc (Fedora)"
    };
    format!("can't find the linker `{name}`, which building a program needs; {install}")
}

/// An MSVC tool, as `link.exe`, `cl.exe` or `lib.exe`, found where
/// the Visual Studio Build Tools put it, with the environment it needs.
#[cfg(windows)]
pub fn msvc_tool(name: &str) -> Option<Command> {
    cc::windows_registry::find_tool("x86_64-pc-windows-msvc", name).map(|tool| tool.to_command())
}

#[cfg(windows)]
pub(crate) fn linker() -> Result<Command, String> {
    msvc_tool("link.exe")
        .ok_or_else(|| {
            "can't find the MSVC linker `link.exe`; install the Visual Studio Build Tools with the C++ workload".to_string()
        })
}

#[cfg(not(windows))]
pub(crate) fn linker() -> Result<Command, String> {
    Ok(Command::new(
        std::env::var("CC").unwrap_or_else(|_| "cc".into()),
    ))
}

#[cfg(test)]
mod tests {
    /// A missing linker is named, with what to install (decision 0080).
    #[test]
    fn a_missing_linker_says_what_to_install() {
        let cmd = std::process::Command::new("kavach-no-such-linker");
        let message = super::run(cmd).expect_err("there is no such linker");
        assert!(message.contains("`kavach-no-such-linker`"), "{message}");
        assert!(message.contains("install"), "{message}");
    }

    /// A linker that fails printing nothing, as one stopped from outside
    /// does, still says how it ended.
    #[test]
    fn a_silent_failure_names_the_exit_status() {
        let (shell, flag) = if cfg!(windows) {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };
        let mut cmd = std::process::Command::new(shell);
        cmd.args([flag, "exit 7"]);
        let message = super::run(cmd).expect_err("it exits with 7");
        assert!(message.starts_with("the linker failed ("), "{message}");
        assert!(message.contains('7'), "{message}");
    }

    /// A link that left no file is a failed build, whatever the linker
    /// said.
    #[test]
    fn a_missing_output_is_an_error() {
        let gone = std::env::temp_dir().join(format!("kavach-no-exe-{}", std::process::id()));
        let message = super::made(&gone).expect_err("there is no such file");
        assert!(message.contains("isn't there"), "{message}");
        assert!(super::made(&std::env::current_exe().unwrap()).is_ok());
    }

    /// A build stopped half way leaves its folder; the next one removes
    /// it once it is old, and only the folders of its own kind.
    #[test]
    fn old_build_folders_are_removed() {
        let dir = std::env::temp_dir().join(format!("kavach-link-test-{}", std::process::id()));
        for name in [
            "kavach-build-123",
            "kavach-build-lib-9",
            "kavach-build-notes",
        ] {
            std::fs::create_dir_all(dir.join(name)).unwrap();
        }
        super::remove_old(&dir, "kavach-build", std::time::Duration::ZERO);
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        left.sort();
        assert_eq!(left, ["kavach-build-lib-9", "kavach-build-notes"]);
        super::remove_old(&dir, "kavach-build", std::time::Duration::from_secs(86_400));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
