//! One tray process per user via a named mutex + TCP activate port.

use std::io::{Read, Write};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU16, Ordering};
use std::thread;
use std::time::Duration;

use anyhow::{Context, Result};
use windows::core::HSTRING;
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::System::Threading::{CreateMutexW, ReleaseMutex};

const ACTIVATE_PAYLOAD: &[u8] = b"show\n";
static ACTIVATE_PORT: AtomicU16 = AtomicU16::new(0);

/// Whether this process should keep running or exit after notifying the primary.
#[derive(Debug)]
pub enum InstanceRole {
    /// This process owns the tray; `activate_rx` fires when another launch asks to show Commands.
    Primary {
        /// Win32 mutex held until dropped.
        _mutex: MutexGuard,
        activate_rx: crossbeam_channel::Receiver<()>,
    },
    /// Another instance is already running and was asked to show Commands.
    Secondary,
}

/// Keeps the Win32 mutex held until dropped.
#[derive(Debug)]
pub struct MutexGuard {
    handle: HANDLE,
}

unsafe impl Send for MutexGuard {}

impl Drop for MutexGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = ReleaseMutex(self.handle);
            let _ = CloseHandle(self.handle);
        }
    }
}

/// Claim the tray singleton. On secondary launch, notify the primary and return [`InstanceRole::Secondary`].
pub fn claim_instance(mutex_name: &str) -> Result<InstanceRole> {
    let name = HSTRING::from(mutex_name);
    let handle = unsafe { CreateMutexW(None, true, &name) }.context("CreateMutexW")?;
    let already_exists = unsafe { windows::Win32::Foundation::GetLastError() }
        == windows::Win32::Foundation::ERROR_ALREADY_EXISTS;

    if already_exists {
        unsafe {
            let _ = CloseHandle(handle);
        }
        notify_primary()?;
        return Ok(InstanceRole::Secondary);
    }

    let listener = TcpListener::bind("127.0.0.1:0").context("bind activate listener")?;
    let port = listener.local_addr()?.port();
    ACTIVATE_PORT.store(port, Ordering::SeqCst);
    write_activate_port(port)?;

    let (tx, rx) = crossbeam_channel::unbounded();
    thread::Builder::new()
        .name("hsk-activate".into())
        .spawn(move || {
            for stream in listener.incoming() {
                let Ok(mut stream) = stream else { continue };
                let mut buf = [0u8; 32];
                let Ok(n) = stream.read(&mut buf) else {
                    continue;
                };
                if buf[..n]
                    .windows(ACTIVATE_PAYLOAD.len())
                    .any(|w| w == ACTIVATE_PAYLOAD)
                {
                    let _ = tx.send(());
                }
            }
        })
        .context("spawn activate thread")?;

    Ok(InstanceRole::Primary {
        _mutex: MutexGuard { handle },
        activate_rx: rx,
    })
}

fn activate_port_path() -> std::path::PathBuf {
    let base = std::env::var_os("LOCALAPPDATA")
        .map(std::path::PathBuf::from)
        .unwrap_or_else(|| std::env::temp_dir());
    base.join("HarrixSwissKnife")
        .join("rust-tray-activate.port")
}

fn write_activate_port(port: u16) -> Result<()> {
    let path = activate_port_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(&path, port.to_string()).with_context(|| format!("write {}", path.display()))?;
    Ok(())
}

fn read_activate_port() -> Result<u16> {
    let path = activate_port_path();
    let text =
        std::fs::read_to_string(&path).with_context(|| format!("read {}", path.display()))?;
    text.trim()
        .parse()
        .with_context(|| format!("parse activate port from {}", path.display()))
}

fn notify_primary() -> Result<()> {
    let port = read_activate_port()?;
    let mut stream = TcpStream::connect_timeout(
        &std::net::SocketAddr::from(([127, 0, 0, 1], port)),
        Duration::from_millis(500),
    )
    .context("connect to primary activate port")?;
    stream
        .write_all(ACTIVATE_PAYLOAD)
        .context("write activate payload")?;
    let _ = stream.flush();
    Ok(())
}
