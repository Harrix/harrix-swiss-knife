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
    if let Err(err) = stop_record(path) {
        cancel_record();
        return Err(err);
    }
    Ok(())
}

#[cfg(windows)]
pub(crate) fn mci(command: &str) -> Result<()> {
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

/// One microphone that `waveIn` can open.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InputDevice {
    /// `waveIn` device id.
    pub id: u32,
    /// Name shown in the microphone list.
    pub name: String,
}

/// Microphones reported by Windows, in device-id order.
pub fn list_input_devices() -> Vec<InputDevice> {
    #[cfg(windows)]
    {
        list_input_devices_windows()
    }
    #[cfg(not(windows))]
    {
        Vec::new()
    }
}

/// Last microphone chosen in the speech dialog.
pub fn load_saved_microphone() -> Option<u32> {
    let text = std::fs::read_to_string(microphone_pref_path()).ok()?;
    text.trim().parse().ok()
}

/// Remember the microphone chosen in the speech dialog.
pub fn save_microphone(id: u32) {
    let path = microphone_pref_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    let _ = std::fs::write(path, id.to_string());
}

fn microphone_pref_path() -> std::path::PathBuf {
    let base = if cfg!(windows) {
        std::env::var_os("LOCALAPPDATA")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join("HarrixSwissKnife")
    } else {
        std::env::var_os("XDG_DATA_HOME")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| {
                std::env::var_os("HOME")
                    .map(std::path::PathBuf::from)
                    .unwrap_or_else(std::env::temp_dir)
                    .join(".local")
                    .join("share")
            })
            .join("harrix-swiss-knife")
    };
    base.join("speech_microphone.txt")
}

/// Live microphone capture for the speech dialog.
pub struct Recorder {
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    peaks: std::sync::Arc<parking_lot::Mutex<Vec<f32>>>,
    started: std::time::Instant,
    join: Option<std::thread::JoinHandle<Result<Vec<u8>>>>,
}

impl Recorder {
    /// Start capturing from `device_id`.
    pub fn start(device_id: u32) -> Result<Self> {
        #[cfg(windows)]
        {
            start_recorder(device_id)
        }
        #[cfg(not(windows))]
        {
            let _ = device_id;
            bail!("Voice recording is available on Windows")
        }
    }

    /// Seconds since capture started.
    pub fn elapsed_secs(&self) -> u64 {
        self.started.elapsed().as_secs()
    }

    /// Recent peak levels in `0.0..=1.0`.
    pub fn peaks(&self) -> Vec<f32> {
        self.peaks.lock().clone()
    }

    /// Stop capture and return mono 16-bit PCM.
    pub fn stop(mut self) -> Result<Vec<u8>> {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        let join = self.join.take().context("recording thread missing")?;
        join.join()
            .map_err(|_| anyhow::anyhow!("Recording thread failed"))?
    }

    /// Stop capture and discard the audio.
    pub fn cancel(mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

impl Drop for Recorder {
    fn drop(&mut self) {
        self.stop.store(true, std::sync::atomic::Ordering::SeqCst);
        if let Some(join) = self.join.take() {
            let _ = join.join();
        }
    }
}

/// Write mono 16-bit PCM as a WAV file.
pub fn write_wav(path: &Path, pcm: &[u8], sample_rate: u32) -> Result<()> {
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(path, wav_bytes(pcm, sample_rate)).context("write wav")
}

/// Sample rate used by the speech dialog recorder.
pub const RECORD_SAMPLE_RATE: u32 = 16_000;

fn wav_bytes(pcm: &[u8], sample_rate: u32) -> Vec<u8> {
    let data_len = pcm.len() as u32;
    let mut out = Vec::with_capacity(44 + pcm.len());
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(36 + data_len).to_le_bytes());
    out.extend_from_slice(b"WAVE");
    out.extend_from_slice(b"fmt ");
    out.extend_from_slice(&16u32.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&sample_rate.to_le_bytes());
    out.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&16u16.to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&data_len.to_le_bytes());
    out.extend_from_slice(pcm);
    out
}

/// Start playback of an audio file.
pub fn play_file(path: &Path) -> Result<()> {
    #[cfg(windows)]
    {
        stop_playback();
        let open = format!("open \"{}\" alias hskplay", path.display());
        mci(&open)?;
        mci("play hskplay")
    }
    #[cfg(not(windows))]
    {
        let _ = path;
        bail!("Playback is available on Windows")
    }
}

/// Pause the current playback.
pub fn pause_playback() {
    #[cfg(windows)]
    {
        let _ = mci("pause hskplay");
    }
}

/// Resume paused playback.
pub fn resume_playback() {
    #[cfg(windows)]
    {
        let _ = mci("resume hskplay");
    }
}

/// Stop playback and release the MCI alias.
pub fn stop_playback() {
    #[cfg(windows)]
    {
        let _ = mci("stop hskplay");
        let _ = mci("close hskplay");
    }
}

