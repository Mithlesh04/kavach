// Copyright (c) 2026 Mithlesh and the Kavach contributors
// SPDX-License-Identifier: Apache-2.0 OR MIT
// https://kavachlang.com | https://github.com/Mithlesh04/kavach

//! A plugin's host started on Windows (spec 8.10, decision 0219): in an
//! AppContainer with no capabilities (no network, no user files), with
//! `win32k` calls off, no code made while running and no child processes,
//! suspended, put in a job object (one process, a memory limit, one
//! core's share of the processor, no clipboard or desktop, ended with the
//! game), then let run. Its standard streams are pipes only it inherits.
#![allow(unsafe_code)]

use super::plugins::{Running, Started};
use std::os::windows::io::{FromRawHandle, OwnedHandle, RawHandle};
use std::path::Path;
use std::time::{Duration, Instant};
use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_FILE_NOT_FOUND, HANDLE, HANDLE_FLAG_INHERIT, LocalFree, SetHandleInformation,
};
use windows_sys::Win32::Security::Authorization::ConvertSidToStringSidW;
use windows_sys::Win32::Security::Isolation::{
    CreateAppContainerProfile, DeriveAppContainerSidFromAppContainerName,
};
use windows_sys::Win32::Security::{FreeSid, PSID, SECURITY_ATTRIBUTES, SECURITY_CAPABILITIES};
use windows_sys::Win32::System::JobObjects::{
    AssignProcessToJobObject, CreateJobObjectW, JOB_OBJECT_CPU_RATE_CONTROL_ENABLE,
    JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP, JOB_OBJECT_LIMIT_ACTIVE_PROCESS,
    JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION, JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    JOB_OBJECT_LIMIT_PROCESS_MEMORY, JOBOBJECT_BASIC_UI_RESTRICTIONS,
    JOBOBJECT_CPU_RATE_CONTROL_INFORMATION, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
    JobObjectBasicUIRestrictions, JobObjectCpuRateControlInformation,
    JobObjectExtendedLimitInformation, SetInformationJobObject, TerminateJobObject,
};
use windows_sys::Win32::System::Pipes::CreatePipe;
use windows_sys::Win32::System::Threading::{
    CREATE_SUSPENDED, CreateProcessW, DETACHED_PROCESS, DeleteProcThreadAttributeList,
    EXTENDED_STARTUPINFO_PRESENT, GetExitCodeProcess, INFINITE, InitializeProcThreadAttributeList,
    LPPROC_THREAD_ATTRIBUTE_LIST, PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY,
    PROC_THREAD_ATTRIBUTE_HANDLE_LIST, PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY,
    PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, PROCESS_INFORMATION, ResumeThread,
    STARTF_USESTDHANDLES, STARTUPINFOEXW, WaitForSingleObject,
};

/// The AppContainer every plugin host runs in.
const CONTAINER: &str = "kavach.plugin.host";
/// `win32k` calls off, and no code made while running, for good.
const MITIGATIONS: u64 = (1 << 28) | (1 << 36);
/// No child processes.
const NO_CHILDREN: u32 = 1;
/// Every UI limit a job has: desktop, display, clipboard, atoms, handles…
const ALL_UI: u32 = 0xFF;

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain([0]).collect()
}

/// The host at `path`, started sandboxed with a budget of `memory` bytes
/// (the job allows `margin` more), and `extra` arguments.
pub(crate) fn start(
    path: &Path,
    memory: u64,
    margin: u64,
    extra: &[String],
) -> Result<Started, String> {
    start_in(CONTAINER, path, memory, margin, extra)
}

/// How long the first start on a machine tries to get its container made.
const MAKING: Duration = Duration::from_secs(5);

