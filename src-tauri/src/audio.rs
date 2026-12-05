//! Thin command boundary around a dedicated native audio thread.
//!
//! The UI never touches the audio graph directly. It sends commands through a
//! channel and polls a lock-free-ish snapshot; this keeps WebView IPC cheap and
//! isolates every rodio / cpal type inside one thread.

use std::fs::File;
use std::path::Path;
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use rodio::source::SeekError;
use rodio::{Decoder, DeviceSinkBuilder, MixerDeviceSink, Player, Source};
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::ffmpeg;

const DEFAULT_VOLUME: f32 = 0.7;
const TICK: Duration = Duration::from_millis(100);
const END_GRACE: Duration = Duration::from_millis(300);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioSnapshot {
    pub path: Option<String>,
    pub playing: bool,
    pub ended: bool,
    pub position: f64,
    pub duration: f64,
    pub volume: f32,
    pub error: Option<String>,
}

impl Default for AudioSnapshot {
    fn default() -> Self {
        Self {
            path: None,
            playing: false,
            ended: false,
            position: 0.0,
            duration: 0.0,
            volume: DEFAULT_VOLUME,
            error: None,
        }
    }
}

enum AudioCommand {
    Load {
        path: String,
        duration_hint: f64,
        start: f64,
        segment: Option<f64>,
        reply: Sender<Result<AudioSnapshot, String>>,
    },
    Play,
    Pause,
    Seek {
        position: f64,
        reply: Sender<Result<(), String>>,
    },
    SetVolume(f32),
    Stop,
}

#[derive(Clone)]
pub struct AudioState {
    tx: Sender<AudioCommand>,
    snapshot: Arc<Mutex<AudioSnapshot>>,
}

impl AudioState {
    pub fn new(app: AppHandle) -> Self {
        let (tx, rx) = mpsc::channel();
        let snapshot = Arc::new(Mutex::new(AudioSnapshot::default()));
        let thread_snapshot = snapshot.clone();
        thread::Builder::new()
            .name("moondot-audio".to_string())
            .spawn(move || audio_loop(rx, thread_snapshot, app))
            .expect("failed to spawn audio thread");
        Self { tx, snapshot }
    }

    fn send(&self, command: AudioCommand) -> Result<(), String> {
        self.tx
            .send(command)
            .map_err(|_| "音频引擎不可用".to_string())
    }

    pub fn load(
        &self,
        path: String,
        duration_hint: f64,
        start: f64,
        segment: Option<f64>,
    ) -> Result<AudioSnapshot, String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(AudioCommand::Load {
            path,
            duration_hint,
            start,
            segment,
            reply: reply_tx,
        })?;
        reply_rx
            .recv_timeout(Duration::from_secs(15))
            .map_err(|_| "音频引擎响应超时".to_string())?
    }

    pub fn play(&self) -> Result<(), String> {
        self.send(AudioCommand::Play)
    }

    pub fn pause(&self) -> Result<(), String> {
        self.send(AudioCommand::Pause)
    }

    pub fn seek(&self, position: f64) -> Result<(), String> {
        let (reply_tx, reply_rx) = mpsc::channel();
        self.send(AudioCommand::Seek {
            position,
            reply: reply_tx,
        })?;
        reply_rx
            .recv_timeout(Duration::from_secs(5))
            .map_err(|_| "跳转响应超时".to_string())?
    }

    pub fn set_volume(&self, volume: f32) -> Result<(), String> {
        self.send(AudioCommand::SetVolume(volume))
    }

    pub fn stop(&self) -> Result<(), String> {
        self.send(AudioCommand::Stop)
    }

    pub fn snapshot(&self) -> AudioSnapshot {
        self.snapshot.lock().unwrap().clone()
    }
}

fn fail(snapshot: &Arc<Mutex<AudioSnapshot>>, path: &str, message: &str) {
    let mut state = snapshot.lock().unwrap();
    state.path = Some(path.to_string());
    state.playing = false;
    state.ended = false;
    state.position = 0.0;
    state.duration = 0.0;
    state.error = Some(message.to_string());
}

struct LoadedSource {
    source: Box<dyn Source + Send>,
    duration: f64,
}

