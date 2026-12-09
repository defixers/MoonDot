//! Shared data shapes for the MoonDot backend.
//!
//! Everything here is serialised straight to the Vue layer, so field names use
//! `camelCase` on the wire while staying idiomatic Rust in the backend.

use std::collections::HashMap;

use serde::{Deserialize, Serialize};

/// File extensions MoonDot will index. Playback support is a subset of this
/// list (see `README.md`); unsupported files are still indexed so they can be
/// inspected, but the player reports a clear error when they are played.
pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp1", "mp2", "mp3", "flac", "wav", "wave", "ogg", "oga", "opus", "m4a", "m4b", "mp4", "aac",
    "wma", "ape", "wv", "aiff", "aif", "alac", "dsf", "dff", "mpc", "spx", "mka", "webm", "caf",
    "ac3", "dts", "tak", "tta",
];

/// A virtual track carved out of a CUE sheet.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CueInfo {
    /// Absolute path to the `.cue` file that produced this track.
    pub cue_path: String,
    /// Start offset inside `Track.path`, in seconds.
    pub start: f64,
    /// End offset inside `Track.path`, in seconds. Zero when unknown.
    pub end: f64,
}

/// A single playable (or at least indexable) audio file.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    /// Stable id. A file path for normal tracks, or `<path>#cue=<start>` for a
    /// CUE virtual track, which is also the natural key for favourites /
    /// playlists.
    pub id: String,
    pub path: String,
    /// Root folder this track was discovered under. Kept so a folder can be
    /// removed from the library without guessing with string prefixes.
    pub folder: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    #[serde(default)]
    pub album_artist: Option<String>,
    #[serde(default)]
    pub genre: Option<String>,
    #[serde(default)]
    pub year: Option<u32>,
    #[serde(default)]
    pub track_no: Option<u32>,
    #[serde(default)]
    pub track_total: Option<u32>,
    #[serde(default)]
    pub disc_no: Option<u32>,
    #[serde(default)]
    pub disc_total: Option<u32>,
    #[serde(default)]
    pub comment: Option<String>,
    /// Seconds.
    pub duration: f64,
    #[serde(default)]
    pub sample_rate: Option<u32>,
    #[serde(default)]
    pub bit_depth: Option<u32>,
    #[serde(default)]
    pub bitrate: Option<u32>,
    #[serde(default)]
    pub channels: Option<u32>,
    /// Upper-case extension, e.g. `FLAC`.
    pub format: String,
    pub lossless: bool,
    pub size: u64,
    /// Unix timestamp (seconds) of the last file modification.
    pub modified: u64,
    /// Present only for virtual tracks from a CUE sheet.
    #[serde(default)]
    pub cue: Option<CueInfo>,
}

/// Persisted library document (`library.json` in the app data directory).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryData {
    pub version: u32,
    pub folders: Vec<String>,
    /// Every directory under the library roots (including empty folders), so
    /// the sidebar can browse the real folder tree instead of only folders
    /// that happen to contain audio files.
    #[serde(default)]
    pub folder_paths: Vec<String>,
    /// Subtrees explicitly removed from the library; future scans skip them.
    #[serde(default)]
    pub excluded_folders: Vec<String>,
    /// Modification time (seconds) of every parsed `.cue` sheet, keyed by its
    /// lower-case path. An incremental rescan reuses a sheet's virtual tracks
    /// while this value and the referenced audio files are unchanged.
    #[serde(default)]
    pub cue_mtimes: HashMap<String, u64>,
    pub tracks: Vec<Track>,
    pub scanned_at: u64,
}

impl Default for LibraryData {
    fn default() -> Self {
        Self {
            version: 4,
            folders: Vec::new(),
            folder_paths: Vec::new(),
            excluded_folders: Vec::new(),
            cue_mtimes: HashMap::new(),
            tracks: Vec::new(),
            scanned_at: 0,
        }
    }
}

/// Raw, user-editable tag values for the tag editor.
///
/// These are deliberately not the display values used by [`Track`]: a missing
/// artist must stay empty in the form instead of being written back as the
/// UI fallback “未知艺术家”.
#[derive(Debug, Clone, Default, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct EditableTags {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub comment: Option<String>,
    pub lyrics: Option<String>,
    pub year: Option<u32>,
    pub track_no: Option<u32>,
    pub track_total: Option<u32>,
    pub disc_no: Option<u32>,
    pub disc_total: Option<u32>,
    pub has_embedded_cover: bool,
    /// False when the container has no writable tag type, or the file is read-only.
    pub can_write: bool,
    /// Human-readable container/tag type, e.g. `Id3v2`.
    pub tag_type: String,
}

/// Values sent from the tag editor. Empty strings mean “remove this field”.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct TagUpdate {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub comment: String,
    pub lyrics: String,
    pub year: Option<u32>,
    pub track_no: Option<u32>,
    pub track_total: Option<u32>,
    pub disc_no: Option<u32>,
    pub disc_total: Option<u32>,
    pub cover: CoverUpdate,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(tag = "action", rename_all = "camelCase")]
pub enum CoverUpdate {
    Keep,
    Clear,
    Set { path: String },
}

/// Partial tag edits applied to many files at once.
///
/// Unlike [`TagUpdate`] every field is optional: `None` keeps whatever the file
/// already has. Text fields follow the editor contract (`Some("")` clears),
/// number fields treat `Some(0)` as “clear” so the frontend can send a single
/// nullable value instead of an extra tri-state wrapper.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchTagPatch {
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub comment: Option<String>,
    #[serde(default)]
    pub year: Option<u32>,
    #[serde(default)]
    pub disc_no: Option<u32>,
    #[serde(default)]
    pub disc_total: Option<u32>,
    /// `None` keeps each file's cover art.
    #[serde(default)]
    pub cover: Option<CoverUpdate>,
    /// Write 1..N track numbers in the order the paths were submitted; only
    /// `trackNo` is touched, `trackTotal` stays as it is.
    #[serde(default)]
    pub renumber_tracks: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchSkipped {
    pub path: String,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchFailed {
    pub path: String,
    pub error: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchTagResult {
    pub updated: Vec<Track>,
    pub skipped: Vec<BatchSkipped>,
    pub failed: Vec<BatchFailed>,
    /// True when the user cancelled before every file was processed; files
    /// already written stay in `updated`.
    pub cancelled: bool,
}

/// Payload for the `tags:batch-progress` event.
#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BatchTagProgress {
    pub done: usize,
    pub total: usize,
    /// Path currently being written.
    pub current: String,
}


#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanProgress {
    pub scanned: usize,
    pub total: usize,
    /// Tracks already served from the index cache during this scan, so the UI
    /// can tell a fast incremental pass from a slow first scan.
    #[serde(default)]
    pub reused: usize,
    /// Folder currently being scanned.
    pub folder: String,
    /// `scanning` or `done`.
    pub phase: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct CoverData {
    pub data_url: String,
    pub mime: String,
    /// `embedded` or `sidecar`.
    pub source: &'static str,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LyricsData {
    /// `sidecar` or `embedded`.
    pub source: &'static str,
    pub text: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppInfo {
    pub name: String,
    pub version: String,
    pub author: String,
    pub license: String,
}
