//! Spawn and supervise the Python rust_bridge worker.

use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::time::Duration;

use anyhow::{bail, Context, Result};

use crate::ipc::WorkerClient;

pub struct WorkerProcess {
    pub child: Child,
    pub port: u16,
}

pub fn find_project_root() -> Result<PathBuf> {
    if let Ok(root) = std::env::var("HSK_ROOT") {
        let path = PathBuf::from(root);
        if path.is_dir() {
            return Ok(path);
        }
    }
    let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let from_manifest = manifest
        .join("../../..")
        .canonicalize()
        .unwrap_or_else(|_| manifest.join("../../.."));
    // Reports and Explorer need the path without the `\\?\` prefix.
    let from_manifest = crate::icons_catalog::plain_path(&from_manifest);
    if from_manifest.join("pyproject.toml").is_file() {
        return Ok(from_manifest);
    }
    let mut dir = std::env::current_dir()?;
    loop {
        if dir.join("pyproject.toml").is_file() {
            return Ok(dir);
        }
        if !dir.pop() {
            break;
        }
    }
    bail!("could not find project root (set HSK_ROOT)")
}

pub fn find_python(project_root: &Path) -> Result<PathBuf> {
    if let Ok(python) = std::env::var("HSK_PYTHON") {
        let path = PathBuf::from(python);
        if path.is_file() {
            return Ok(path);
        }
    }
    let candidates = [
        project_root.join(".venv/Scripts/python.exe"),
        project_root.join(".venv/bin/python"),
    ];
    for path in candidates {
        if path.is_file() {
            return Ok(path);
        }
    }
    bail!(
        "Python not found under {}. Set HSK_PYTHON to the venv interpreter.",
        project_root.display()
    )
}

fn pick_free_port() -> Result<u16> {
    let listener = TcpListener::bind("127.0.0.1:0")?;
    Ok(listener.local_addr()?.port())
}

pub fn spawn_worker(project_root: &Path) -> Result<WorkerProcess> {
    let python = find_python(project_root)?;
    let port = pick_free_port()?;
    let mut cmd = Command::new(&python);
    cmd.arg("-m")
        .arg("harrix_swiss_knife.rust_bridge")
        .arg("--host")
        .arg("127.0.0.1")
        .arg("--port")
        .arg(port.to_string())
        .current_dir(project_root)
        .stdin(Stdio::null())
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit());

    let src = project_root.join("src");
    if src.is_dir() {
        let existing = std::env::var_os("PYTHONPATH").unwrap_or_default();
        let mut parts = vec![src.as_os_str().to_os_string()];
        if !existing.is_empty() {
            parts.push(existing);
        }
        let joined = std::env::join_paths(parts).context("join PYTHONPATH")?;
        cmd.env("PYTHONPATH", joined);
    }

    let child = cmd
        .spawn()
        .with_context(|| format!("spawn worker via {}", python.display()))?;

    // Wait until the bridge accepts connections.
    let mut client = WorkerClient::try_connect_loop("127.0.0.1", port, 80)
        .context("waiting for Python worker")?;
    client.ping().context("worker ping")?;

    Ok(WorkerProcess { child, port })
}

impl WorkerProcess {
    pub fn shutdown(mut self) {
        if let Ok(mut client) = WorkerClient::connect("127.0.0.1", self.port) {
            let _ = client.shutdown();
        }
        std::thread::sleep(Duration::from_millis(200));
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// One-shot Python bridge for catalog actions not yet ported to native Rust.
pub fn run_action_once(project_root: &Path, action_id: &str) -> Result<()> {
    let worker = spawn_worker(project_root)?;
    let mut client =
        WorkerClient::connect("127.0.0.1", worker.port).context("connect to one-shot worker")?;
    let result = client.run_action(action_id);
    worker.shutdown();
    result.map(|_| ())
}

pub fn app_icon_path(project_root: &Path) -> PathBuf {
    project_root.join("src/harrix_swiss_knife/assets/app.ico")
}