/// Plays one time range of a longer source: used for CUE virtual tracks.
struct SegmentSource<S> {
    inner: S,
    start: Duration,
    duration: Option<Duration>,
    skip: u64,
    played: u64,
    total_samples: Option<u64>,
}

impl<S: Source<Item = f32>> SegmentSource<S> {
    fn new(inner: S, start: Duration, duration: Option<Duration>, skip: Duration) -> Self {
        let rate = inner.sample_rate().get() as f64;
        let channels = inner.channels().get() as f64;
        let to_samples = |value: Duration| (value.as_secs_f64() * rate * channels).round() as u64;
        Self {
            skip: to_samples(skip),
            total_samples: duration.map(to_samples),
            inner,
            start,
            duration,
            played: 0,
        }
    }
}

impl<S: Source<Item = f32>> Iterator for SegmentSource<S> {
    type Item = f32;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if self.skip > 0 {
                self.skip -= 1;
                self.inner.next()?;
                continue;
            }
            if let Some(total) = self.total_samples {
                if self.played >= total {
                    return None;
                }
            }
            let sample = self.inner.next()?;
            self.played += 1;
            return Some(sample);
        }
    }
}

impl<S: Source<Item = f32>> Source for SegmentSource<S> {
    fn current_span_len(&self) -> Option<usize> {
        self.inner.current_span_len()
    }

    fn channels(&self) -> rodio::ChannelCount {
        self.inner.channels()
    }

    fn sample_rate(&self) -> rodio::SampleRate {
        self.inner.sample_rate()
    }

    fn total_duration(&self) -> Option<Duration> {
        self.duration
            .or_else(|| self.inner.total_duration().map(|total| total.saturating_sub(self.start)))
    }

    fn try_seek(&mut self, position: Duration) -> Result<(), SeekError> {
        let position = self.duration.map(|total| position.min(total)).unwrap_or(position);
        self.inner
            .try_seek(self.start.saturating_add(position))?;
        self.skip = 0;
        self.played = 0;
        Ok(())
    }
}

/// Prefer the built-in Symphonia decoder. Fall back to an external FFmpeg
/// process for containers/codecs it does not support (WMA, APE, DSD, ...).
fn open_source(
    path: &str,
    duration_hint: f64,
    start: f64,
    segment: Option<f64>,
) -> Result<LoadedSource, String> {
    let start = Duration::from_secs_f64(start.max(0.0));
    let segment = segment
        .filter(|duration| duration.is_finite() && *duration > 0.0)
        .map(Duration::from_secs_f64);
    let file = File::open(path).map_err(|error| format!("无法读取文件：{error}"))?;
    if let Ok(mut decoder) = Decoder::try_from(file) {
        let mut skip = Duration::ZERO;
        if start > Duration::ZERO && decoder.try_seek(start).is_err() {
            // Some decoders cannot seek; decode from the beginning and discard
            // the lead-in instead. This is slower but still correct.
            skip = start;
        }
        let duration = segment
            .or_else(|| {
                decoder
                    .total_duration()
                    .map(|total| total.saturating_sub(start))
            })
            .unwrap_or_else(|| Duration::from_secs_f64(duration_hint.max(0.0)));
        let source: Box<dyn Source + Send> = if segment.is_some() || start > Duration::ZERO {
            Box::new(SegmentSource::new(decoder, start, segment, skip))
        } else {
            Box::new(decoder)
        };
        return Ok(LoadedSource {
            source,
            duration: duration.as_secs_f64(),
        });
    }

    let exe = ffmpeg::resolve().ok_or_else(|| {
        "无法解码该音频格式。可将 ffmpeg.exe 放在应用目录、加入 PATH，或设置 MOONDOT_FFMPEG。"
            .to_string()
    })?;
    let duration = segment.map(|duration| duration.as_secs_f64()).unwrap_or_else(|| {
        if duration_hint > 0.0 {
            duration_hint
        } else {
            ffmpeg::probe_duration(Path::new(path)).unwrap_or(0.0)
        }
    });
    // For a CUE segment the FFmpeg process is positioned at `start`, so its
    // own total duration must not cap that offset to the segment length.
    let ffmpeg_hint = if segment.is_some() { 0.0 } else { duration_hint };
    let source = ffmpeg::FfmpegSource::new(exe, Path::new(path), start, ffmpeg_hint)?;
    let source: Box<dyn Source + Send> = if segment.is_some() {
        Box::new(SegmentSource::new(source, start, segment, Duration::ZERO))
    } else {
        Box::new(source)
    };
    Ok(LoadedSource { source, duration })
}

