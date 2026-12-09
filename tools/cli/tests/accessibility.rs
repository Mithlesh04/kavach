// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A window's accessibility tree reaches UI Automation on Windows (spec
//! 14.22.8, decision 0204): PowerShell reads the window's tree through
//! `System.Windows.Automation`, as a screen reader does, finds the
//! button the program named, and invokes it; the program gets
//! `Event.AccessAction`. It opens a real window, so it runs only by hand
//! on a Windows desktop:
//! `cargo test -p kavach-cli --test accessibility -- --ignored`.
#![cfg(windows)]

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A window with one button, Save; it prints each screen-reader action
/// and ends at the first `Click`. `TITLE` is made unique for each run.
const PROGRAM: &str = "use std.window

fn main() ! WindowError uses Window, Console {
    const win = try window.open(\"TITLE\", 320, 200)
    win.set_accessibility([
        AccessNode(id: 1, role: AccessRole.Window, name: \"TITLE\", children: [4]),
        AccessNode(id: 4, role: AccessRole.Button, name: \"Save\", bounds: (x: 16.0, y: 16.0, width: 80.0, height: 32.0)),
    ])
    let done = false
    while not done {
        for e in win.events() {
            match e {
                Event.AccessAction(id, action) => {
                    print(`{id} {action}`)
                    done = action == \"Click\"
                },
                Event.Closed => {
                    done = true
                },
                _ => {}
            }
        }
    }
}
";

/// Finds the window titled `TITLE` among the desktop's, then its button
/// named Save, and invokes it; prints the button's control type.
const SCRIPT: &str = "
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]
$byName = { param($n) New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, $n) }
$win = $null
$until = (Get-Date).AddSeconds(60)
while ($win -eq $null -and (Get-Date) -lt $until) {
    $win = $A::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, (& $byName 'TITLE'))
    if ($win -eq $null) { Start-Sleep -Milliseconds 200 }
}
if ($win -eq $null) { 'no window'; exit 1 }
$button = $null
while ($button -eq $null -and (Get-Date) -lt $until) {
    $button = $win.FindFirst([System.Windows.Automation.TreeScope]::Descendants, (& $byName 'Save'))
    if ($button -eq $null) { Start-Sleep -Milliseconds 200 }
}
if ($button -eq $null) { 'no button'; exit 1 }
$button.Current.ControlType.ProgrammaticName
$button.GetCurrentPattern([System.Windows.Automation.InvokePattern]::Pattern).Invoke()
";

/// The button is found as a UIA button by its name, and invoking it
/// reaches the program as `AccessAction(id: 4, action: \"Click\")`, in
/// the interpreter and in native code. The UIA client gives the button
/// the keyboard just before it invokes it, so a `Focus` on the button,
/// which spec 14.22.8 offers on a button too, may come first; nothing
/// else may.
#[test]
#[ignore = "opens a real window and reads it through UI Automation: run by hand on a Windows desktop"]
fn a_screen_reader_finds_the_button_and_clicks_it() {
    for native in [false, true] {
        let title = format!("Kavach access {} {native}", std::process::id());
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-access-{native}-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("main.kav"), PROGRAM.replace("TITLE", &title)).unwrap();
        let mut args = vec!["run"];
        if native {
            args.push("--native");
        }
        args.push("main.kav");
        let mut program = Command::new(env!("CARGO_BIN_EXE_kavach"))
            .args(&args)
            .current_dir(&dir)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let found = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(SCRIPT.replace("TITLE", &title))
            .output()
            .unwrap();
        let found = String::from_utf8_lossy(&found.stdout).to_string();
        // The program ends after the action; it is ended if it doesn't.
        let until = Instant::now() + Duration::from_secs(30);
        while program.try_wait().unwrap().is_none() && Instant::now() < until {
            std::thread::sleep(Duration::from_millis(100));
        }
        let _ = program.kill();
        let (mut out, mut err) = (String::new(), String::new());
        let _ = program.stdout.take().unwrap().read_to_string(&mut out);
        let _ = program.stderr.take().unwrap().read_to_string(&mut err);
        let _ = program.wait();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!(found.trim(), "ControlType.Button", "native {native}: {err}");
        let (first, click) = out
            .trim_end()
            .rsplit_once('\n')
            .unwrap_or(("", out.trim_end()));
        assert_eq!(click, "4 Click", "native {native}: {out}{err}");
        assert!(
            first.lines().all(|l| l == "4 Focus"),
            "native {native}: {out}{err}"
        );
    }
}