/// `start`, in the AppContainer named `container`.
fn start_in(
    container: &str,
    path: &Path,
    memory: u64,
    margin: u64,
    extra: &[String],
) -> Result<Started, String> {
    let sid = Sid::container(container)?;
    sid.may_run(path)?;
    let (child_in, game_in) = pipe(true)?;
    let (game_out, child_out) = pipe(false)?;
    let (game_err, child_err) = pipe(false)?;
    let inherited = [child_in.0, child_out.0, child_err.0];
    let mut line = format!("\"{}\" --memory {memory}", path.display());
    for a in extra {
        line.push_str(&format!(" \"{a}\""));
    }
    let mut line = wide(&line);
    let app = wide(&path.display().to_string());
    let caps = SECURITY_CAPABILITIES {
        AppContainerSid: sid.0,
        Capabilities: std::ptr::null_mut(),
        CapabilityCount: 0,
        Reserved: 0,
    };
    let mut list = Attributes::new(4)?;
    list.set(PROC_THREAD_ATTRIBUTE_SECURITY_CAPABILITIES, &caps)?;
    list.set(PROC_THREAD_ATTRIBUTE_MITIGATION_POLICY, &MITIGATIONS)?;
    list.set(PROC_THREAD_ATTRIBUTE_CHILD_PROCESS_POLICY, &NO_CHILDREN)?;
    list.set(PROC_THREAD_ATTRIBUTE_HANDLE_LIST, &inherited)?;
    // SAFETY: a zeroed STARTUPINFOEXW is valid; its size, flags, handles
    // and attribute list are set below.
    let mut info: STARTUPINFOEXW = unsafe { std::mem::zeroed() };
    info.StartupInfo.cb = std::mem::size_of::<STARTUPINFOEXW>() as u32;
    info.StartupInfo.dwFlags = STARTF_USESTDHANDLES;
    info.StartupInfo.hStdInput = child_in.0;
    info.StartupInfo.hStdOutput = child_out.0;
    info.StartupInfo.hStdError = child_err.0;
    info.lpAttributeList = list.ptr();
    // SAFETY: a zeroed PROCESS_INFORMATION is valid until the call fills it.
    let mut pi: PROCESS_INFORMATION = unsafe { std::mem::zeroed() };
    // No console: a console host can't start inside the AppContainer.
    let flags = EXTENDED_STARTUPINFO_PRESENT | CREATE_SUSPENDED | DETACHED_PROCESS;
    // The first host on a machine makes the container. When several make
    // it at the same moment, in this program or others, Windows may fail
    // some and leave no container at all: a start then finds "no file",
    // though the host is there, until one makes it again.
    let started = Instant::now();
    let failed = loop {
        // SAFETY: every pointer is to a value that lives through the call:
        // the paths and command line end in 0, `line` is writable as the
        // call needs, the attribute list holds `caps`, `MITIGATIONS`,
        // `NO_CHILDREN` and `inherited`, all alive here; only the listed
        // handles are passed on.
        let made = unsafe {
            CreateProcessW(
                app.as_ptr(),
                line.as_mut_ptr(),
                std::ptr::null(),
                std::ptr::null(),
                1,
                flags,
                std::ptr::null(),
                std::ptr::null(),
                &info.StartupInfo,
                &mut pi,
            )
        };
        if made != 0 {
            break None;
        }
        let e = std::io::Error::last_os_error();
        let no_file = e.raw_os_error() == Some(ERROR_FILE_NOT_FOUND as i32);
        if !no_file || !path.is_file() || started.elapsed() > MAKING {
            break Some(e);
        }
        std::thread::sleep(Duration::from_millis(20));
        drop(Sid::container(container)?);
    };
    drop((child_in, child_out, child_err));
    if let Some(e) = failed {
        return Err(format!("the plugin host couldn't start: {e}"));
    }
    let process = match job(pi.hProcess, memory.saturating_add(margin)) {
        Ok(job) => Process {
            process: pi.hProcess,
            job,
        },
        Err(why) => {
            // SAFETY: the suspended process and its handles are ours,
            // closed once.
            unsafe {
                windows_sys::Win32::System::Threading::TerminateProcess(pi.hProcess, 1);
                CloseHandle(pi.hThread);
                CloseHandle(pi.hProcess);
            }
            return Err(why);
        }
    };
    // SAFETY: the thread is suspended, ours, and in the job now.
    unsafe {
        ResumeThread(pi.hThread);
        CloseHandle(pi.hThread);
    }
    Ok(Started {
        input: Box::new(game_in.file()),
        output: Box::new(game_out.file()),
        errors: Box::new(game_err.file()),
        process: Box::new(process),
    })
}