struct Engine {
    device: Option<MixerDeviceSink>,
    player: Option<Player>,
    loaded_at: Instant,
    volume: f32,
    ended_emitted: bool,
}

impl Engine {
    fn new(volume: f32) -> Self {
        Self {
            device: None,
            player: None,
            loaded_at: Instant::now(),
            volume,
            ended_emitted: false,
        }
    }

    fn ensure_device(&mut self) -> Result<(), String> {
        if self.device.is_none() {
            match DeviceSinkBuilder::open_default_sink() {
                Ok(device) => self.device = Some(device),
                Err(error) => {
                    return Err(format!("无法打开音频输出设备：{error}"));
                }
            }
        }
        Ok(())
    }

    fn load(
        &mut self,
        path: &str,
        duration_hint: f64,
        start: f64,
        segment: Option<f64>,
        snapshot: &Arc<Mutex<AudioSnapshot>>,
    ) -> Result<AudioSnapshot, String> {
        self.ensure_device()?;

        let loaded = open_source(path, duration_hint, start, segment)?;
        let duration = loaded.duration;

        if let Some(player) = self.player.take() {
            player.stop();
        }

        let mixer = self
            .device
            .as_ref()
            .expect("audio device checked above")
            .mixer();
        let player = Player::connect_new(mixer);
        player.set_volume(self.volume);
        player.append(loaded.source);
        player.play();

        self.player = Some(player);
        self.loaded_at = Instant::now();
        self.ended_emitted = false;

        let state = AudioSnapshot {
            path: Some(path.to_string()),
            playing: true,
            ended: false,
            position: 0.0,
            duration,
            volume: self.volume,
            error: None,
        };
        *snapshot.lock().unwrap() = state.clone();
        Ok(state)
    }

    fn play(&mut self, snapshot: &Arc<Mutex<AudioSnapshot>>) -> Result<(), String> {
        let Some(player) = self.player.as_ref() else {
            return Err("还没有加载歌曲".to_string());
        };
        if player.empty() {
            return Err("播放已结束".to_string());
        }
        player.play();
        let mut state = snapshot.lock().unwrap();
        state.playing = true;
        state.ended = false;
        state.error = None;
        Ok(())
    }

    fn pause(&mut self, snapshot: &Arc<Mutex<AudioSnapshot>>) -> Result<(), String> {
        let Some(player) = self.player.as_ref() else {
            return Err("还没有加载歌曲".to_string());
        };
        player.pause();
        let mut state = snapshot.lock().unwrap();
        state.playing = false;
        Ok(())
    }

    fn seek(
        &mut self,
        position: f64,
        snapshot: &Arc<Mutex<AudioSnapshot>>,
    ) -> Result<(), String> {
        let Some(player) = self.player.as_ref() else {
            return Err("还没有加载歌曲".to_string());
        };
        if player.empty() {
            return Err("播放已结束".to_string());
        }
        let duration = snapshot.lock().unwrap().duration;
        let target = if duration > 0.0 {
            position.clamp(0.0, duration)
        } else {
            position.max(0.0)
        };
        player
            .try_seek(Duration::from_secs_f64(target))
            .map_err(|error| format!("无法跳转：{error}"))?;
        let mut state = snapshot.lock().unwrap();
        state.position = target;
        state.ended = false;
        if !player.is_paused() {
            state.playing = true;
        }
        Ok(())
    }

    fn set_volume(&mut self, volume: f32, snapshot: &Arc<Mutex<AudioSnapshot>>) {
        let volume = volume.clamp(0.0, 1.5);
        self.volume = volume;
        if let Some(player) = self.player.as_ref() {
            player.set_volume(volume);
        }
        snapshot.lock().unwrap().volume = volume;
    }