/// `playing`, `paused`, `stopped`, or empty when nothing is open.
pub fn playback_mode() -> String {
    #[cfg(windows)]
    {
        mci_query("status hskplay mode").unwrap_or_default()
    }
    #[cfg(not(windows))]
    {
        String::new()
    }
}

#[cfg(windows)]
pub(crate) fn mci_query(command: &str) -> Result<String> {
    use windows::core::HSTRING;
    use windows::Win32::Media::Multimedia::mciSendStringW;
    let cmd = HSTRING::from(command);
    let mut buf = [0u16; 128];
    let code = unsafe { mciSendStringW(&cmd, Some(&mut buf), None) };
    if code != 0 {
        bail!("MCI `{command}` failed ({code})");
    }
    let end = buf.iter().position(|ch| *ch == 0).unwrap_or(buf.len());
    Ok(String::from_utf16_lossy(&buf[..end]).trim().to_string())
}

#[cfg(windows)]
fn list_input_devices_windows() -> Vec<InputDevice> {
    use windows::Win32::Media::Audio::{waveInGetDevCapsW, waveInGetNumDevs, WAVEINCAPSW};
    let count = unsafe { waveInGetNumDevs() };
    let mut devices = Vec::new();
    for id in 0..count {
        let mut caps = WAVEINCAPSW::default();
        let size = std::mem::size_of::<WAVEINCAPSW>() as u32;
        let code = unsafe { waveInGetDevCapsW(id as usize, &mut caps, size) };
        if code != 0 {
            continue;
        }
        let name_raw = caps.szPname;
        let end = name_raw
            .iter()
            .position(|ch| *ch == 0)
            .unwrap_or(name_raw.len());
        let name = String::from_utf16_lossy(&name_raw[..end])
            .trim()
            .to_string();
        if name.is_empty() {
            continue;
        }
        devices.push(InputDevice { id, name });
    }
    devices
}

#[cfg(windows)]
fn start_recorder(device_id: u32) -> Result<Recorder> {
    let stop = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let peaks = std::sync::Arc::new(parking_lot::Mutex::new(Vec::new()));
    let (ready_tx, ready_rx) = std::sync::mpsc::channel();
    let stop_thread = stop.clone();
    let peaks_thread = peaks.clone();
    let join =
        std::thread::spawn(move || capture_loop(device_id, stop_thread, peaks_thread, ready_tx));
    match ready_rx.recv_timeout(Duration::from_secs(3)) {
        Ok(Ok(())) => Ok(Recorder {
            stop,
            peaks,
            started: std::time::Instant::now(),
            join: Some(join),
        }),
        Ok(Err(err)) => {
            let _ = join.join();
            Err(err)
        }
        Err(_) => {
            stop.store(true, std::sync::atomic::Ordering::SeqCst);
            let _ = join.join();
            bail!("Microphone did not start")
        }
    }
}

#[cfg(windows)]
fn capture_loop(
    device_id: u32,
    stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
    peaks: std::sync::Arc<parking_lot::Mutex<Vec<f32>>>,
    ready: std::sync::mpsc::Sender<Result<()>>,
) -> Result<Vec<u8>> {
    use windows::core::PCWSTR;
    use windows::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
    use windows::Win32::Media::Audio::{
        waveInAddBuffer, waveInOpen, waveInPrepareHeader, waveInReset, waveInStart, waveInStop,
        CALLBACK_EVENT, HWAVEIN, WAVEFORMATEX, WAVEHDR, WAVE_FORMAT_PCM,
    };
    use windows::Win32::System::Threading::{CreateEventW, WaitForSingleObject};

    const BUFFERS: usize = 4;
    const FRAMES: usize = 1600;
    let bytes = FRAMES * 2;

    let event = match unsafe { CreateEventW(None, false, false, PCWSTR::null()) } {
        Ok(event) => event,
        Err(err) => {
            let message = anyhow::anyhow!("CreateEvent failed: {err}");
            let _ = ready.send(Err(anyhow::anyhow!("{message}")));
            return Err(message);
        }
    };

    let format = WAVEFORMATEX {
        wFormatTag: WAVE_FORMAT_PCM as u16,
        nChannels: 1,
        nSamplesPerSec: RECORD_SAMPLE_RATE,
        nAvgBytesPerSec: RECORD_SAMPLE_RATE * 2,
        nBlockAlign: 2,
        wBitsPerSample: 16,
        cbSize: 0,
    };
    let mut handle = HWAVEIN::default();
    let opened = unsafe {
        waveInOpen(
            Some(&mut handle),
            device_id,
            &format,
            Some(event.0 as usize),
            None,
            CALLBACK_EVENT,
        )
    };
    if opened != 0 {
        let _ = unsafe { CloseHandle(event) };
        let err = anyhow::anyhow!("Could not open the microphone ({opened})");
        let _ = ready.send(Err(anyhow::anyhow!("{err}")));
        return Err(err);
    }

    let mut chunks: Vec<Vec<u8>> = (0..BUFFERS).map(|_| vec![0u8; bytes]).collect();
    let mut headers: Vec<WAVEHDR> = Vec::with_capacity(BUFFERS);
    for chunk in &mut chunks {
        headers.push(WAVEHDR {
            lpData: windows::core::PSTR(chunk.as_mut_ptr()),
            dwBufferLength: bytes as u32,
            dwBytesRecorded: 0,
            dwUser: 0,
            dwFlags: 0,
            dwLoops: 0,
            lpNext: std::ptr::null_mut(),
            reserved: 0,
        });
    }
    let header_size = std::mem::size_of::<WAVEHDR>() as u32;
    for header in &mut headers {
        let prepared = unsafe { waveInPrepareHeader(handle, header, header_size) };
        let queued = if prepared == 0 {
            unsafe { waveInAddBuffer(handle, header, header_size) }
        } else {
            prepared
        };
        if queued != 0 {
            cleanup_wave_in(handle, &mut headers, header_size, event);
            let err = anyhow::anyhow!("Could not queue microphone buffers ({queued})");
            let _ = ready.send(Err(anyhow::anyhow!("{err}")));
            return Err(err);
        }
    }
    let started = unsafe { waveInStart(handle) };
    if started != 0 {
        cleanup_wave_in(handle, &mut headers, header_size, event);
        let err = anyhow::anyhow!("Could not start the microphone ({started})");
        let _ = ready.send(Err(anyhow::anyhow!("{err}")));
        return Err(err);
    }
    let _ = ready.send(Ok(()));

    let mut pcm = Vec::new();
    while !stop.load(std::sync::atomic::Ordering::SeqCst) {
        let wait = unsafe { WaitForSingleObject(event, 100) };
        if wait != WAIT_OBJECT_0 && wait.0 != 0 {
            // Timeout is fine; still scan completed buffers.
        }
        drain_buffers(
            handle,
            &mut headers,
            &chunks,
            header_size,
            &mut pcm,
            &peaks,
            false,
        );
    }
    let _ = unsafe { waveInStop(handle) };
    let _ = unsafe { waveInReset(handle) };
    drain_buffers(
        handle,
        &mut headers,
        &chunks,
        header_size,
        &mut pcm,
        &peaks,
        true,
    );
    cleanup_wave_in(handle, &mut headers, header_size, event);
    if pcm.len() < 512 {
        bail!("Recording is too short");
    }
    Ok(pcm)
}