/// A new job holding `process`: the limits above.
fn job(process: HANDLE, most: u64) -> Result<HANDLE, String> {
    let fail = || format!("the plugin's job: {}", std::io::Error::last_os_error());
    // SAFETY: no name and no security attributes; the handle is checked.
    let job = unsafe { CreateJobObjectW(std::ptr::null(), std::ptr::null()) };
    if job.is_null() {
        return Err(fail());
    }
    let mut limits = JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
    limits.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
        | JOB_OBJECT_LIMIT_ACTIVE_PROCESS
        | JOB_OBJECT_LIMIT_PROCESS_MEMORY
        | JOB_OBJECT_LIMIT_DIE_ON_UNHANDLED_EXCEPTION;
    limits.BasicLimitInformation.ActiveProcessLimit = 1;
    limits.ProcessMemoryLimit = most as usize;
    let ui = JOBOBJECT_BASIC_UI_RESTRICTIONS {
        UIRestrictionsClass: ALL_UI,
    };
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get()) as u32;
    let mut cpu = JOBOBJECT_CPU_RATE_CONTROL_INFORMATION {
        ControlFlags: JOB_OBJECT_CPU_RATE_CONTROL_ENABLE | JOB_OBJECT_CPU_RATE_CONTROL_HARD_CAP,
        ..Default::default()
    };
    cpu.Anonymous.CpuRate = (10_000 / cores).max(1);
    let set = |class, info: *const std::ffi::c_void, size: usize| {
        // SAFETY: `info` points at the struct the system reads for
        // `class`, of `size` bytes, alive through the call.
        unsafe { SetInformationJobObject(job, class, info, size as u32) != 0 }
    };
    let ok = set(
        JobObjectExtendedLimitInformation,
        std::ptr::from_ref(&limits).cast(),
        std::mem::size_of_val(&limits),
    ) && set(
        JobObjectBasicUIRestrictions,
        std::ptr::from_ref(&ui).cast(),
        std::mem::size_of_val(&ui),
    ) && set(
        JobObjectCpuRateControlInformation,
        std::ptr::from_ref(&cpu).cast(),
        std::mem::size_of_val(&cpu),
    );
    // SAFETY: both handles are open and ours.
    if !ok || unsafe { AssignProcessToJobObject(job, process) } == 0 {
        let why = fail();
        // SAFETY: the job is ours, closed once.
        unsafe { CloseHandle(job) };
        return Err(why);
    }
    Ok(job)
}

/// The host's process and its job.
struct Process {
    process: HANDLE,
    job: HANDLE,
}

// SAFETY: the handles are only numbers here; Windows lets any thread use
// them, and `Process` is used by one thread at a time (behind a lock).
unsafe impl Send for Process {}

impl Running for Process {
    fn kill(&mut self) {
        // SAFETY: the job is open until `drop`.
        unsafe { TerminateJobObject(self.job, 1) };
    }

    fn wait(&mut self) -> Option<String> {
        let mut code = 0u32;
        // SAFETY: the process handle is open until `drop`; `code` is ours.
        unsafe {
            WaitForSingleObject(self.process, INFINITE);
            GetExitCodeProcess(self.process, &mut code);
        }
        Some(format!("exit code: {code:#x}"))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        // SAFETY: both handles are ours, closed once; closing the job ends
        // the host if it still runs.
        unsafe {
            CloseHandle(self.process);
            if !self.job.is_null() {
                CloseHandle(self.job);
            }
        }
    }
}

/// One end of a pipe.
struct End(HANDLE);

impl End {
    fn file(self) -> std::fs::File {
        let h = self.0;
        std::mem::forget(self);
        // SAFETY: `h` is an open handle that only this `File` owns now.
        std::fs::File::from(unsafe { OwnedHandle::from_raw_handle(h as RawHandle) })
    }
}

impl Drop for End {
    fn drop(&mut self) {
        // SAFETY: the handle is ours, closed once.
        unsafe { CloseHandle(self.0) };
    }
}

/// A pipe whose child's end is inheritable: `(child, game)` when the
/// child reads (`child_reads`), else `(game, child)`.
fn pipe(child_reads: bool) -> Result<(End, End), String> {
    let sa = SECURITY_ATTRIBUTES {
        nLength: std::mem::size_of::<SECURITY_ATTRIBUTES>() as u32,
        lpSecurityDescriptor: std::ptr::null_mut(),
        bInheritHandle: 1,
    };
    let (mut read, mut write) = (std::ptr::null_mut(), std::ptr::null_mut());
    // SAFETY: both out pointers and `sa` live through the call.
    if unsafe { CreatePipe(&mut read, &mut write, &sa, 0) } == 0 {
        return Err(format!("a pipe: {}", std::io::Error::last_os_error()));
    }
    let (read, write) = (End(read), End(write));
    let game = if child_reads { &write } else { &read };
    // SAFETY: the game's end is open; it stops being inheritable.
    unsafe { SetHandleInformation(game.0, HANDLE_FLAG_INHERIT, 0) };
    Ok((read, write))
}

/// The AppContainer's SID.
struct Sid(PSID);

impl Sid {
    fn container(name: &str) -> Result<Sid, String> {
        let name = wide(name);
        let shown = wide("Kavach plugin host");
        let mut sid: PSID = std::ptr::null_mut();
        // SAFETY: the names end in 0 and live through the call; `sid` is
        // ours to free with `FreeSid`.
        let made = unsafe {
            CreateAppContainerProfile(
                name.as_ptr(),
                shown.as_ptr(),
                shown.as_ptr(),
                std::ptr::null(),
                0,
                &mut sid,
            )
        };
        if made != 0 {
            // SAFETY: as above; the profile exists already.
            let found =
                unsafe { DeriveAppContainerSidFromAppContainerName(name.as_ptr(), &mut sid) };
            if found != 0 {
                return Err(format!("the plugin's AppContainer: {found:#x}"));
            }
        }
        Ok(Sid(sid))
    }

