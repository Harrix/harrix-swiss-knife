//! Screen recorder and video export on top of `ffmpeg.exe`.

use std::collections::{HashSet, VecDeque};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::Arc;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use crate::images::optimize::{run_ffmpeg, temp_folder};

/// Time in which a bad audio device makes ffmpeg exit.
const START_CHECK: Duration = Duration::from_millis(600);
/// Time for ffmpeg to finish the file after `q`.
const STOP_LIMIT: Duration = Duration::from_secs(20);
const LOG_LINES: usize = 30;
const NO_SYSTEM_AUDIO: &str = "System audio needs ffmpeg with WASAPI";

type Log = Arc<Mutex<VecDeque<String>>>;

/// One running recording. Dropping it stops ffmpeg and deletes the file.
pub(super) struct Recorder {
    child: Child,
    output: PathBuf,
    log: Log,
    saved: bool,
}

impl Drop for Recorder {
    fn drop(&mut self) {
        if !self.saved {
            self.kill();
            let _ = std::fs::remove_file(&self.output);
        }
    }
}

impl Recorder {
    /// Whether ffmpeg stopped on its own.
    pub(super) fn ended(&mut self) -> bool {
        !matches!(self.child.try_wait(), Ok(None))
    }

    /// Finish the file. Blocks until ffmpeg exits.
    pub(super) fn stop(mut self) -> Result<PathBuf, String> {
        if let Some(mut stdin) = self.child.stdin.take() {
            let _ = stdin.write_all(b"q\n");
            let _ = stdin.flush();
        }
        let started = Instant::now();
        while !self.ended() {
            if started.elapsed() > STOP_LIMIT {
                self.kill();
                break;
            }
            std::thread::sleep(Duration::from_millis(30));
        }
        let size = self.output.metadata().map_or(0, |meta| meta.len());
        if size > 0 {
            self.saved = true;
            Ok(self.output.clone())
        } else {
            Err(self.error("Recording failed"))
        }
    }

    fn kill(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }

    fn error(&self, fallback: &str) -> String {
        let log: Vec<String> = self.log.lock().iter().cloned().collect();
        let text = crate::images::optimize::short_tool_error(&log.join("\n"));
        if text.is_empty() {
            fallback.into()
        } else {
            text
        }
    }
}

/// Start recording `region` (left, top, width, height). Returns a warning about audio.
///
/// Blocks for the start check, so call it from a background thread.
pub(super) fn start(
    root: &Path,
    region: (i32, i32, i32, i32),
    audio: &str,
    microphone: Option<&str>,
) -> Result<(Recorder, String), String> {
    let ffmpeg = root.join("ffmpeg.exe");
    if !ffmpeg.is_file() {
        return Err(format!("ffmpeg.exe not found in {}", root.display()));
    }
    let videos = root.join("temp").join("videos");
    std::fs::create_dir_all(&videos).map_err(|err| err.to_string())?;
    let output = next_dated_path(&videos, ".mp4");
    let (inputs, warning) = audio_inputs(&ffmpeg, audio, microphone);
    let with_audio = !inputs.is_empty();
    match spawn(&ffmpeg, region, &inputs, &output) {
        Ok(recorder) => Ok((recorder, warning)),
        Err(err) if with_audio => {
            let recorder = spawn(&ffmpeg, region, &[], &output)?;
            let reason = err.lines().last().unwrap_or_default().trim().to_string();
            Ok((
                recorder,
                format!("Audio failed ({reason}); recording video only"),
            ))
        }
        Err(err) => Err(err),
    }
}

fn spawn(
    ffmpeg: &Path,
    region: (i32, i32, i32, i32),
    inputs: &[AudioInput],
    output: &Path,
) -> Result<Recorder, String> {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(record_args(region, inputs, output))
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    hide_console(&mut cmd);
    let mut child = cmd.spawn().map_err(|err| err.to_string())?;
    let log = Log::default();
    if let Some(stderr) = child.stderr.take() {
        let log = Arc::clone(&log);
        std::thread::spawn(move || keep_log(stderr, &log));
    }
    let mut recorder = Recorder {
        child,
        output: output.to_path_buf(),
        log,
        saved: false,
    };
    let started = Instant::now();
    while started.elapsed() < START_CHECK {
        if recorder.ended() {
            // Let the reader take the last lines.
            std::thread::sleep(Duration::from_millis(50));
            return Err(recorder.error("ffmpeg exited at once"));
        }
        std::thread::sleep(Duration::from_millis(30));
    }
    Ok(recorder)
}

