// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! While a `std.app` dialog is open, the program's other tasks go on
//! (spec 14.30, 9.7): the dialog waits on the runtime's pool, not on the
//! task's worker. PowerShell finds the dialog through UI Automation and
//! closes it after a moment, as the accessibility test invokes a button;
//! no mouse or key is pressed. It shows a real dialog, so it runs only
//! by hand on a Windows desktop:
//! `cargo test -p kavach-cli --test dialogs -- --ignored`.
#![cfg(windows)]

use std::io::Read;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// A task counts every 10 ms while the main task shows a message; then
/// the program prints how far it counted meanwhile. `TITLE` is made
/// unique for each run.
const PROGRAM: &str = "use std.app
use std.time

fn main() uses Window, Clock, Console {
    const ticks = Shared(0)
    const counter = spawn {
        for _ in 0..100000 {
            ticks.update(t => t + 1)
            time.sleep_ms(10)
        }
    }
    time.sleep_ms(50)
    const before = ticks.get()
    app.message(\"TITLE\", \"The test closes this.\")
    print(ticks.get() - before)
    counter.cancel()
}
";

/// Finds the top-level window titled `TITLE`, waits 1.5 s, and closes
/// it through its window pattern.
const SCRIPT: &str = "
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
$A = [System.Windows.Automation.AutomationElement]
$name = New-Object System.Windows.Automation.PropertyCondition($A::NameProperty, 'TITLE')
$win = $null
$until = (Get-Date).AddSeconds(60)
while ($win -eq $null -and (Get-Date) -lt $until) {
    $win = $A::RootElement.FindFirst([System.Windows.Automation.TreeScope]::Children, $name)
    if ($win -eq $null) { Start-Sleep -Milliseconds 200 }
}
if ($win -eq $null) { 'no dialog'; exit 1 }
Start-Sleep -Milliseconds 1500
$win.GetCurrentPattern([System.Windows.Automation.WindowPattern]::Pattern).Close()
'closed'
";

/// The counting task ran while the dialog was open, about 150 times in
/// its 1.5 s, in the interpreter and in native code; before the fix it
/// ran 0 times, as the dialog held the task's worker.
#[test]
#[ignore = "shows a real dialog and closes it through UI Automation: run by hand on a Windows desktop"]
fn other_tasks_run_while_a_dialog_is_open() {
    for native in [false, true] {
        let title = format!("Kavach dialog {} {native}", std::process::id());
        let dir = Path::new(env!("CARGO_TARGET_TMPDIR"))
            .join(format!("kavach-dialog-{native}-{}", std::process::id()));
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
        let closed = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command"])
            .arg(SCRIPT.replace("TITLE", &title))
            .output()
            .unwrap();
        let closed = String::from_utf8_lossy(&closed.stdout).to_string();
        // The program ends once the dialog closes; it is ended if not.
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
        assert_eq!(closed.trim(), "closed", "native {native}: {err}");
        let ticks: i64 = out.trim().parse().unwrap_or(-1);
        assert!(ticks >= 30, "native {native}: {out}{err}");
    }
}
