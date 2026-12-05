//! Windows System Media Transport Controls (SMTC) bridge.
//!
//! Windows routes hardware media keys to the active media session, so exposing
//! our playback state through SMTC gives us global play/pause/next/previous
//! support without registering conflicting global hotkeys. The SMTC objects
//! live on a dedicated thread because they are not `Send`; the renderer talks
//! to that thread through a small channel.

use base64::Engine as _;
use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaUpdate {
  pub has_track: bool,
  pub title: String,
  pub artist: String,
  pub album: String,
  pub duration: f64,
  pub position: f64,
  pub playing: bool,
}

#[derive(Clone)]
pub struct MediaHandle {
  #[cfg(windows)]
  tx: std::sync::mpsc::Sender<Command>,
}

impl MediaHandle {
  pub fn update(&self, update: MediaUpdate) {
    #[cfg(windows)]
    {
      let _ = self.tx.send(Command::Update(update));
    }
    #[cfg(not(windows))]
    {
      let _ = update;
    }
  }

  pub fn set_cover(&self, cover: Option<String>) {
    #[cfg(windows)]
    {
      let _ = self.tx.send(Command::Cover(cover));
    }
    #[cfg(not(windows))]
    {
      let _ = cover;
    }
  }
}

#[cfg(windows)]
enum Command {
  Update(MediaUpdate),
  Cover(Option<String>),
}