    fn stop(&mut self, snapshot: &Arc<Mutex<AudioSnapshot>>) {
        self.player = None;
        self.ended_emitted = false;
        let volume = self.volume;
        *snapshot.lock().unwrap() = AudioSnapshot {
            volume,
            ..AudioSnapshot::default()
        };
    }

    fn tick(&mut self, snapshot: &Arc<Mutex<AudioSnapshot>>, app: &AppHandle) {
        let Some(player) = self.player.as_ref() else {
            return;
        };
        let position = player.get_pos().as_secs_f64();
        let paused = player.is_paused();
        let empty = player.empty();
        let grace_passed = self.loaded_at.elapsed() >= END_GRACE;

        let mut ended_now = false;
        {
            let mut state = snapshot.lock().unwrap();
            if state.ended {
                return;
            }
            if position.is_finite() && position >= 0.0 {
                state.position = position;
                if position > state.duration {
                    state.duration = position;
                }
            }
            if empty && grace_passed {
                state.playing = false;
                state.ended = true;
                ended_now = !self.ended_emitted;
                self.ended_emitted = true;
                if state.duration <= 0.0 && position > 0.0 {
                    state.duration = position;
                }
                state.position = state.duration;
            } else {
                state.playing = !paused;
            }
        }
        if ended_now {
            let _ = app.emit("audio:ended", ());
        }
    }
}

fn audio_loop(
    rx: Receiver<AudioCommand>,
    snapshot: Arc<Mutex<AudioSnapshot>>,
    app: AppHandle,
) {
    let initial_volume = snapshot.lock().unwrap().volume;
    let mut engine = Engine::new(initial_volume);
    loop {
        match rx.recv_timeout(TICK) {
            Ok(AudioCommand::Load {
                path,
                duration_hint,
                start,
                segment,
                reply,
            }) => {
                let result = engine.load(&path, duration_hint, start, segment, &snapshot);
                if let Err(message) = result.as_ref() {
                    engine.stop(&snapshot);
                    fail(&snapshot, &path, message);
                }
                let _ = reply.send(result);
            }
            Ok(AudioCommand::Play) => {
                let _ = engine.play(&snapshot);
            }
            Ok(AudioCommand::Pause) => {
                let _ = engine.pause(&snapshot);
            }
            Ok(AudioCommand::Seek { position, reply }) => {
                let _ = reply.send(engine.seek(position, &snapshot));
            }
            Ok(AudioCommand::SetVolume(volume)) => {
                engine.set_volume(volume, &snapshot);
            }
            Ok(AudioCommand::Stop) => {
                engine.stop(&snapshot);
            }
            Err(RecvTimeoutError::Timeout) => {}
            Err(RecvTimeoutError::Disconnected) => break,
        }
        engine.tick(&snapshot, &app);
    }
}

#[tauri::command]
pub fn audio_state(state: State<'_, AudioState>) -> AudioSnapshot {
    state.snapshot()
}

#[tauri::command]
pub async fn audio_load(
    state: State<'_, AudioState>,
    path: String,
    duration_hint: Option<f64>,
    start: Option<f64>,
    segment: Option<f64>,
) -> Result<AudioSnapshot, String> {
    // Opening and probing a file can take a moment for large or remote files.
    // Keep the command off the UI thread and only wait on the audio thread.
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        engine.load(
            path,
            duration_hint.unwrap_or(0.0),
            start.unwrap_or(0.0),
            segment,
        )
    })
    .await
    .map_err(|error| format!("音频引擎错误：{error}"))?
}

#[tauri::command]
pub fn audio_play(state: State<'_, AudioState>) -> Result<(), String> {
    state.play()
}

#[tauri::command]
pub fn audio_pause(state: State<'_, AudioState>) -> Result<(), String> {
    state.pause()
}

#[tauri::command]
pub async fn audio_seek(state: State<'_, AudioState>, position: f64) -> Result<(), String> {
    let engine = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || engine.seek(position))
        .await
        .map_err(|error| format!("音频引擎错误：{error}"))?
}

#[tauri::command]
pub fn audio_set_volume(state: State<'_, AudioState>, volume: f32) -> Result<(), String> {
    state.set_volume(volume)
}

#[tauri::command]
pub fn audio_stop(state: State<'_, AudioState>) -> Result<(), String> {
    state.stop()
}