/// Read the ffmpeg log to its end and keep the last lines. Progress lines end with `\r`.
fn keep_log(mut stream: impl Read, log: &Log) {
    let mut line = Vec::new();
    let mut buffer = [0_u8; 4096];
    while let Ok(count @ 1..) = stream.read(&mut buffer) {
        for byte in &buffer[..count] {
            if !matches!(byte, b'\r' | b'\n') {
                line.push(*byte);
                continue;
            }
            let text = String::from_utf8_lossy(&line).trim().to_string();
            line.clear();
            if text.is_empty() || text.starts_with("frame=") {
                continue;
            }
            let mut log = log.lock();
            log.push_back(text);
            if log.len() > LOG_LINES {
                log.pop_front();
            }
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum AudioInput {
    Microphone(String),
    System,
}

impl AudioInput {
    fn args(&self) -> Vec<String> {
        match self {
            Self::Microphone(name) => strings(&["-f", "dshow", "-i", &format!("audio={name}")]),
            Self::System => strings(&["-f", "wasapi", "-loopback", "1", "-i", "default"]),
        }
    }
}

fn record_args(region: (i32, i32, i32, i32), inputs: &[AudioInput], output: &Path) -> Vec<String> {
    let (x, y, w, h) = even_region(region);
    let mut args = strings(&[
        "-hide_banner",
        "-y",
        "-f",
        "gdigrab",
        "-framerate",
        "30",
        "-offset_x",
        &x.to_string(),
        "-offset_y",
        &y.to_string(),
        "-video_size",
        &format!("{w}x{h}"),
        "-i",
        "desktop",
    ]);
    args.extend(inputs.iter().flat_map(AudioInput::args));
    args.extend(strings(&[
        "-c:v",
        "libx264",
        "-preset",
        "ultrafast",
        "-g",
        "30",
        "-keyint_min",
        "30",
        "-sc_threshold",
        "0",
        "-pix_fmt",
        "yuv420p",
    ]));
    match inputs.len() {
        0 => {}
        1 => args.extend(strings(&["-c:a", "aac", "-b:a", "128k"])),
        _ => args.extend(strings(&[
            "-filter_complex",
            "[1:a][2:a]amix=inputs=2:duration=longest[aout]",
            "-map",
            "0:v",
            "-map",
            "[aout]",
            "-c:a",
            "aac",
            "-b:a",
            "160k",
        ])),
    }
    args.push(output.to_string_lossy().into_owned());
    args
}

/// Audio sources for `mode` and a warning about the ones that are missing.
fn audio_inputs(ffmpeg: &Path, mode: &str, microphone: Option<&str>) -> (Vec<AudioInput>, String) {
    let wants_mic = matches!(mode, "mic" | "mic_and_system");
    let wants_system = matches!(mode, "system" | "mic_and_system");
    let mic = wants_mic
        .then(|| choose_microphone(&audio_devices(ffmpeg), microphone))
        .flatten();
    let system = wants_system && wasapi_available(ffmpeg);
    let warning = match (wants_mic, wants_system) {
        (true, true) => match (mic.is_some(), system) {
            (true, true) => String::new(),
            (true, false) => format!("{NO_SYSTEM_AUDIO}; recording microphone only"),
            (false, true) => "Microphone not found; using system audio only".into(),
            (false, false) => format!("{NO_SYSTEM_AUDIO}; recording video only"),
        },
        (true, false) if mic.is_none() => "Microphone not found; recording video only".into(),
        (false, true) if !system => format!("{NO_SYSTEM_AUDIO}; recording video only"),
        _ => String::new(),
    };
    let mut inputs: Vec<AudioInput> = mic.map(AudioInput::Microphone).into_iter().collect();
    if system {
        inputs.push(AudioInput::System);
    }
    (inputs, warning)
}

/// Device whose name matches the chosen microphone, or the first one.
///
/// `waveIn` cuts device names to 31 characters.
fn choose_microphone(devices: &[String], wanted: Option<&str>) -> Option<String> {
    wanted
        .filter(|name| !name.is_empty())
        .and_then(|name| devices.iter().find(|device| device.starts_with(name)))
        .or_else(|| devices.first())
        .cloned()
}

fn audio_devices(ffmpeg: &Path) -> Vec<String> {
    let args = [
        "-hide_banner",
        "-list_devices",
        "true",
        "-f",
        "dshow",
        "-i",
        "dummy",
    ];
    parse_audio_devices(&tool_log(ffmpeg, &args))
}

fn parse_audio_devices(log: &str) -> Vec<String> {
    log.lines()
        .filter_map(|line| line.trim_end().strip_suffix("(audio)"))
        .filter_map(|line| {
            let name = line.trim_end().strip_suffix('"')?;
            Some(name.split_once('"')?.1.to_string())
        })
        .collect()
}

fn wasapi_available(ffmpeg: &Path) -> bool {
    let log = tool_log(ffmpeg, &["-hide_banner", "-h", "demuxer=wasapi"]);
    !log.contains("Unknown format") && log.to_ascii_lowercase().contains("wasapi")
}

/// Everything a short ffmpeg command prints.
fn tool_log(ffmpeg: &Path, args: &[&str]) -> String {
    let mut cmd = Command::new(ffmpeg);
    cmd.args(args).stdin(Stdio::null());
    hide_console(&mut cmd);
    let Ok(output) = cmd.output() else {
        return String::new();
    };
    format!(
        "{}{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    )
}

/// H.264 with 4:2:0 color needs even sides.
fn even_region(region: (i32, i32, i32, i32)) -> (i32, i32, i32, i32) {
    let (x, y, w, h) = region;
    (x, y, (w - (w % 2)).max(2), (h - (h % 2)).max(2))
}

fn next_dated_path(folder: &Path, extension: &str) -> PathBuf {
    let prefix = format!("{}_", crate::soft_calendar::CivilDate::today().format());
    let used: HashSet<u32> = std::fs::read_dir(folder)
        .into_iter()
        .flatten()
        .flatten()
        .filter_map(|entry| {
            let path = entry.path();
            let index = path.file_stem()?.to_str()?.strip_prefix(&prefix)?;
            index.parse().ok()
        })
        .collect();
    let index = (1..).find(|index| !used.contains(index)).unwrap_or(1);
    folder.join(format!("{prefix}{index:02}{extension}"))
}

/// Length and picture size of a video.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct VideoInfo {
    pub duration_ms: u64,
    pub width: u32,
    pub height: u32,
    pub audio: bool,
}

pub(super) fn probe(ffmpeg: &Path, video: &Path) -> Option<VideoInfo> {
    let path = video.to_string_lossy();
    parse_info(&tool_log(ffmpeg, &["-hide_banner", "-i", &path]))
}

fn parse_info(log: &str) -> Option<VideoInfo> {
    let clock = log.split_once("Duration: ")?.1.split(',').next()?;
    let mut seconds = 0.;
    for part in clock.trim().split(':') {
        seconds = seconds * 60. + part.parse::<f64>().ok()?;
    }
    let stream = log.lines().find(|line| line.contains("Video:"))?;
    let (width, height) = stream
        .split([' ', ','])
        .filter_map(|word| word.split_once('x'))
        .find_map(|(w, h)| Some((w.parse::<u32>().ok()?, h.parse::<u32>().ok()?)))
        .filter(|(w, h)| *w > 1 && *h > 1)?;
    Some(VideoInfo {
        duration_ms: (seconds * 1000.).round() as u64,
        width,
        height,
        audio: log.lines().any(|line| line.contains("Audio:")),
    })
}

/// Start decoding raw BGRA frames of `size` to stdout.
pub(super) fn spawn_frames(
    ffmpeg: &Path,
    video: &Path,
    start_ms: u64,
    length: FrameSpan,
    size: (u32, u32),
) -> std::io::Result<Child> {
    let mut args = strings(&["-hide_banner", "-loglevel", "error", "-ss"]);
    args.push(seconds(start_ms));
    if let FrameSpan::Until(end_ms) = length {
        args.extend(["-t".into(), seconds(end_ms.saturating_sub(start_ms))]);
    }
    args.extend(["-i".into(), video.to_string_lossy().into_owned()]);
    let scale = format!("scale={}:{}", size.0, size.1);
    match length {
        FrameSpan::One => args.extend(strings(&["-frames:v", "1", "-vf", &scale])),
        FrameSpan::Until(_) => args.extend(strings(&["-vf", &format!("fps=30,{scale}")])),
    }
    args.extend(strings(&[
        "-an", "-f", "rawvideo", "-pix_fmt", "bgra", "pipe:1",
    ]));
    let mut cmd = Command::new(ffmpeg);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    hide_console(&mut cmd);
    cmd.spawn()
}

#[derive(Clone, Copy)]
pub(super) enum FrameSpan {
    One,
    /// Up to this position in milliseconds.
    Until(u64),
}

/// Picture at `position_ms`, or the last one before it at the very end of the file.
pub(super) fn grab_frame(
    ffmpeg: &Path,
    video: &Path,
    position_ms: u64,
    size: (u32, u32),
) -> Option<Vec<u8>> {
    [0, 50, 150, 400].into_iter().find_map(|back| {
        let start = position_ms.saturating_sub(back);
        let mut child = spawn_frames(ffmpeg, video, start, FrameSpan::One, size).ok()?;
        let mut bytes = Vec::new();
        let read = child
            .stdout
            .take()
            .and_then(|mut out| out.read_to_end(&mut bytes).ok());
        let _ = child.wait();
        read.filter(|_| bytes.len() == frame_bytes(size))?;
        Some(bytes)
    })
}

pub(super) const fn frame_bytes(size: (u32, u32)) -> usize {
    size.0 as usize * size.1 as usize * 4
}

/// Save the sound of `video` as WAV for playback.
pub(super) fn extract_audio(ffmpeg: &Path, video: &Path, wav: &Path) -> Result<(), String> {
    let mut args = vec![ffmpeg.to_string_lossy().into_owned()];
    args.extend(strings(&["-hide_banner", "-y", "-i"]));
    args.push(video.to_string_lossy().into_owned());
    args.extend(strings(&["-vn", "-c:a", "pcm_s16le"]));
    args.push(wav.to_string_lossy().into_owned());
    run_ffmpeg(&args)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ExportFormat {
    Mp4,
    Gif,
    Avif,
    AvifOptimized,
}

impl ExportFormat {
    pub(super) const ALL: [Self; 4] = [Self::Mp4, Self::Gif, Self::Avif, Self::AvifOptimized];

    pub(super) const fn label(self) -> &'static str {
        match self {
            Self::Mp4 => "MP4",
            Self::Gif => "GIF",
            Self::Avif => "AVIF",
            Self::AvifOptimized => "AVIF optimized",
        }
    }

    pub(super) const fn extension(self) -> &'static str {
        match self {
            Self::Mp4 => "mp4",
            Self::Gif => "gif",
            Self::Avif | Self::AvifOptimized => "avif",
        }
    }

    pub(super) const fn filter(self) -> (&'static str, &'static str) {
        match self {
            Self::Mp4 => ("MP4 video (*.mp4)", "*.mp4"),
            Self::Gif => ("GIF animation (*.gif)", "*.gif"),
            Self::Avif => ("AVIF animation (*.avif)", "*.avif"),
            Self::AvifOptimized => ("AVIF optimized (*.avif)", "*.avif"),
        }
    }
}

/// Part of a recording to save.
pub(super) struct Export {
    pub source: PathBuf,
    pub destination: PathBuf,
    pub format: ExportFormat,
    pub start_ms: u64,
    pub end_ms: u64,
    pub remove_audio: bool,
}

/// Write the kept range. Blocks until ffmpeg is done.
pub(super) fn export(root: &Path, job: &Export) -> Result<(), String> {
    if job.end_ms <= job.start_ms {
        return Err("Nothing to export: the kept range is empty".into());
    }
    if job.source == job.destination {
        return Err("Choose another file name: the recording cannot replace itself".into());
    }
    let ffmpeg = root.join("ffmpeg.exe").to_string_lossy().into_owned();
    let command = |format, remove_audio, target: &Path| {
        let mut args = vec![ffmpeg.clone()];
        args.extend(export_args(job, format, remove_audio, target));
        args
    };
    if job.format != ExportFormat::AvifOptimized {
        run_ffmpeg(&command(job.format, job.remove_audio, &job.destination))?;
    } else {
        let folder = temp_folder("hsk_record");
        std::fs::create_dir_all(&folder).map_err(|err| err.to_string())?;
        let clip = folder.join("clip.mp4");
        let result = run_ffmpeg(&command(ExportFormat::Mp4, true, &clip)).and_then(|()| {
            harrix_rslib::img::optimize_image_with_tools(&clip, &job.destination, root, false, None)
                .map(|_| ())
                .map_err(|err| err.to_string())
        });
        let _ = std::fs::remove_dir_all(&folder);
        result?;
    }
    let size = job.destination.metadata().map_or(0, |meta| meta.len());
    if size == 0 {
        return Err("Unknown export error".into());
    }
    Ok(())
}

fn export_args(job: &Export, format: ExportFormat, remove_audio: bool, to: &Path) -> Vec<String> {
    const EVEN: &str = "scale=trunc(iw/2)*2:trunc(ih/2)*2";
    let mut args = strings(&["-hide_banner", "-y", "-ss"]);
    args.push(seconds(job.start_ms));
    args.push("-t".into());
    args.push(seconds(job.end_ms - job.start_ms));
    args.push("-i".into());
    args.push(job.source.to_string_lossy().into_owned());
    match format {
        ExportFormat::Mp4 => {
            args.extend(strings(&[
                "-c:v", "libx264", "-preset", "fast", "-crf", "23", "-pix_fmt", "yuv420p",
            ]));
            args.extend(if remove_audio {
                strings(&["-an"])
            } else {
                strings(&["-c:a", "aac", "-b:a", "128k"])
            });
        }
        ExportFormat::Gif => args.extend(strings(&[
            "-an",
            "-vf",
            &format!(
                "fps=12,{EVEN}:flags=lanczos,split[s0][s1];[s0]palettegen=stats_mode=diff[p];\
                 [s1][p]paletteuse=dither=bayer:bayer_scale=5"
            ),
        ])),
        ExportFormat::Avif | ExportFormat::AvifOptimized => args.extend(strings(&[
            "-an",
            "-vf",
            &format!("fps=12,{EVEN}"),
            "-c:v",
            "libaom-av1",
            "-crf",
            "32",
            "-cpu-used",
            "6",
            "-pix_fmt",
            "yuv420p",
        ])),
    }
    args.push(to.to_string_lossy().into_owned());
    args
}

fn seconds(ms: u64) -> String {
    format!("{}.{:03}", ms / 1000, ms % 1000)
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(ToString::to_string).collect()
}

#[cfg(windows)]
fn hide_console(cmd: &mut Command) {
    use std::os::windows::process::CommandExt;
    cmd.creation_flags(0x0800_0000);
}

#[cfg(not(windows))]
fn hide_console(_cmd: &mut Command) {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn region_sides_become_even() {
        assert_eq!(even_region((0, 0, 101, 81)), (0, 0, 100, 80));
        assert_eq!(even_region((5, 6, 1, 1)), (5, 6, 2, 2));
    }

    #[test]
    fn audio_devices_come_from_the_dshow_list() {
        let log = "[in#0 @ 1] \"USB WebCam\" (video)\n\
                   [in#0 @ 1]   Alternative name \"@device_pnp\"\n\
                   [in#0 @ 1] \"OBS Virtual Camera\" (none)\n\
                   [in#0 @ 1] \"Microphone (HyperX Quadcast)\" (audio)\n\
                   [in#0 @ 1] \"Headset Microphone (Oculus Virtual Audio Device)\" (audio)\n";
        let devices = parse_audio_devices(log);
        assert_eq!(devices.len(), 2);
        assert_eq!(devices[0], "Microphone (HyperX Quadcast)");
        let short = Some("Headset Microphone (Oculus Virt");
        assert_eq!(
            choose_microphone(&devices, short).as_ref(),
            Some(&devices[1])
        );
        assert_eq!(
            choose_microphone(&devices, Some("Gone")).as_ref(),
            Some(&devices[0])
        );
        assert_eq!(choose_microphone(&[], None), None);
    }

    #[test]
    fn info_has_duration_size_and_audio() {
        let log = "  Duration: 00:01:02.50, start: 0.000000, bitrate: 90 kb/s\n\
            Stream #0:0[0x1](und): Video: h264 (High) (avc1 / 0x31637661), yuv420p(progressive), 640x360, 30 fps\n\
            Stream #0:1[0x2](und): Audio: aac (LC), 48000 Hz\n";
        let expected = VideoInfo {
            duration_ms: 62_500,
            width: 640,
            height: 360,
            audio: true,
        };
        assert_eq!(parse_info(log), Some(expected));
        assert_eq!(parse_info("no such file"), None);
    }

    #[test]
    fn two_sources_are_mixed() {
        let inputs = [AudioInput::Microphone("Mic".into()), AudioInput::System];
        let args = record_args((0, 0, 100, 100), &inputs, Path::new("a.mp4"));
        assert!(args.iter().any(|arg| arg.contains("amix")));
        let silent = record_args((0, 0, 100, 100), &[], Path::new("a.mp4"));
        assert!(!silent.iter().any(|arg| arg == "-c:a"));
    }

    #[test]
    fn export_keeps_the_trimmed_range() {
        let job = Export {
            source: "a.mp4".into(),
            destination: "b.mp4".into(),
            format: ExportFormat::Mp4,
            start_ms: 1_250,
            end_ms: 3_000,
            remove_audio: true,
        };
        let args = export_args(&job, job.format, true, &job.destination);
        assert_eq!(args[3], "1.250");
        assert_eq!(args[5], "1.750");
        assert!(args.contains(&"-an".to_string()));
    }
}