#[cfg(windows)]
pub fn init(
  app: AppHandle,
  hwnd: Option<isize>,
  audio: crate::audio::AudioState,
) -> MediaHandle {
  use std::sync::mpsc;
  use std::thread;
  use std::time::Duration;

  let (tx, rx) = mpsc::channel();
  let _ = thread::Builder::new()
    .name("moondot-media".to_string())
    .spawn(move || {
      // WinRT needs an initialized apartment on this thread before any of the
      // SMTC objects are created.
      unsafe {
        let _ = windows::Win32::System::Com::CoInitializeEx(
          None,
          windows::Win32::System::Com::COINIT_MULTITHREADED,
        );
      }

      let Some(hwnd) = hwnd else {
        return;
      };
      let mut session = match Session::new(hwnd, app) {
        Ok(session) => session,
        Err(error) => {
          eprintln!("[moondot] media session unavailable: {error}");
          return;
        }
      };

      let mut current: Option<MediaUpdate> = None;
      loop {
        match rx.recv_timeout(Duration::from_millis(250)) {
          Ok(Command::Update(update)) => {
            session.set_metadata(&update);
            current = Some(update);
          }
          Ok(Command::Cover(cover)) => {
            session.set_cover(cover.as_deref());
          }
          Err(mpsc::RecvTimeoutError::Timeout) => {
            if let Some(update) = &current {
              session.sync(update, &audio.snapshot());
            }
          }
          Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
      }
    });

  MediaHandle { tx }
}

#[cfg(not(windows))]
pub fn init(
  _app: AppHandle,
  _hwnd: Option<isize>,
  _audio: crate::audio::AudioState,
) -> MediaHandle {
  MediaHandle {}
}

#[tauri::command]
pub fn media_update(update: MediaUpdate, media: tauri::State<MediaHandle>) {
  media.update(update);
}

#[tauri::command]
pub fn media_cover(cover: Option<String>, media: tauri::State<MediaHandle>) {
  media.set_cover(cover);
}

#[cfg(windows)]
struct Session {
  controls: windows::Media::SystemMediaTransportControls,
  updater: windows::Media::SystemMediaTransportControlsDisplayUpdater,
  timeline: windows::Media::SystemMediaTransportControlsTimelineProperties,
  _button_handler: windows::Foundation::TypedEventHandler<
    windows::Media::SystemMediaTransportControls,
    windows::Media::SystemMediaTransportControlsButtonPressedEventArgs,
  >,
  last_metadata: String,
  last_status: Option<windows::Media::MediaPlaybackStatus>,
  last_position_bucket: i64,
  last_duration_bucket: i64,
  timeline_ready: bool,
  current: Option<MediaUpdate>,
  last_cover: Option<String>,
  _thumbnail: Option<windows::Storage::Streams::RandomAccessStreamReference>,
}

#[cfg(windows)]
impl Session {
  fn new(hwnd: isize, app: AppHandle) -> windows::core::Result<Self> {
    use windows::core::{factory, Ref};
    use windows::Foundation::TypedEventHandler;
    use windows::Media::{
      MediaPlaybackStatus, MediaPlaybackType, SystemMediaTransportControls,
      SystemMediaTransportControlsButtonPressedEventArgs,
      SystemMediaTransportControlsTimelineProperties,
    };
    use windows::Win32::Foundation::HWND;
    use windows::Win32::System::WinRT::ISystemMediaTransportControlsInterop;

    let interop: ISystemMediaTransportControlsInterop =
      factory::<SystemMediaTransportControls, ISystemMediaTransportControlsInterop>()?;
    let controls: SystemMediaTransportControls =
      unsafe { interop.GetForWindow(HWND(hwnd as *mut core::ffi::c_void))? };

    controls.SetIsEnabled(true)?;
    controls.SetIsPlayEnabled(true)?;
    controls.SetIsPauseEnabled(true)?;
    controls.SetIsStopEnabled(true)?;
    controls.SetIsNextEnabled(true)?;
    controls.SetIsPreviousEnabled(true)?;
    controls.SetIsFastForwardEnabled(true)?;
    controls.SetIsRewindEnabled(true)?;

    let updater = controls.DisplayUpdater()?;
    updater.ClearAll()?;
    updater.SetType(MediaPlaybackType::Music)?;
    updater.Update()?;
    controls.SetPlaybackStatus(MediaPlaybackStatus::Closed)?;

    let handler = TypedEventHandler::<
      SystemMediaTransportControls,
      SystemMediaTransportControlsButtonPressedEventArgs,
    >::new(move |_sender: Ref<SystemMediaTransportControls>, args: Ref<SystemMediaTransportControlsButtonPressedEventArgs>| {
      if let Ok(args) = args.ok() {
        if let Ok(button) = args.Button() {
          if let Some(action) = action_for(button) {
            let _ = app.emit("media:control", action);
          }
        }
      }
      Ok(())
    });
    controls.ButtonPressed(&handler)?;

    let timeline = SystemMediaTransportControlsTimelineProperties::new()?;

    Ok(Self {
      controls,
      updater,
      timeline,
      _button_handler: handler,
      last_metadata: String::new(),
      last_status: Some(MediaPlaybackStatus::Closed),
      last_position_bucket: i64::MIN,
      last_duration_bucket: i64::MIN,
      timeline_ready: false,
      current: None,
      last_cover: None,
      _thumbnail: None,
    })
  }

  fn set_metadata(&mut self, update: &MediaUpdate) {
    let result = (|| -> windows::core::Result<()> {
      if !update.has_track {
        self.updater.ClearAll()?;
        // ClearAll removes the display type as well; restore it before the
        // next metadata update.
        self.updater.SetType(windows::Media::MediaPlaybackType::Music)?;
        self.updater.Update()?;
        self.controls.SetPlaybackStatus(windows::Media::MediaPlaybackStatus::Closed)?;
        self.last_metadata.clear();
        self.last_status = Some(windows::Media::MediaPlaybackStatus::Closed);
        self.last_position_bucket = i64::MIN;
        self.last_duration_bucket = i64::MIN;
        self.timeline_ready = false;
        self.current = None;
        self.last_cover = None;
        self._thumbnail = None;
        return Ok(());
      }

      self.current = Some(update.clone());
      let key = format!("{}\u{1f}{}\u{1f}{}", update.title, update.artist, update.album);
      if key != self.last_metadata {
        self.apply_metadata(update)?;
        self.updater.Update()?;
        self.last_metadata = key;
      }
      Ok(())
    })();

    if let Err(error) = result {
      eprintln!("[moondot] failed to update media metadata: {error}");
    }
  }

  fn apply_metadata(&mut self, update: &MediaUpdate) -> windows::core::Result<()> {
    let music = self.updater.MusicProperties()?;
    music.SetTitle(&windows::core::HSTRING::from(update.title.as_str()))?;
    music.SetArtist(&windows::core::HSTRING::from(update.artist.as_str()))?;
    if !update.album.is_empty() {
      music.SetAlbumTitle(&windows::core::HSTRING::from(update.album.as_str()))?;
    }
    Ok(())
  }

  fn set_cover(&mut self, cover: Option<&str>) {
    // With no current track the display is already cleared; ignore late art.
    if self.current.is_none() && cover.is_none() {
      return;
    }
    if cover == self.last_cover.as_deref() {
      return;
    }

    let result = (|| -> windows::core::Result<()> {
      if let Some(data_url) = cover {
        let thumbnail = thumbnail_from_data_url(data_url)?;
        self.updater.SetThumbnail(&thumbnail)?;
        self._thumbnail = Some(thumbnail);
      } else {
        // There is no public "clear thumbnail" call; reset the updater and
        // re-apply the current metadata so the text stays visible.
        self.updater.ClearAll()?;
        self.updater.SetType(windows::Media::MediaPlaybackType::Music)?;
        self._thumbnail = None;
        self.last_metadata.clear();
        if let Some(update) = self.current.clone() {
          self.apply_metadata(&update)?;
        }
      }
      self.updater.Update()?;
      Ok(())
    })();

    match result {
      Ok(()) => self.last_cover = cover.map(str::to_owned),
      Err(error) => eprintln!("[moondot] failed to update media cover: {error}"),
    }
  }

  fn sync(&mut self, update: &MediaUpdate, snapshot: &crate::audio::AudioSnapshot) {
    if !update.has_track {
      return;
    }

    let duration = if update.duration > 0.0 {
      update.duration
    } else {
      snapshot.duration
    };
    let position = if snapshot.duration > 0.0 {
      snapshot.position
    } else {
      update.position
    };
    let playing = snapshot.playing;

    use windows::Media::MediaPlaybackStatus;
    let status = if playing {
      MediaPlaybackStatus::Playing
    } else if duration > 0.0 && position >= duration - 0.4 {
      MediaPlaybackStatus::Stopped
    } else {
      MediaPlaybackStatus::Paused
    };
    if self.last_status != Some(status) {
      if let Err(error) = self.controls.SetPlaybackStatus(status) {
        eprintln!("[moondot] failed to update playback status: {error}");
      } else {
        self.last_status = Some(status);
      }
    }

    if duration <= 0.0 {
      return;
    }
    let end = ticks(duration).max(1);
    let position_ticks = ticks(position.clamp(0.0, duration));
    let position_bucket = (position * 2.0).round() as i64;
    let duration_bucket = (duration * 2.0).round() as i64;
    if self.timeline_ready
      && position_bucket == self.last_position_bucket
      && duration_bucket == self.last_duration_bucket
    {
      return;
    }

    let result = (|| -> windows::core::Result<()> {
      self.timeline.SetStartTime(windows::Foundation::TimeSpan { Duration: 0 })?;
      self.timeline.SetEndTime(windows::Foundation::TimeSpan { Duration: end })?;
      self.timeline.SetMinSeekTime(windows::Foundation::TimeSpan { Duration: ticks(0.0) })?;
      self.timeline.SetMaxSeekTime(windows::Foundation::TimeSpan { Duration: end })?;
      self.timeline.SetPosition(windows::Foundation::TimeSpan {
        Duration: position_ticks,
      })?;
      self.controls.UpdateTimelineProperties(&self.timeline)?;
      Ok(())
    })();

    if let Err(error) = result {
      eprintln!("[moondot] failed to update media timeline: {error}");
    } else {
      self.timeline_ready = true;
      self.last_position_bucket = position_bucket;
      self.last_duration_bucket = duration_bucket;
    }
  }
}

#[cfg(windows)]
fn thumbnail_from_data_url(
  data_url: &str,
) -> windows::core::Result<windows::Storage::Streams::RandomAccessStreamReference> {
  use windows::Storage::Streams::{DataWriter, InMemoryRandomAccessStream, RandomAccessStreamReference};
  use windows::Win32::Foundation::E_INVALIDARG;

  let encoded = data_url
    .split_once(',')
    .filter(|(meta, _)| meta.contains(";base64"))
    .map(|(_, payload)| payload)
    .unwrap_or(data_url);
  let bytes = base64::engine::general_purpose::STANDARD
    .decode(encoded.trim())
    .map_err(|error| {
      windows::core::Error::new(
        E_INVALIDARG,
        format!("invalid media cover: {error}"),
      )
    })?;

  let stream = InMemoryRandomAccessStream::new()?;
  let output = stream.GetOutputStreamAt(0)?;
  let writer = DataWriter::CreateDataWriter(&output)?;
  writer.WriteBytes(&bytes)?;
  writer.StoreAsync()?.join()?;
  writer.FlushAsync()?.join()?;
  let _ = writer.DetachStream();
  stream.Seek(0)?;
  RandomAccessStreamReference::CreateFromStream(&stream)
}

#[cfg(windows)]
fn ticks(seconds: f64) -> i64 {
  (seconds.max(0.0) * 10_000_000.0).round() as i64
}

#[cfg(windows)]
fn action_for(
  button: windows::Media::SystemMediaTransportControlsButton,
) -> Option<&'static str> {
  use windows::Media::SystemMediaTransportControlsButton;
  match button {
    SystemMediaTransportControlsButton::Play => Some("play"),
    SystemMediaTransportControlsButton::Pause => Some("pause"),
    SystemMediaTransportControlsButton::Stop => Some("stop"),
    SystemMediaTransportControlsButton::Next => Some("next"),
    SystemMediaTransportControlsButton::Previous => Some("prev"),
    SystemMediaTransportControlsButton::FastForward => Some("forward"),
    SystemMediaTransportControlsButton::Rewind => Some("rewind"),
    _ => None,
  }
}

#[cfg(all(test, windows))]
mod tests {
  use super::*;

  #[test]
  fn thumbnail_stream_contains_image_bytes() {
    unsafe {
      let _ = windows::Win32::System::Com::CoInitializeEx(
        None,
        windows::Win32::System::Com::COINIT_MULTITHREADED,
      );
    }
    let data_url = "data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNk+A8AAQUBAScY42YAAAAASUVORK5CYII=";
    let thumbnail = thumbnail_from_data_url(data_url).expect("thumbnail");
    let stream = thumbnail.OpenReadAsync().expect("open").join().expect("stream");
    assert!(stream.Size().expect("size") > 0);
  }
}