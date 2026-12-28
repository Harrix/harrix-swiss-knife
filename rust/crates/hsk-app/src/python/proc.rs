//! Hidden subprocess helpers for Python project tools.

use std::ffi::OsStr;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

pub struct CmdOut {
    pub ok: bool,
    pub code: i32,
    pub text: String,
}

pub fn venv_python(project: &Path) -> PathBuf {
    if cfg!(windows) {
        project.join(".venv").join("Scripts").join("python.exe")
    } else {
        project.join(".venv").join("bin").join("python")
    }
}

pub fn run_argv(
    program: impl AsRef<OsStr>,
    args: &[String],
    cwd: Option<&Path>,
    extra_env: &[(&str, &str)],
    remove_env: &[&str],
    timeout: Duration,
) -> CmdOut {
    let program = program.as_ref();
    let mut cmd = Command::new(program);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    if let Some(dir) = cwd {
        cmd.current_dir(dir);
    }
    for key in remove_env {
        cmd.env_remove(key);
    }
    for (key, value) in extra_env {
        cmd.env(key, value);
    }
    hide_window(&mut cmd);
    let spawned = cmd.spawn();
    let Ok(mut child) = spawned else {
        return CmdOut {
            ok: false,
            code: -1,
            text: format!("❌ Could not start {}", program.to_string_lossy()),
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
    loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                let stdout = join_pipe(stdout_handle);
                let stderr = join_pipe(stderr_handle);
                return CmdOut {
                    ok: status.success(),
                    code: status.code().unwrap_or(-1),
                    text: combine(&stdout, &stderr),
                };
            }
            Ok(None) if crate::job_cancel::cancelled() => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = join_pipe(stdout_handle);
                let _ = join_pipe(stderr_handle);
                return CmdOut {
                    ok: false,
                    code: -1,
                    text: "Command cancelled".into(),
                };
            }
            Ok(None) if start.elapsed() > timeout => {
                let _ = child.kill();
                let _ = child.wait();
                let stdout = join_pipe(stdout_handle);
                let stderr = join_pipe(stderr_handle);
                let mut text = format!("Command timed out after {} seconds", timeout.as_secs());
                let combined = combine(&stdout, &stderr);
                if !combined.is_empty() {
                    text.push('\n');
                    text.push_str(&combined);
                }
                return CmdOut {
                    ok: false,
                    code: -1,
                    text,
                };
            }
            Ok(None) => thread::sleep(Duration::from_millis(20)),
            Err(err) => {
                let stdout = join_pipe(stdout_handle);
                let stderr = join_pipe(stderr_handle);
                return CmdOut {
                    ok: false,
                    code: -1,
                    text: combine(&stdout, &format!("{err}\n{stderr}")),
                };
            }
        }
    }
}

pub fn run_venv_module(
    project: &Path,
    module: &str,
    module_args: &[String],
    extra_env: &[(&str, &str)],
    timeout: Duration,
) -> CmdOut {
    let python = venv_python(project);
    if !project.join("pyproject.toml").is_file() {
        return CmdOut {
            ok: false,
            code: -1,
            text: format!("❌ Missing pyproject.toml in {}", project.display()),
        };
    }
    if !python.is_file() {
        return CmdOut {
            ok: false,
            code: -1,
            text: format!("❌ Missing {}", python.display()),
        };
    }
    let mut args = vec!["-m".into(), module.to_string()];
    args.extend(module_args.iter().cloned());
    run_argv(
        python.as_os_str(),
        &args,
        Some(project),
        extra_env,
        &["VIRTUAL_ENV"],
        timeout,
    )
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
