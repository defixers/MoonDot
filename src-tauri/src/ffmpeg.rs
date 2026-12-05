//! Optional FFmpeg fallback for formats the built-in decoder cannot handle.
//!
//! FFmpeg is not bundled with MoonDot: it is a large, separately licensed
//! dependency. The audio thread only needs a `ffmpeg.exe` it can find, and the
//! user can drop one next to the app, add it to PATH, or point
//! `MOONDOT_FFMPEG` at it. The subprocess streams little-endian f32 PCM, so the
//! rest of the playback graph does not need any FFmpeg bindings.

use std::io::{self, BufReader, Read};
use std::num::{NonZeroU16, NonZeroU32};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdout, Command, Stdio};
use std::sync::{Arc, OnceLock};
use std::time::Duration;

use rodio::source::SeekError;
use rodio::{ChannelCount, Sample, SampleRate, Source};

const SAMPLE_RATE: u32 = 48_000;
const CHANNELS: u16 = 2;
const READ_CHUNK: usize = 16 * 1024;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static RESOLVED: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Locate an FFmpeg executable without touching the network.
///
/// Search order: `MOONDOT_FFMPEG`, next to the current executable, then PATH.
pub fn resolve() -> Option<PathBuf> {
    RESOLVED.get_or_init(resolve_uncached).clone()
}

fn resolve_uncached() -> Option<PathBuf> {
    if let Some(raw) = std::env::var_os("MOONDOT_FFMPEG") {
        let candidate = PathBuf::from(raw);
        if candidate.is_file() {
            return Some(candidate);
        }
        let nested = candidate.join("ffmpeg.exe");
        if nested.is_file() {
            return Some(nested);
        }
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            for candidate in [dir.join("ffmpeg.exe"), dir.join("ffmpeg").join("ffmpeg.exe")] {
                if candidate.is_file() {
                    return Some(candidate);
                }
            }
        }
    }

    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join("ffmpeg.exe"))
        .find(|candidate| candidate.is_file())
}

/// Read the duration from FFmpeg's banner without decoding the file.
///
/// This is a fallback for containers that `lofty` cannot parse (WMA, for
/// example). It costs one short process launch per file, so it is only called
/// when the normal metadata path returned no duration.
pub fn probe_duration(path: &Path) -> Option<f64> {
    let exe = resolve()?;
    let mut command = Command::new(exe);
    command
        .arg("-hide_banner")
        .arg("-nostdin")
        .arg("-i")
        .arg(path)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped());

    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(CREATE_NO_WINDOW);
    }

    let output = command.output().ok()?;
    let text = String::from_utf8_lossy(&output.stderr);
    let line = text
        .lines()
        .find(|line| line.trim_start().starts_with("Duration:"))?;
    parse_duration(line)
}

fn parse_duration(line: &str) -> Option<f64> {
    let value = line.split("Duration:").nth(1)?.split(',').next()?.trim();
    let parts: Vec<&str> = value.split(':').collect();
    if parts.len() != 3 {
        return None;
    }
    let hours: f64 = parts[0].parse().ok()?;
    let minutes: f64 = parts[1].parse().ok()?;
    let seconds: f64 = parts[2].parse().ok()?;
    Some(hours * 3600.0 + minutes * 60.0 + seconds)
}

/// A blocked, streaming PCM source fed by `ffmpeg -f f32le`.
pub struct FfmpegSource {
    exe: PathBuf,
    path: PathBuf,
    start: Duration,
    total: Option<Duration>,
    child: Option<Child>,
    reader: Option<BufReader<ChildStdout>>,
    pending: Vec<u8>,
    samples: Vec<f32>,
    cursor: usize,
    ended: bool,
}

impl FfmpegSource {
    pub fn new(
        exe: PathBuf,
        path: &Path,
        start: Duration,
        duration_hint: f64,
    ) -> Result<Self, String> {
        let total = (duration_hint.is_finite() && duration_hint > 0.0)
            .then(|| Duration::from_secs_f64(duration_hint));
        let start = total.map(|total| start.min(total)).unwrap_or(start);
        let mut source = Self {
            exe,
            path: path.to_path_buf(),
            start,
            total,
            child: None,
            reader: None,
            pending: Vec::new(),
            samples: Vec::new(),
            cursor: 0,
            ended: false,
        };
        source.spawn()?;
        source.fill()?;
        if source.samples.is_empty() && source.ended {
            return Err(source.failure_message());
        }
        Ok(source)
    }