#[cfg(windows)]
fn drain_buffers(
    handle: windows::Win32::Media::Audio::HWAVEIN,
    headers: &mut [windows::Win32::Media::Audio::WAVEHDR],
    chunks: &[Vec<u8>],
    header_size: u32,
    pcm: &mut Vec<u8>,
    peaks: &parking_lot::Mutex<Vec<f32>>,
    finishing: bool,
) {
    use windows::Win32::Media::Audio::{waveInAddBuffer, WHDR_DONE};
    for (index, header) in headers.iter_mut().enumerate() {
        let flags = header.dwFlags;
        if flags & WHDR_DONE == 0 {
            continue;
        }
        let recorded = header.dwBytesRecorded as usize;
        if recorded > 0 {
            let end = recorded.min(chunks[index].len());
            pcm.extend_from_slice(&chunks[index][..end]);
            push_peak(peaks, &chunks[index][..end]);
        }
        if !finishing {
            header.dwFlags = 0;
            header.dwBytesRecorded = 0;
            let _ = unsafe { waveInAddBuffer(handle, header, header_size) };
        }
    }
}

#[cfg(windows)]
fn push_peak(peaks: &parking_lot::Mutex<Vec<f32>>, pcm: &[u8]) {
    let mut peak = 0i16;
    for sample in pcm.chunks_exact(2) {
        let value = i16::from_le_bytes([sample[0], sample[1]]).saturating_abs();
        if value > peak {
            peak = value;
        }
    }
    let level = (peak as f32 / 32768.0).clamp(0.0, 1.0);
    let mut peaks = peaks.lock();
    peaks.push(level);
    if peaks.len() > 80 {
        let extra = peaks.len() - 80;
        peaks.drain(0..extra);
    }
}

#[cfg(windows)]
fn cleanup_wave_in(
    handle: windows::Win32::Media::Audio::HWAVEIN,
    headers: &mut [windows::Win32::Media::Audio::WAVEHDR],
    header_size: u32,
    event: windows::Win32::Foundation::HANDLE,
) {
    use windows::Win32::Foundation::CloseHandle;
    use windows::Win32::Media::Audio::{waveInClose, waveInReset, waveInUnprepareHeader};
    let _ = unsafe { waveInReset(handle) };
    for header in headers {
        let _ = unsafe { waveInUnprepareHeader(handle, header, header_size) };
    }
    let _ = unsafe { waveInClose(handle) };
    let _ = unsafe { CloseHandle(event) };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wav_header_wraps_pcm() {
        let pcm = [0u8, 1, 2, 3];
        let wav = wav_bytes(&pcm, 16_000);
        assert_eq!(&wav[0..4], b"RIFF");
        assert_eq!(&wav[8..12], b"WAVE");
        assert_eq!(wav.len(), 48);
        assert_eq!(&wav[44..], &pcm);
    }
}