    /// Lets the container read and run the host program, once a run: a
    /// folder outside `Program Files` isn't readable from one.
    fn may_run(&self, path: &Path) -> Result<(), String> {
        static GRANTED: std::sync::OnceLock<Result<(), String>> = std::sync::OnceLock::new();
        GRANTED
            .get_or_init(|| {
                let mut text: windows_sys::core::PWSTR = std::ptr::null_mut();
                // SAFETY: the SID is valid; the text is freed with `LocalFree`.
                if unsafe { ConvertSidToStringSidW(self.0, &mut text) } == 0 {
                    return Err("the plugin's AppContainer has no name".into());
                }
                // SAFETY: `text` ends in 0, as the call made it.
                let len = (0..).take_while(|i| unsafe { *text.add(*i) } != 0).count();
                // SAFETY: `len` characters were counted above.
                let sid =
                    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(text, len) });
                // SAFETY: made by the call above, freed once.
                unsafe { LocalFree(text.cast()) };
                let granted = std::process::Command::new("icacls")
                    .arg(path)
                    .arg("/grant")
                    .arg(format!("*{sid}:(RX)"))
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .status();
                match granted {
                    Ok(s) if s.success() => Ok(()),
                    _ => Err(format!(
                        "the plugin host `{}` can't be made readable to its sandbox",
                        path.display()
                    )),
                }
            })
            .clone()
    }
}

impl Drop for Sid {
    fn drop(&mut self) {
        // SAFETY: made by the calls in `container`, freed once.
        unsafe { FreeSid(self.0) };
    }
}

/// A process's attribute list, freed when dropped.
struct Attributes(Vec<u8>);

impl Attributes {
    fn new(count: u32) -> Result<Attributes, String> {
        let mut size = 0usize;
        // SAFETY: asking for the size passes no list.
        unsafe { InitializeProcThreadAttributeList(std::ptr::null_mut(), count, 0, &mut size) };
        let mut list = Attributes(vec![0u8; size]);
        // SAFETY: the buffer is `size` bytes, as asked.
        if unsafe { InitializeProcThreadAttributeList(list.ptr(), count, 0, &mut size) } == 0 {
            return Err(format!(
                "an attribute list: {}",
                std::io::Error::last_os_error()
            ));
        }
        Ok(list)
    }

    fn ptr(&mut self) -> LPPROC_THREAD_ATTRIBUTE_LIST {
        self.0.as_mut_ptr().cast()
    }

    /// Sets `attribute` to `value`, which must outlive the list's use.
    fn set<T: ?Sized>(&mut self, attribute: u32, value: &T) -> Result<(), String> {
        // SAFETY: the list was initialized; `value` is read by the system
        // when the process is made, which the caller keeps it alive for.
        let ok = unsafe {
            windows_sys::Win32::System::Threading::UpdateProcThreadAttribute(
                self.ptr(),
                0,
                attribute as usize,
                std::ptr::from_ref(value).cast(),
                std::mem::size_of_val(value),
                std::ptr::null_mut(),
                std::ptr::null(),
            )
        };
        if ok == 0 {
            return Err(format!("an attribute: {}", std::io::Error::last_os_error()));
        }
        Ok(())
    }
}

impl Drop for Attributes {
    fn drop(&mut self) {
        // SAFETY: initialized in `new`, deleted once.
        unsafe { DeleteProcThreadAttributeList(self.ptr()) };
    }
}

#[cfg(test)]
mod tests {
    use super::{start_in, wide};
    use windows_sys::Win32::Security::Isolation::DeleteAppContainerProfile;

    /// An AppContainer of the test's own, removed when dropped.
    struct Own(String);

    impl Drop for Own {
        fn drop(&mut self) {
            // SAFETY: the name ends in 0 and lives through the call.
            unsafe { DeleteAppContainerProfile(wide(&self.0).as_ptr()) };
        }
    }

    /// On a machine that never ran a plugin, hosts started at once all
    /// start, though they make the same AppContainer at once. The host
    /// here is this test program, which ends at once, as it knows no
    /// `--memory`; its containers are the test's own.
    #[test]
    fn the_first_hosts_on_a_machine_start_at_once() {
        let host = std::env::current_exe().unwrap();
        for round in 0..5 {
            let own = Own(format!("kavach.test.{}.{round}", std::process::id()));
            let start = || start_in(&own.0, &host, 64 << 20, 64 << 20, &[]).err();
            let failed: Vec<String> = std::thread::scope(|s| {
                let all: Vec<_> = (0..8).map(|_| s.spawn(start)).collect();
                all.into_iter().filter_map(|t| t.join().unwrap()).collect()
            });
            assert!(failed.is_empty(), "round {round}: {failed:?}");
        }
    }
}