    fn spawn(&mut self) -> Result<(), String> {
        let mut command = Command::new(&self.exe);
        command
            .arg("-hide_banner")
            .arg("-loglevel")
            .arg("error")
            .arg("-nostdin")
            .arg("-ss")
            .arg(format!("{:.3}", self.start.as_secs_f64()))
            .arg("-i")
            .arg(&self.path)
            .arg("-vn")
            .arg("-sn")
            .arg("-dn")
            .arg("-f")
            .arg("f32le")
            .arg("-acodec")
            .arg("pcm_f32le")
            .arg("-ac")
            .arg(CHANNELS.to_string())
            .arg("-ar")
            .arg(SAMPLE_RATE.to_string())
            .arg("pipe:1")
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());

        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(CREATE_NO_WINDOW);
        }

        let mut child = command
            .spawn()
            .map_err(|error| format!("无法启动 FFmpeg：{error}"))?;
        let stdout = child
            .stdout
            .take()
            .ok_or_else(|| "无法读取 FFmpeg 输出".to_string())?;
        self.reader = Some(BufReader::new(stdout));
        self.child = Some(child);
        Ok(())
    }

    fn fill(&mut self) -> Result<(), String> {
        if self.ended {
            return Ok(());
        }
        let Some(reader) = self.reader.as_mut() else {
            return Ok(());
        };
        let mut buffer = [0u8; READ_CHUNK];
        loop {
            let read = reader
                .read(&mut buffer)
                .map_err(|error| format!("读取 FFmpeg 音频流失败：{error}"))?;
            if read == 0 {
                self.ended = true;
                return Ok(());
            }
            self.pending.extend_from_slice(&buffer[..read]);
            let complete = self.pending.len() / 4 * 4;
            if complete == 0 {
                continue;
            }
            self.samples.reserve(complete / 4);
            for chunk in self.pending[..complete].chunks_exact(4) {
                self.samples
                    .push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
            }
            self.pending.drain(..complete);
            if !self.samples.is_empty() {
                return Ok(());
            }
        }
    }

    fn failure_message(&mut self) -> String {
        let mut message = String::from("FFmpeg 无法解码该音频");
        if let Some(child) = self.child.as_mut() {
            if let Some(mut stderr) = child.stderr.take() {
                let mut text = String::new();
                let _ = stderr.read_to_string(&mut text);
                if let Some(last) = text.lines().map(str::trim).filter(|line| !line.is_empty()).last() {
                    message.push_str("：");
                    message.push_str(last);
                }
            }
            let _ = child.wait();
        }
        message
    }

    fn stop_child(&mut self) {
        self.reader = None;
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn seek_error(message: String) -> SeekError {
        SeekError::Other(Arc::new(io::Error::other(message)))
    }
}

impl Iterator for FfmpegSource {
    type Item = Sample;

    fn next(&mut self) -> Option<Self::Item> {
        if self.cursor >= self.samples.len() {
            self.samples.clear();
            self.cursor = 0;
            if self.ended {
                return None;
            }
            if self.fill().is_err() {
                return None;
            }
        }
        let sample = *self.samples.get(self.cursor)?;
        self.cursor += 1;
        Some(sample)
    }
}

impl Source for FfmpegSource {
    fn current_span_len(&self) -> Option<usize> {
        None
    }

    fn channels(&self) -> ChannelCount {
        NonZeroU16::new(CHANNELS).expect("stereo is non-zero")
    }

    fn sample_rate(&self) -> SampleRate {
        NonZeroU32::new(SAMPLE_RATE).expect("sample rate is non-zero")
    }

    fn total_duration(&self) -> Option<Duration> {
        self.total
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        let target = self
            .total
            .map(|total| position.min(total))
            .unwrap_or(position);
        self.stop_child();
        self.start = target;
        self.pending.clear();
        self.samples.clear();
        self.cursor = 0;
        self.ended = false;
        self.spawn().map_err(Self::seek_error)?;
        self.fill().map_err(Self::seek_error)?;
        Ok(())
    }
}

impl Drop for FfmpegSource {
    fn drop(&mut self) {
        self.stop_child();
    }
}

#[cfg(test)]
mod tests {
    use super::parse_duration;

    #[test]
    fn parses_hms_duration() {
        assert_eq!(
            parse_duration("  Duration: 01:02:03.50, start: 0.000000, bitrate: 128 kb/s"),
            Some(3723.5)
        );
    }

    #[test]
    fn rejects_unknown_duration() {
        assert_eq!(parse_duration("  Duration: N/A, bitrate: N/A"), None);
    }
}
