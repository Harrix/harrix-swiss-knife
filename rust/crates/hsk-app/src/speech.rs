//! Record microphone audio with the Windows MCI waveaudio device.

use std::path::Path;
use std::time::Duration;

use anyhow::{bail, Context, Result};

/// Record `seconds` of microphone audio and return WAV bytes.
pub fn record_wav(project_root: &Path, seconds: u64) -> Result<Vec<u8>> {
    let dir = project_root.join("temp").join("audio");
    std::fs::create_dir_all(&dir)?;
    let path = dir.join("hsk-voice.wav");
    record_to(&path, seconds)?;
    let bytes = std::fs::read(&path).context("read recording")?;
    if bytes.len() < 512 {
        bail!("Recording is too short");
    }
    Ok(bytes)
}

/// Start an open-ended microphone recording.
pub fn start_record() -> Result<()> {
    #[cfg(windows)]
    {
        let _ = mci("close hskrec");
        mci("open new type waveaudio alias hskrec")?;
        mci("record hskrec")?;
        Ok(())
    }
    #[cfg(not(windows))]
    {
        bail!("Voice recording is available on Windows")
    }
}

/// Stop the current recording, save WAV to `path`, and return the bytes.
pub fn stop_record(path: &Path) -> Result<Vec<u8>> {
    #[cfg(windows)]
    {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        mci("stop hskrec")?;
        let save = format!("save hskrec \"{}\"", path.display());
        let saved = mci(&save);
        let _ = mci("close hskrec");
        saved?;
        let bytes = std::fs::read(path).context("read recording")?;
        if bytes.len() < 512 {
            bail!("Recording is too short");
        }
        Ok(bytes)
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        bail!("Voice recording is available on Windows")
    }
}

/// Abort the current recording without keeping a file.
pub fn cancel_record() {
    #[cfg(windows)]
    {
        let _ = mci("stop hskrec");
        let _ = mci("close hskrec");
    }
}

#[cfg(windows)]
fn record_to(path: &Path, seconds: u64) -> Result<()> {
    start_record()?;
    std::thread::sleep(Duration::from_secs(seconds.max(2)));
    stop_record(path)?;
    Ok(())
}

#[cfg(windows)]
fn mci(command: &str) -> Result<()> {
    use windows::core::HSTRING;
    use windows::Win32::Media::Multimedia::mciSendStringW;
    let cmd = HSTRING::from(command);
    let code = unsafe { mciSendStringW(&cmd, None, None) };
    if code != 0 {
        bail!("MCI `{command}` failed ({code})");
    }
    Ok(())
}

#[cfg(not(windows))]
fn record_to(_path: &Path, _seconds: u64) -> Result<()> {
    bail!("Voice recording is available on Windows")
}
