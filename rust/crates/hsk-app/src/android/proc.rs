//! Hidden Windows process helpers for Android Gradle / adb jobs.

use std::io::Read;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

/// Combined process result with exit status.
pub struct CmdOut {
    pub ok: bool,
    pub code: i32,
    pub stdout: String,
    pub stderr: String,
}

impl CmdOut {
    pub fn text(&self) -> String {
        combine(&self.stdout, &self.stderr)
    }
}

/// Run `program` without a console window. `timeout` kills a hung child.
///
/// Cancel in the job toast also kills the child, and later calls of the same job
/// return at once.
pub fn run(
    program: &str,
    args: &[&str],
    cwd: Option<&Path>,
    env: Option<&[(String, String)]>,
    timeout: Option<Duration>,
) -> CmdOut {
    if crate::job_cancel::cancelled() {
        return cancelled_out(String::new());
    }
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    if let Some(pairs) = env {
        for (key, value) in pairs {
            cmd.env(key, value);
        }
    }
    hide_window(&mut cmd);
    let spawned = cmd.spawn();
    let Ok(mut child) = spawned else {
        return CmdOut {
            ok: false,
            code: -1,
            stdout: String::new(),
            stderr: format!("Could not start {program}"),
        };
    };
    let stdout_handle = child
        .stdout
        .take()
        .map(|pipe| thread::spawn(move || read_pipe(pipe)));
    let stderr_handle = child
        .stderr
        .take()
        .map(|pipe| thread::spawn(move || read_pipe(pipe)));
    let start = Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break Ok(status),
            Ok(None) if crate::job_cancel::cancelled() => {
                kill_tree(&mut child);
                let stdout = join_pipe(stdout_handle);
                let _ = join_pipe(stderr_handle);
                return cancelled_out(stdout);
            }
            Ok(None) if timeout.is_some_and(|limit| start.elapsed() > limit) => {
                kill_tree(&mut child);
                let stdout = join_pipe(stdout_handle);
                let stderr = join_pipe(stderr_handle);
                return CmdOut {
                    ok: false,
                    code: -1,
                    stdout,
                    stderr: format!(
                        "Command timed out after {} seconds{}{}",
                        timeout.map(|limit| limit.as_secs()).unwrap_or(0),
                        if stderr.is_empty() { "" } else { "\n" },
                        stderr
                    ),
                };
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(err) => break Err(err.to_string()),
        }
    };
    let stdout = join_pipe(stdout_handle);
    let stderr = join_pipe(stderr_handle);
    match status {
        Ok(status) => CmdOut {
            ok: status.success(),
            code: status.code().unwrap_or(-1),
            stdout,
            stderr,
        },
        Err(err) => CmdOut {
            ok: false,
            code: -1,
            stdout,
            stderr: if stderr.is_empty() {
                err
            } else {
                format!("{err}\n{stderr}")
            },
        },
    }
}

fn cancelled_out(stdout: String) -> CmdOut {
    CmdOut {
        ok: false,
        code: -1,
        stdout,
        stderr: "Command cancelled".into(),
    }
}

/// Kill the child with everything it started.
///
/// `gradlew.bat` runs in `cmd.exe`, and the work is done by a nested `java.exe`. If
/// only `cmd.exe` dies, `java.exe` goes on and keeps the output pipes open.
fn kill_tree(child: &mut Child) {
    #[cfg(windows)]
    {
        let mut cmd = Command::new("taskkill");
        cmd.args(["/T", "/F", "/PID", &child.id().to_string()])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null());
        hide_window(&mut cmd);
        let _ = cmd.status();
    }
    let _ = child.kill();
    let _ = child.wait();
}

fn read_pipe(mut pipe: impl Read) -> String {
    let mut bytes = Vec::new();
    let _ = pipe.read_to_end(&mut bytes);
    String::from_utf8_lossy(&bytes).into_owned()
}

fn join_pipe(handle: Option<thread::JoinHandle<String>>) -> String {
    handle
        .and_then(|thread| thread.join().ok())
        .unwrap_or_default()
}

/// Start a detached process (AVD) and return immediately.
pub fn spawn_detached(program: &str, args: &[&str]) -> Result<(), String> {
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null());
    hide_window(&mut cmd);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000 | 0x0000_0008);
    }
    cmd.spawn().map(|_| ()).map_err(|err| err.to_string())
}

fn hide_window(cmd: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    {
        let _ = cmd;
    }
}

fn combine(stdout: &str, stderr: &str) -> String {
    let mut parts = Vec::new();
    if !stdout.trim().is_empty() {
        parts.push(stdout.trim().to_string());
    }
    if !stderr.trim().is_empty() {
        parts.push(stderr.trim().to_string());
    }
    parts.join("\n")
}
