//! Library scanning, metadata extraction and the on-disk library cache.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{Instant, SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use lofty::prelude::*;
use lofty::tag::ItemKey;
use rayon::prelude::*;
use serde_json;
use tauri::{AppHandle, Emitter, Manager, State};
use walkdir::WalkDir;

use crate::cue;
use crate::models::{
    BatchFailed, BatchSkipped, BatchTagPatch, BatchTagProgress, BatchTagResult, CoverData,
    CoverUpdate, CueInfo, EditableTags, LibraryData, LyricsData, ScanProgress, TagUpdate, Track,
    AUDIO_EXTENSIONS,
};
const CACHE_VERSION: u32 = 4;
const MAX_COVER_BYTES: usize = 8 * 1024 * 1024;
const UNKNOWN_ARTIST: &str = "未知艺术家";
const UNKNOWN_ALBUM: &str = "未知专辑";
const LOSSLESS_EXTENSIONS: &[&str] = &[
    "flac", "wav", "wave", "aiff", "aif", "alac", "ape", "wv", "dsf", "dff", "tta", "tak", "caf",
];
const IMAGE_EXTENSIONS: &[&str] = &["jpg", "jpeg", "png", "webp", "gif", "bmp"];

pub struct LibraryState {
    pub data: Mutex<LibraryData>,
    pub cache_path: PathBuf,
    /// Set by `cancel_batch_tags`; the running batch checks it between files.
    pub batch_cancel: AtomicBool,
}

impl LibraryState {
    pub fn load(cache_path: PathBuf) -> Self {
        // The main index can be torn by a crash mid-write, so fall back to the
        // last good backup before rebuilding an empty library.
        let mut data = read_cache(&cache_path)
            .or_else(|| read_cache(&backup_path(&cache_path)))
            .unwrap_or_default();
        // Older scans stored the scan root as every track's folder. Repair
        // cached entries on load so subfolder views work without a rescan.
        for track in &mut data.tracks {
            if let Some(parent) = Path::new(&track.path).parent() {
                track.folder = parent.to_string_lossy().to_string();
            }
        }
        Self {
            data: Mutex::new(data),
            cache_path,
            batch_cancel: AtomicBool::new(false),
        }
    }
}

fn temp_path(cache_path: &Path) -> PathBuf {
    cache_path.with_extension("json.tmp")
}

fn backup_path(cache_path: &Path) -> PathBuf {
    cache_path.with_extension("json.bak")
}

/// Read and validate one cache file. Missing files, corrupt JSON and caches
/// from an unsupported schema all return `None` so the caller can try the
/// backup or start fresh.
fn read_cache(path: &Path) -> Option<LibraryData> {
    let bytes = fs::read(path).ok()?;
    let data: LibraryData = serde_json::from_slice(&bytes).ok()?;
    migrate_cache(data)
}

/// Upgrade the one older schema we can still read. `cue_mtimes` arrived in v4;
/// v3 data is otherwise identical, so its tracks stay usable after a rescan.
fn migrate_cache(mut data: LibraryData) -> Option<LibraryData> {
    match data.version {
        CACHE_VERSION => Some(data),
        3 => {
            data.version = CACHE_VERSION;
            data.cue_mtimes.clear();
            Some(data)
        }
        _ => None,
    }
}

/// Lower-case path used as a cache key; Windows paths are case-insensitive.
fn path_key(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

fn modified_secs(meta: &fs::Metadata) -> u64 {
    meta.modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn file_mtime_secs(path: &Path) -> u64 {
    path.metadata().map(|meta| modified_secs(&meta)).unwrap_or(0)
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// Write the index through a temp file so a crash mid-write cannot leave a
/// truncated `library.json`. The previous good file is kept as `.bak` so
/// `LibraryState::load` has something to fall back to.
fn write_cache_atomic(cache_path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    if let Some(parent) = cache_path.parent() {
        fs::create_dir_all(parent)?;
    }
    let tmp = temp_path(cache_path);
    if let Err(error) = fs::write(&tmp, bytes) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    // Best effort: on the first scan there is no main file to back up yet.
    if cache_path.is_file() {
        let _ = fs::copy(cache_path, backup_path(cache_path));
    }
    if let Err(error) = fs::rename(&tmp, cache_path) {
        let _ = fs::remove_file(&tmp);
        return Err(error);
    }
    Ok(())
}

fn save_cache_async(state: &LibraryState, data: &LibraryData) {
    let cache_path = state.cache_path.clone();
    let bytes = match serde_json::to_vec(data) {
        Ok(bytes) => bytes,
        Err(_) => return,
    };
    tauri::async_runtime::spawn_blocking(move || {
        let _ = write_cache_atomic(&cache_path, &bytes);
    });
}

/// Normalise a user-selected folder path: absolute where possible, no trailing
/// separators (except for a drive root such as `C:\`).
pub fn normalize_dir(folder: &str) -> String {
    let folder = folder.trim();
    if folder.is_empty() {
        return String::new();
    }
    let path = Path::new(folder);
    let absolute = if path.is_absolute() {
        path.to_path_buf()
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(path))
            .unwrap_or_else(|_| path.to_path_buf())
    };
    let mut text = absolute.to_string_lossy().replace('/', "\\");
    while text.len() > 3 && text.ends_with('\\') {
        text.pop();
    }
    if text.len() == 2 && text.ends_with(':') {
        text.push('\\');
    }
    text
}

/// True when `path` is `folder` itself or lives below it.
fn is_within(path: &str, folder: &str) -> bool {
    let path = path.to_lowercase();
    let mut folder = folder.to_lowercase();
    while folder.len() > 3 && folder.ends_with('\\') {
        folder.pop();
    }
    path == folder || path.starts_with(&format!("{folder}\\"))
}

fn is_excluded(path: &Path, excluded: &[String]) -> bool {
    if excluded.is_empty() {
        return false;
    }
    let text = path.to_string_lossy();
    excluded.iter().any(|folder| is_within(&text, folder))
}

fn extension(path: &Path) -> Option<String> {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| ext.to_ascii_lowercase())
        .filter(|ext| !ext.is_empty())
}

fn is_audio(path: &Path) -> bool {
    extension(path)
        .map(|ext| AUDIO_EXTENSIONS.contains(&ext.as_str()))
        .unwrap_or(false)
}

/// Walk the given roots and return every audio file, deduplicated by path.
fn discover_files(folders: &[String], excluded: &[String]) -> Vec<(PathBuf, String)> {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let mut seen = std::collections::HashSet::new();
    for folder in folders {
        let root = Path::new(folder);
        if !root.is_dir() {
            continue;
        }
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if is_excluded(path, excluded) {
                continue;
            }
            if !is_audio(path) {
                continue;
            }
            let key = path.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                // Keep the track's real parent directory, not the scan root;
                // otherwise every file in a nested folder claims to live at root.
                let parent = path
                    .parent()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| folder.clone());
                files.push((path.to_path_buf(), parent));
            }
        }
    }
    files.sort_by(|a, b| {
        a.0.to_string_lossy()
            .to_lowercase()
            .cmp(&b.0.to_string_lossy().to_lowercase())
    });
    files
}

fn discover_cue_files(folders: &[String], excluded: &[String]) -> Vec<(PathBuf, String)> {
    let mut files: Vec<(PathBuf, String)> = Vec::new();
    let mut seen = HashSet::new();
    for folder in folders {
        let root = Path::new(folder);
        if !root.is_dir() {
            continue;
        }
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if is_excluded(path, excluded) {
                continue;
            }
            if extension(path).as_deref() != Some("cue") {
                continue;
            }
            let key = path.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                let parent = path
                    .parent()
                    .map(|value| value.to_string_lossy().to_string())
                    .unwrap_or_else(|| folder.clone());
                files.push((path.to_path_buf(), parent));
            }
        }
    }
    files.sort_by(|a, b| {
        a.0.to_string_lossy()
            .to_lowercase()
            .cmp(&b.0.to_string_lossy().to_lowercase())
    });
    files
}

struct CueGroup {
    cue_path: PathBuf,
    folder: String,
    /// Modification time of the sheet; unchanged sheets reuse their tracks.
    modified: u64,
    sheet: cue::CueSheet,
}

fn parse_cue_files(files: &[(PathBuf, String)]) -> Vec<CueGroup> {
    files
        .iter()
        .filter_map(|(path, folder)| {
            let bytes = fs::read(path).ok()?;
            let text = decode_text(&bytes);
            let cue_dir = path.parent().unwrap_or_else(|| Path::new("."));
            let sheet = cue::parse(&text, cue_dir).ok()?;
            Some(CueGroup {
                cue_path: path.clone(),
                folder: folder.clone(),
                modified: file_mtime_secs(path),
                sheet,
            })
        })
        .collect()
}

/// A cached track can be reused only while its file still has the same size and
/// whole-second modification time. Tag edits rewrite both values, so edited
/// files always go back through `read_track`.
fn track_file_unchanged(track: &Track) -> bool {
    Path::new(&track.path)
        .metadata()
        .ok()
        .map(|meta| meta.len() == track.size && modified_secs(&meta) == track.modified)
        .unwrap_or(false)
}

/// Rebuild the virtual tracks of one CUE sheet, reusing one `read_track` result
/// per referenced audio file.
fn cue_group_tracks(
    group: &CueGroup,
    cache: &mut HashMap<String, Track>,
) -> (Vec<Track>, HashSet<String>) {
    let cue_path = group.cue_path.to_string_lossy().to_string();
    let mut tracks = Vec::new();
    let mut referenced = HashSet::new();
    let mut by_file: HashMap<PathBuf, Vec<&cue::CueEntry>> = HashMap::new();
    for entry in &group.sheet.entries {
        by_file.entry(entry.audio_path.clone()).or_default().push(entry);
    }

    for (audio_path, mut entries) in by_file {
        if !audio_path.is_file() {
            continue;
        }
        entries.sort_by(|a, b| {
            a.start
                .partial_cmp(&b.start)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        let key = path_key(&audio_path);
        let base = cache
            .entry(key.clone())
            .or_insert_with(|| read_track(&audio_path, &group.folder));
        let full_duration = base.duration;

        for (position, entry) in entries.iter().enumerate() {
            if full_duration > 0.0 && entry.start >= full_duration - 0.01 {
                continue;
            }
            if position > 0 && (entry.start - entries[position - 1].start).abs() < 0.01 {
                continue;
            }

            let end = entries
                .get(position + 1)
                .map(|next| next.start)
                .filter(|end| *end > entry.start + 0.01)
                .unwrap_or(full_duration.max(0.0));
            let duration = if end > entry.start {
                end - entry.start
            } else {
                0.0
            };
            let title = if !entry.title.trim().is_empty() {
                entry.title.trim().to_string()
            } else if entries.len() > 1 {
                format!("曲目 {:02}", entry.number)
            } else {
                base.title.clone()
            };
            let artist = if !entry.performer.trim().is_empty() {
                entry.performer.trim().to_string()
            } else if !group.sheet.performer.trim().is_empty() {
                group.sheet.performer.trim().to_string()
            } else {
                base.artist.clone()
            };
            let album = if !group.sheet.title.trim().is_empty() {
                group.sheet.title.trim().to_string()
            } else {
                base.album.clone()
            };
            let album_artist = if !group.sheet.performer.trim().is_empty() {
                Some(group.sheet.performer.trim().to_string())
            } else {
                base.album_artist.clone()
            };

            tracks.push(Track {
                id: format!("{}#cue={:.3}", base.path, entry.start),
                path: base.path.clone(),
                folder: group.folder.clone(),
                title,
                artist,
                album,
                album_artist,
                genre: group.sheet.genre.clone().or_else(|| base.genre.clone()),
                year: group.sheet.year.or(base.year),
                track_no: if entry.number > 0 {
                    Some(entry.number)
                } else {
                    base.track_no
                },
                track_total: base.track_total,
                disc_no: base.disc_no,
                disc_total: base.disc_total,
                comment: base.comment.clone(),
                duration,
                sample_rate: base.sample_rate,
                bit_depth: base.bit_depth,
                bitrate: base.bitrate,
                channels: base.channels,
                format: base.format.clone(),
                lossless: base.lossless,
                size: base.size,
                modified: base.modified,
                cue: Some(CueInfo {
                    cue_path: cue_path.clone(),
                    start: entry.start,
                    end,
                }),
            });
            referenced.insert(key.clone());
        }
    }

    (tracks, referenced)
}

/// Turn parsed CUE sheets into virtual tracks and return the audio paths they
/// consume, so the plain file scan does not add duplicate whole-album rows.
///
/// When `force` is false a sheet is reused from the cache if its modification
/// time and every referenced audio file are unchanged, without reading audio.
fn build_cue_tracks(
    groups: &[CueGroup],
    cached: &[Track],
    cached_mtimes: &HashMap<String, u64>,
    force: bool,
) -> (Vec<Track>, HashSet<String>, HashMap<String, u64>, usize) {
    let mut cached_by_sheet: HashMap<String, Vec<Track>> = HashMap::new();
    if !force {
        for track in cached {
            if let Some(cue) = &track.cue {
                cached_by_sheet
                    .entry(cue.cue_path.to_lowercase())
                    .or_default()
                    .push(track.clone());
            }
        }
    }

    let mut cache: HashMap<String, Track> = HashMap::new();
    let mut tracks = Vec::new();
    let mut referenced = HashSet::new();
    let mut mtimes = HashMap::new();
    let mut reused = 0usize;

    for group in groups {
        let sheet_key = path_key(&group.cue_path);
        let reusable = !force
            && cached_mtimes.get(&sheet_key) == Some(&group.modified)
            && cached_by_sheet
                .get(&sheet_key)
                .map(|rows| !rows.is_empty() && rows.iter().all(track_file_unchanged))
                .unwrap_or(false);
        if reusable {
            if let Some(rows) = cached_by_sheet.get(&sheet_key) {
                reused += rows.len();
                tracks.extend(rows.iter().cloned());
                for entry in &group.sheet.entries {
                    referenced.insert(path_key(&entry.audio_path));
                }
                mtimes.insert(sheet_key, group.modified);
                continue;
            }
        }

        let (group_tracks, group_referenced) = cue_group_tracks(group, &mut cache);
        tracks.extend(group_tracks);
        referenced.extend(group_referenced);
        mtimes.insert(sheet_key, group.modified);
    }

    (tracks, referenced, mtimes, reused)
}

fn read_track(path: &Path, folder: &str) -> Track {
    let path_string = path.to_string_lossy().to_string();
    let ext = extension(path).unwrap_or_default();
    let stem = path
        .file_stem()
        .map(|s| s.to_string_lossy().trim().to_string())
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| path_string.clone());

    let mut track = Track {
        id: path_string.clone(),
        path: path_string,
        folder: folder.to_string(),
        title: stem,
        artist: UNKNOWN_ARTIST.to_string(),
        album: UNKNOWN_ALBUM.to_string(),
        album_artist: None,
        genre: None,
        year: None,
        track_no: None,
        track_total: None,
        disc_no: None,
        disc_total: None,
        comment: None,
        duration: 0.0,
        sample_rate: None,
        bit_depth: None,
        bitrate: None,
        channels: None,
        format: ext.to_uppercase(),
        lossless: LOSSLESS_EXTENSIONS.contains(&ext.as_str()),
        size: 0,
        modified: 0,
        cue: None,
    };

    if let Ok(meta) = path.metadata() {
        track.size = meta.len();
        track.modified = modified_secs(&meta);
    }

    if let Ok(tagged) = lofty::read_from_path(path) {
        let properties = tagged.properties();
        track.duration = properties.duration().as_secs_f64();
        track.sample_rate = properties.sample_rate();
        track.bit_depth = properties.bit_depth().map(u32::from);
        track.channels = properties.channels().map(u32::from);
        track.bitrate = properties
            .audio_bitrate()
            .or_else(|| properties.overall_bitrate());
        if track.bit_depth.is_some() && track.bitrate.unwrap_or(0) >= 500 {
            track.lossless = true;
        }

        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(value) = tag.title() {
                let text = value.trim();
                if !text.is_empty() {
                    track.title = text.to_string();
                }
            }
            if let Some(value) = tag.artist() {
                let text = value.trim();
                if !text.is_empty() {
                    track.artist = text.to_string();
                }
            }
            if let Some(value) = tag.album() {
                let text = value.trim();
                if !text.is_empty() {
                    track.album = text.to_string();
                }
            }
            track.album_artist = tag
                .get_string(ItemKey::AlbumArtist)
                .map(str::trim)
                .filter(|value| !value.is_empty())
                .map(str::to_string);
            if let Some(value) = tag.genre() {
                let text = value.trim();
                if !text.is_empty() {
                    track.genre = Some(text.to_string());
                }
            }
            track.year = tag.date().map(|date| date.year as u32);
            track.track_no = tag.track();
            track.track_total = tag.track_total();
            track.disc_no = tag.disk();
            track.disc_total = tag.disk_total();
            track.comment = tag
                .comment()
                .map(|value| value.trim().to_string())
                .filter(|value| !value.is_empty());
        }
    }

    if track.duration <= 0.0 {
        if let Some(duration) = crate::ffmpeg::probe_duration(path) {
            track.duration = duration;
        }
    }

    track
}

/// Walk the given roots and return every directory, including empty subfolders.
fn discover_folders(folders: &[String], excluded: &[String]) -> Vec<String> {
    let mut result = Vec::new();
    let mut seen = HashSet::new();
    for folder in folders {
        let root = Path::new(folder);
        if !root.is_dir() {
            continue;
        }
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_map(Result::ok)
        {
            if !entry.file_type().is_dir() {
                continue;
            }
            let path = entry.path();
            if is_excluded(path, excluded) {
                continue;
            }
            let path = path.to_string_lossy().to_string();
            let key = path.to_lowercase();
            if seen.insert(key) {
                result.push(path);
            }
        }
    }
    result.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()));
    result
}

/// Clone a cached plain track when the file on disk is still identical.
fn cached_track_for(cached: &HashMap<String, Track>, path: &Path) -> Option<Track> {
    cached
        .get(&path_key(path))
        .filter(|track| track_file_unchanged(track))
        .cloned()
}

/// Rescan without a Tauri handle. `scan_folders` passes a progress emitter that
/// forwards to the app; tests pass a no-op closure and inspect the counters.
fn scan_roots<F>(
    folders: &[String],
    excluded: &[String],
    cached_tracks: &[Track],
    cached_cue_mtimes: &HashMap<String, u64>,
    force: bool,
    emit: F,
) -> Result<(Vec<Track>, Vec<String>, HashMap<String, u64>), String>
where
    F: Fn(ScanProgress) + Sync,
{
    // Quick validation: at least one folder has to be usable.
    let usable: Vec<String> = folders
        .iter()
        .filter(|folder| Path::new(folder.as_str()).is_dir())
        .cloned()
        .collect();
    if usable.is_empty() {
        return Err("没有可扫描的文件夹，请检查文件夹是否仍然存在".to_string());
    }

    let cue_files = discover_cue_files(&usable, excluded);
    let cue_groups = parse_cue_files(&cue_files);
    let (cue_tracks, referenced, cue_mtimes, cue_reused) =
        build_cue_tracks(&cue_groups, cached_tracks, cached_cue_mtimes, force);
    let files: Vec<(PathBuf, String)> = discover_files(&usable, excluded)
        .into_iter()
        .filter(|(path, _)| !referenced.contains(&path_key(path)))
        .collect();
    let total = files.len();
    emit(ScanProgress {
        scanned: 0,
        total,
        reused: cue_reused,
        folder: usable.first().cloned().unwrap_or_default(),
        phase: "scanning",
    });

    let cached_plain: HashMap<String, Track> = if force {
        HashMap::new()
    } else {
        cached_tracks
            .iter()
            .filter(|track| track.cue.is_none())
            .map(|track| (path_key(Path::new(&track.path)), track.clone()))
            .collect()
    };
    let scanned = AtomicUsize::new(0);
    let reused = AtomicUsize::new(cue_reused);
    let mut tracks: Vec<Track> = files
        .par_iter()
        .map(|(path, folder)| {
            let (track, was_reused) = match cached_track_for(&cached_plain, path) {
                Some(mut track) => {
                    // The folder comes from the fresh walk so a cache written
                    // by an older build is repaired on the way through.
                    track.folder = folder.clone();
                    (track, true)
                }
                None => (read_track(path, folder), false),
            };
            if was_reused {
                reused.fetch_add(1, Ordering::Relaxed);
            }
            let done = scanned.fetch_add(1, Ordering::Relaxed) + 1;
            if done % 25 == 0 || done == total {
                emit(ScanProgress {
                    scanned: done,
                    total,
                    reused: reused.load(Ordering::Relaxed),
                    folder: folder.clone(),
                    phase: "scanning",
                });
            }
            track
        })
        .collect();
    tracks.extend(cue_tracks);

    sort_tracks(&mut tracks);
    emit(ScanProgress {
        scanned: total,
        total,
        reused: reused.load(Ordering::Relaxed),
        folder: usable.first().cloned().unwrap_or_default(),
        phase: "done",
    });
    let folder_paths = discover_folders(&usable, excluded);
    Ok((tracks, folder_paths, cue_mtimes))
}

async fn scan_folders(
    app: &AppHandle,
    folders: &[String],
    excluded: &[String],
    cached_tracks: &[Track],
    cached_cue_mtimes: &HashMap<String, u64>,
    force: bool,
) -> Result<(Vec<Track>, Vec<String>, HashMap<String, u64>), String> {
    scan_roots(
        folders,
        excluded,
        cached_tracks,
        cached_cue_mtimes,
        force,
        |progress| {
            let _ = app.emit("library:scan-progress", progress);
        },
    )
}

fn sort_tracks(tracks: &mut [Track]) {
    tracks.sort_by(|a, b| {
        a.artist
            .to_lowercase()
            .cmp(&b.artist.to_lowercase())
            .then_with(|| a.album.to_lowercase().cmp(&b.album.to_lowercase()))
            .then_with(|| a.disc_no.unwrap_or(0).cmp(&b.disc_no.unwrap_or(0)))
            .then_with(|| a.track_no.unwrap_or(0).cmp(&b.track_no.unwrap_or(0)))
            .then_with(|| a.title.to_lowercase().cmp(&b.title.to_lowercase()))
            .then_with(|| a.path.cmp(&b.path))
    });
}

fn commit(
    state: &LibraryState,
    mut data: LibraryData,
    tracks: Vec<Track>,
    folder_paths: Vec<String>,
    cue_mtimes: HashMap<String, u64>,
) -> LibraryData {
    data.tracks = tracks;
    data.folder_paths = folder_paths;
    data.cue_mtimes = cue_mtimes;
    data.scanned_at = now_secs();
    sort_tracks(&mut data.tracks);
    *state.data.lock().unwrap() = data.clone();
    save_cache_async(state, &data);
    data
}

#[tauri::command]
pub fn get_library(state: State<'_, LibraryState>) -> LibraryData {
    state.data.lock().unwrap().clone()
}

#[tauri::command]
pub async fn add_library_folder(
    app: AppHandle,
    state: State<'_, LibraryState>,
    folder: String,
) -> Result<LibraryData, String> {
    let folder = normalize_dir(&folder);
    if folder.is_empty() {
        return Err("文件夹路径为空".to_string());
    }
    if !Path::new(&folder).is_dir() {
        return Err(format!("文件夹不存在或无法访问：{folder}"));
    }

    let mut data = state.data.lock().unwrap().clone();
    let already_added = data
        .folders
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&folder));
    if !already_added {
        data.folders.push(folder.clone());
    }
    // Re-adding a folder should restore any of its excluded subfolders.
    data.excluded_folders
        .retain(|excluded| !is_within(excluded, &folder) && !is_within(&folder, excluded));
    data.version = CACHE_VERSION;

    let (tracks, folder_paths, cue_mtimes) = scan_folders(
        &app,
        &data.folders,
        &data.excluded_folders,
        &data.tracks,
        &data.cue_mtimes,
        false,
    )
    .await?;
    Ok(commit(&state, data, tracks, folder_paths, cue_mtimes))
}

/// Rescan the configured roots, reusing unchanged files unless `force` asks for
/// a full metadata re-read.
async fn scan_current(
    app: &AppHandle,
    state: &LibraryState,
    force: bool,
) -> Result<LibraryData, String> {
    let data = state.data.lock().unwrap().clone();
    if data.folders.is_empty() {
        return Ok(data);
    }
    let empty_mtimes: HashMap<String, u64> = HashMap::new();
    let (cached_tracks, cached_mtimes): (&[Track], &HashMap<String, u64>) = if force {
        (&[], &empty_mtimes)
    } else {
        (&data.tracks, &data.cue_mtimes)
    };
    let (tracks, folder_paths, cue_mtimes) = scan_folders(
        app,
        &data.folders,
        &data.excluded_folders,
        cached_tracks,
        cached_mtimes,
        force,
    )
    .await?;
    Ok(commit(state, data, tracks, folder_paths, cue_mtimes))
}

#[tauri::command]
pub async fn rescan_library(
    app: AppHandle,
    state: State<'_, LibraryState>,
) -> Result<LibraryData, String> {
    scan_current(&app, &state, false).await
}

/// Ignore the cache and re-read every file. Used from settings when the index
/// is suspect or metadata changed without a size/mtime change.
#[tauri::command]
pub async fn rebuild_library(
    app: AppHandle,
    state: State<'_, LibraryState>,
) -> Result<LibraryData, String> {
    scan_current(&app, &state, true).await
}

#[tauri::command]
pub async fn remove_library_folder(
    app: AppHandle,
    state: State<'_, LibraryState>,
    folder: String,
) -> Result<LibraryData, String> {
    let folder = normalize_dir(&folder);
    if folder.is_empty() {
        return Err("文件夹路径为空".to_string());
    }
    let mut data = state.data.lock().unwrap().clone();
    let is_root = data
        .folders
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&folder));
    if is_root {
        data.folders
            .retain(|existing| !existing.eq_ignore_ascii_case(&folder));
        // A removed root may be re-added later; drop old subtree exclusions.
        data.excluded_folders
            .retain(|excluded| !is_within(excluded, &folder));
    } else {
        let belongs = data
            .folders
            .iter()
            .any(|root| is_within(&folder, root));
        if !belongs {
            return Err("该文件夹不属于当前曲库".to_string());
        }
        if !data
            .excluded_folders
            .iter()
            .any(|excluded| excluded.eq_ignore_ascii_case(&folder))
        {
            data.excluded_folders.push(folder.clone());
        }
    }
    data.tracks
        .retain(|track| !is_within(&track.folder, &folder) && !is_within(&track.path, &folder));
    data.folder_paths
        .retain(|path| !is_within(path, &folder));
    // Drop cached sheet mtimes for paths that no longer belong to the library;
    // keeping them would let a re-added folder skip a needed reparse.
    data.cue_mtimes.retain(|path, _| {
        data.folders.iter().any(|root| is_within(path, root))
            && !is_excluded(Path::new(path), &data.excluded_folders)
    });
    data.scanned_at = now_secs();
    *state.data.lock().unwrap() = data.clone();
    save_cache_async(&state, &data);
    let _ = app.emit(
        "library:scan-progress",
        ScanProgress {
            scanned: 0,
            total: 0,
            reused: 0,
            folder,
            phase: "done",
        },
    );
    Ok(data)
}

/// Read embedded cover art, falling back to common sidecar image names.
#[tauri::command]
pub fn get_cover(path: String) -> Result<Option<CoverData>, String> {
    let file = Path::new(&path);
    if !file.is_file() {
        return Ok(None);
    }

    if let Ok(tagged) = lofty::read_from_path(file) {
        if let Some(tag) = tagged.primary_tag().or_else(|| tagged.first_tag()) {
            if let Some(picture) = tag.pictures().first() {
                let data = picture.data();
                if !data.is_empty() && data.len() <= MAX_COVER_BYTES {
                    let mime = picture
                        .mime_type()
                        .map(|mime| mime.as_str().to_string())
                        .filter(|mime| mime.starts_with("image/"))
                        .unwrap_or_else(|| sniff_image_mime(data).to_string());
                    return Ok(Some(CoverData {
                        data_url: format!("data:{mime};base64,{}", BASE64.encode(data)),
                        mime,
                        source: "embedded",
                    }));
                }
            }
        }
    }

    let Some(directory) = file.parent() else {
        return Ok(None);
    };
    let Ok(entries) = fs::read_dir(directory) else {
        return Ok(None);
    };

    // Lower-cased file name -> real path, so matching works regardless of case.
    let mut images: Vec<(String, PathBuf)> = Vec::new();
    for entry in entries.filter_map(Result::ok) {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(ext) = extension(&path) else {
            continue;
        };
        if !IMAGE_EXTENSIONS.contains(&ext.as_str()) {
            continue;
        }
        if let Some(name) = path.file_name().and_then(|name| name.to_str()) {
            images.push((name.to_lowercase(), path));
        }
    }

    let stem = file
        .file_stem()
        .and_then(|stem| stem.to_str())
        .unwrap_or_default()
        .to_lowercase();
    let mut wanted: Vec<String> = vec![stem];
    wanted.extend(
        ["cover", "folder", "front", "album", "artwork"]
            .iter()
            .map(|name| name.to_string()),
    );

    for name in wanted {
        for ext in IMAGE_EXTENSIONS {
            let candidate_name = format!("{name}.{ext}");
            if let Some((_, path)) = images.iter().find(|(image, _)| *image == candidate_name) {
                if let Ok(data) = fs::read(path) {
                    if data.is_empty() || data.len() > MAX_COVER_BYTES {
                        continue;
                    }
                    let mime = image_mime(&path).to_string();
                    return Ok(Some(CoverData {
                        data_url: format!("data:{mime};base64,{}", BASE64.encode(data)),
                        mime,
                        source: "sidecar",
                    }));
                }
            }
        }
    }

    Ok(None)
}

/// Load lyrics from `<song>.lrc` first, then from the file's tags.
#[tauri::command]
pub fn get_lyrics(path: String) -> Result<Option<LyricsData>, String> {
    let file = Path::new(&path);
    if !file.is_file() {
        return Ok(None);
    }

    // Prefer a sidecar whose stem matches the audio file (case-insensitive).
    if let Some(directory) = file.parent() {
        let stem = file
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or_default()
            .to_lowercase();
        if let Ok(entries) = fs::read_dir(directory) {
            for entry in entries.filter_map(Result::ok) {
                let candidate = entry.path();
                if !candidate.is_file() {
                    continue;
                }
                if extension(&candidate).as_deref() != Some("lrc") {
                    continue;
                }
                let candidate_stem = candidate
                    .file_stem()
                    .and_then(|stem| stem.to_str())
                    .unwrap_or_default()
                    .to_lowercase();
                if candidate_stem == stem {
                    if let Ok(bytes) = fs::read(&candidate) {
                        return Ok(Some(LyricsData {
                            source: "sidecar",
                            text: decode_text(&bytes),
                        }));
                    }
                }
            }
        }
    }

    if let Ok(tagged) = lofty::read_from_path(file) {
        for tag in tagged.tags() {
            let text = tag
                .get_string(ItemKey::Lyrics)
                .or_else(|| tag.get_string(ItemKey::UnsyncLyrics));
            if let Some(text) = text {
                if !text.trim().is_empty() {
                    return Ok(Some(LyricsData {
                        source: "embedded",
                        text: text.to_string(),
                    }));
                }
            }
        }
    }

    Ok(None)
}

/// Raw tag values for the tag editor.
#[tauri::command]
pub async fn get_editable_tags(
    state: State<'_, LibraryState>,
    path: String,
) -> Result<EditableTags, String> {
    {
        let data = state.data.lock().map_err(|_| "曲库缓存被占用".to_string())?;
        if data
            .tracks
            .iter()
            .any(|track| track.path.eq_ignore_ascii_case(&path) && track.cue.is_some())
        {
            return Err("CUE 分轨的标签来自 .cue 文件，暂不支持直接编辑".to_string());
        }
    }

    let file = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || crate::tags::read_editable(&file))
        .await
        .map_err(|error| format!("读取标签失败：{error}"))?
}

/// Preview an image that is about to be embedded as cover art.
#[tauri::command]
pub async fn tag_cover_preview(path: String) -> Result<String, String> {
    let file = PathBuf::from(path);
    tauri::async_runtime::spawn_blocking(move || crate::tags::image_data_url(&file))
        .await
        .map_err(|error| format!("读取封面失败：{error}"))?
}

/// Write edited metadata back to the audio file and refresh the cached track.
#[tauri::command]
pub async fn update_track_tags(
    state: State<'_, LibraryState>,
    update: TagUpdate,
) -> Result<Track, String> {
    let folder = {
        let data = state.data.lock().map_err(|_| "曲库缓存被占用".to_string())?;
        let track = data
            .tracks
            .iter()
            .find(|track| track.path.eq_ignore_ascii_case(&update.path))
            .ok_or_else(|| "曲目不在当前曲库中".to_string())?;
        if track.cue.is_some() {
            return Err("CUE 分轨的标签来自 .cue 文件，暂不支持直接编辑".to_string());
        }
        track.folder.clone()
    };

    let path = PathBuf::from(&update.path);
    let refreshed = tauri::async_runtime::spawn_blocking(move || {
        crate::tags::write_tags(&update)?;
        Ok::<Track, String>(read_track(&path, &folder))
    })
    .await
    .map_err(|error| format!("保存标签失败：{error}"))??;

    {
        let mut data = state.data.lock().map_err(|_| "曲库缓存被占用".to_string())?;
        if let Some(track) = data
            .tracks
            .iter_mut()
            .find(|track| track.id == refreshed.id)
        {
            *track = refreshed.clone();
        } else {
            data.tracks.push(refreshed.clone());
        }
        data.version = CACHE_VERSION;
        save_cache_async(&state, &data);
    }

    Ok(refreshed)
}

/// One file that survived preflight checks and can be written.
struct BatchCandidate {
    path: String,
    folder: String,
    /// Assigned only when the patch asks for track renumbering.
    track_no: Option<u32>,
}

/// Classify the requested paths before touching any file: missing tracks fail,
/// CUE virtual tracks are skipped (their tags live in the `.cue` sheet), and
/// duplicates collapse to the first occurrence. Renumbering is based on this
/// filtered order so skipped rows do not consume a track number.
fn plan_batch(
    data: &LibraryData,
    paths: &[String],
    renumber: bool,
) -> (Vec<BatchCandidate>, Vec<BatchSkipped>, Vec<BatchFailed>) {
    let mut seen = HashSet::new();
    let mut candidates: Vec<BatchCandidate> = Vec::new();
    let mut skipped = Vec::new();
    let mut failed = Vec::new();

    for path in paths {
        if !seen.insert(path_key(Path::new(path))) {
            continue;
        }
        match data
            .tracks
            .iter()
            .find(|track| track.path.eq_ignore_ascii_case(path))
        {
            None => failed.push(BatchFailed {
                path: path.clone(),
                error: "曲目不在当前曲库中".to_string(),
            }),
            Some(track) if track.cue.is_some() => skipped.push(BatchSkipped {
                path: path.clone(),
                reason: "CUE 分轨的标签来自 .cue 文件，暂不支持批量编辑".to_string(),
            }),
            Some(track) => candidates.push(BatchCandidate {
                path: track.path.clone(),
                folder: track.folder.clone(),
                track_no: None,
            }),
        }
    }

    if renumber {
        for (index, candidate) in candidates.iter_mut().enumerate() {
            candidate.track_no = Some(index as u32 + 1);
        }
    }

    (candidates, skipped, failed)
}

/// Write every candidate sequentially (parallel writes would fight over the
/// same disk); one bad file never aborts the batch.
fn write_batch(
    app: AppHandle,
    candidates: Vec<BatchCandidate>,
    patch: BatchTagPatch,
) -> (Vec<Track>, bool, Vec<BatchSkipped>, Vec<BatchFailed>) {
    let total = candidates.len();
    let mut processed = 0usize;
    let mut updated = Vec::new();
    let mut skipped = Vec::new();
    let mut failed = Vec::new();

    let cover = match &patch.cover {
        None | Some(CoverUpdate::Keep) => crate::tags::BatchCover::Keep,
        Some(CoverUpdate::Clear) => crate::tags::BatchCover::Clear,
        Some(CoverUpdate::Set { path }) => match crate::tags::prepare_cover(Path::new(path)) {
            Ok(prepared) => crate::tags::BatchCover::Set(prepared),
            Err(error) => {
                for candidate in candidates {
                    failed.push(BatchFailed {
                        path: candidate.path,
                        error: error.clone(),
                    });
                }
                return (updated, false, skipped, failed);
            }
        },
    };

    let mut cancelled = false;
    let mut last_emit = Instant::now();
    for (index, candidate) in candidates.iter().enumerate() {
        if app
            .state::<LibraryState>()
            .batch_cancel
            .load(Ordering::SeqCst)
        {
            cancelled = true;
            break;
        }
        processed = index + 1;

        let path = Path::new(&candidate.path);
        let editable = match crate::tags::read_editable(path) {
            Ok(editable) => editable,
            Err(error) => {
                failed.push(BatchFailed {
                    path: candidate.path.clone(),
                    error,
                });
                continue;
            }
        };
        if !editable.can_write {
            skipped.push(BatchSkipped {
                path: candidate.path.clone(),
                reason: "文件只读，或该格式不支持写入标签".to_string(),
            });
            continue;
        }

        let update = crate::tags::apply_batch_patch(path, &editable, &patch, candidate.track_no);
        match crate::tags::write_tags_with_cover(&update, cover.clone()) {
            Ok(()) => updated.push(read_track(path, &candidate.folder)),
            Err(error) => failed.push(BatchFailed {
                path: candidate.path.clone(),
                error,
            }),
        }

        if index % 10 == 9 || last_emit.elapsed().as_millis() >= 300 {
            last_emit = Instant::now();
            let _ = app.emit(
                "tags:batch-progress",
                BatchTagProgress {
                    done: processed,
                    total,
                    current: candidate.path.clone(),
                },
            );
        }
    }

    let _ = app.emit(
        "tags:batch-progress",
        BatchTagProgress {
            done: if cancelled { processed } else { total },
            total,
            current: String::new(),
        },
    );

    (updated, cancelled, skipped, failed)
}

/// Cooperative cancellation flag for the running batch.
#[tauri::command]
pub fn cancel_batch_tags(state: State<'_, LibraryState>) {
    state.batch_cancel.store(true, Ordering::SeqCst);
}

/// Apply a partial tag patch to many files at once.
///
/// Fields absent from `patch` stay untouched. Files are written sequentially;
/// CUE virtual tracks and unwritable files are reported as skipped, and a
/// failure on one file does not stop the others.
#[tauri::command]
pub async fn batch_update_tracks(
    app: AppHandle,
    state: State<'_, LibraryState>,
    paths: Vec<String>,
    patch: BatchTagPatch,
) -> Result<BatchTagResult, String> {
    state.batch_cancel.store(false, Ordering::SeqCst);

    let (candidates, mut skipped, mut failed) = {
        let data = state.data.lock().map_err(|_| "曲库缓存被占用".to_string())?;
        plan_batch(&data, &paths, patch.renumber_tracks)
    };

    let app_for_task = app.clone();
    let (updated, cancelled, skipped_extra, failed_extra) = if candidates.is_empty() {
        (Vec::new(), false, Vec::new(), Vec::new())
    } else {
        tauri::async_runtime::spawn_blocking(move || write_batch(app_for_task, candidates, patch))
            .await
            .map_err(|error| format!("批量写入失败：{error}"))?
    };
    skipped.extend(skipped_extra);
    failed.extend(failed_extra);

    if !updated.is_empty() {
        let mut data = state.data.lock().map_err(|_| "曲库缓存被占用".to_string())?;
        for track in &updated {
            if let Some(existing) = data.tracks.iter_mut().find(|item| item.id == track.id) {
                *existing = track.clone();
            }
        }
        data.version = CACHE_VERSION;
        save_cache_async(&state, &data);
    }

    Ok(BatchTagResult {
        updated,
        skipped,
        failed,
        cancelled,
    })
}

#[tauri::command]
pub fn app_info(app: tauri::AppHandle) -> crate::models::AppInfo {
    let version = app.package_info().version.to_string();
    crate::models::AppInfo {
        name: "MoonDot".to_string(),
        version,
        author: "归尘回梦".to_string(),
        license: "MIT".to_string(),
    }
}

fn sniff_image_mime(data: &[u8]) -> &'static str {
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        "image/jpeg"
    } else if data.starts_with(b"\x89PNG\r\n\x1a\n") {
        "image/png"
    } else if data.len() > 12 && &data[0..4] == b"RIFF" && &data[8..12] == b"WEBP" {
        "image/webp"
    } else if data.starts_with(b"GIF8") {
        "image/gif"
    } else if data.starts_with(b"BM") {
        "image/bmp"
    } else {
        "application/octet-stream"
    }
}

fn image_mime(path: &Path) -> &'static str {
    match extension(path).as_deref() {
        Some("png") => "image/png",
        Some("webp") => "image/webp",
        Some("gif") => "image/gif",
        Some("bmp") => "image/bmp",
        _ => "image/jpeg",
    }
}

fn decode_text(bytes: &[u8]) -> String {
    if let Some(rest) = bytes.strip_prefix(&[0xEF, 0xBB, 0xBF]) {
        return String::from_utf8_lossy(rest).into_owned();
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFF, 0xFE]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    if let Some(rest) = bytes.strip_prefix(&[0xFE, 0xFF]) {
        let units: Vec<u16> = rest
            .chunks_exact(2)
            .map(|pair| u16::from_be_bytes([pair[0], pair[1]]))
            .collect();
        return String::from_utf16_lossy(&units);
    }
    match std::str::from_utf8(bytes) {
        Ok(text) => text.to_string(),
        Err(_) => {
            let (decoded, _, _) = encoding_rs::GBK.decode(bytes);
            decoded.into_owned()
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU32, Ordering};
    use std::sync::Arc;
    use std::time::{Duration, Instant};

    static TEST_SEQ: AtomicU32 = AtomicU32::new(0);

    /// Unique, cleaned temp directory per test; the project has no tempfile dep.
    fn temp_dir(label: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "moondot-{label}-{}-{}",
            std::process::id(),
            TEST_SEQ.fetch_add(1, Ordering::Relaxed)
        ));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// Minimal 8 kHz mono PCM WAV so `lofty` has real properties to parse.
    fn write_wav(path: &Path, seconds: f64) {
        let sample_rate: u32 = 8_000;
        let samples = (sample_rate as f64 * seconds) as u32;
        let data_len = samples * 2;
        let mut bytes = Vec::with_capacity(44 + data_len as usize);
        bytes.extend_from_slice(b"RIFF");
        bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
        bytes.extend_from_slice(b"WAVEfmt ");
        bytes.extend_from_slice(&16u32.to_le_bytes());
        bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
        bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
        bytes.extend_from_slice(&sample_rate.to_le_bytes());
        bytes.extend_from_slice(&(sample_rate * 2).to_le_bytes());
        bytes.extend_from_slice(&2u16.to_le_bytes());
        bytes.extend_from_slice(&16u16.to_le_bytes());
        bytes.extend_from_slice(b"data");
        bytes.extend_from_slice(&data_len.to_le_bytes());
        bytes.resize(44 + data_len as usize, 0);
        fs::write(path, bytes).unwrap();
    }

    fn write_cue(path: &Path, audio_name: &str, titles: &[&str], step_seconds: u32) {
        let mut text = format!("FILE \"{audio_name}\" WAVE\n");
        for (index, title) in titles.iter().enumerate() {
            let start = index as u32 * step_seconds;
            text.push_str(&format!(
                "  TRACK {:02} AUDIO\n    TITLE \"{title}\"\n    INDEX 01 {:02}:{:02}:00\n",
                index + 1,
                start / 60,
                start % 60
            ));
        }
        fs::write(path, text).unwrap();
    }

    /// Run one scan through the real scan core and return the final reuse count.
    fn run_scan(
        folders: &[String],
        cached: &[Track],
        mtimes: &HashMap<String, u64>,
        force: bool,
    ) -> (Vec<Track>, HashMap<String, u64>, usize) {
        let reused = Arc::new(AtomicUsize::new(0));
        let reused_in = reused.clone();
        let (tracks, _folder_paths, next_mtimes) =
            scan_roots(folders, &[], cached, mtimes, force, move |progress| {
                if progress.phase == "done" {
                    reused_in.store(progress.reused, Ordering::Relaxed);
                }
            })
            .unwrap();
        (tracks, next_mtimes, reused.load(Ordering::Relaxed))
    }

    fn folder_list(dir: &Path) -> Vec<String> {
        vec![dir.to_string_lossy().to_string()]
    }

    fn cache_bytes(folder: &Path, scanned_at: u64) -> Vec<u8> {
        let value = serde_json::json!({
            "version": CACHE_VERSION,
            "folders": [folder.to_string_lossy()],
            "folderPaths": [],
            "excludedFolders": [],
            "tracks": [],
            "scannedAt": scanned_at
        });
        serde_json::to_vec(&value).unwrap()
    }

    #[test]
    fn cache_roundtrip_through_atomic_write() {
        let dir = temp_dir("cache-roundtrip");
        let cache = dir.join("library.json");
        write_cache_atomic(&cache, &cache_bytes(&dir, 42)).unwrap();

        let state = LibraryState::load(cache.clone());
        let data = state.data.lock().unwrap();
        assert_eq!(data.version, CACHE_VERSION);
        assert_eq!(data.scanned_at, 42);
        assert_eq!(data.folders, vec![dir.to_string_lossy().to_string()]);
        // A single write must not leave temp files behind.
        assert!(!temp_path(&cache).exists());
        assert!(!backup_path(&cache).exists());
    }

    #[test]
    fn load_recovers_from_backup_when_main_is_corrupt() {
        let dir = temp_dir("cache-recover");
        let cache = dir.join("library.json");
        let bytes = cache_bytes(&dir, 7);
        // Two writes: the second one copies the first good index to `.bak`.
        write_cache_atomic(&cache, &bytes).unwrap();
        write_cache_atomic(&cache, &bytes).unwrap();
        fs::write(&cache, b"{\"version\": 3, \"tracks\": [").unwrap();

        let state = LibraryState::load(cache.clone());
        let data = state.data.lock().unwrap();
        assert_eq!(data.version, CACHE_VERSION);
        assert_eq!(data.scanned_at, 7);
    }

    #[test]
    fn load_falls_back_to_default_when_both_files_are_corrupt() {
        let dir = temp_dir("cache-double-corrupt");
        let cache = dir.join("library.json");
        fs::write(&cache, b"not json").unwrap();
        fs::write(backup_path(&cache), b"not json either").unwrap();

        let state = LibraryState::load(cache.clone());
        let data = state.data.lock().unwrap();
        assert_eq!(data.version, CACHE_VERSION);
        assert!(data.tracks.is_empty());
    }

    #[test]
    fn version_three_cache_migrates_instead_of_rebuilding() {
        let dir = temp_dir("cache-v3");
        let cache = dir.join("library.json");
        let value = serde_json::json!({
            "version": 3,
            "folders": [dir.to_string_lossy()],
            "folderPaths": [],
            "excludedFolders": [],
            "tracks": [],
            "scannedAt": 9
        });
        fs::write(&cache, serde_json::to_vec(&value).unwrap()).unwrap();

        let state = LibraryState::load(cache);
        let data = state.data.lock().unwrap();
        assert_eq!(data.version, CACHE_VERSION);
        assert_eq!(data.scanned_at, 9);
        assert!(data.cue_mtimes.is_empty());
    }

    fn sample_track(path: &Path, title: &str, cue: Option<CueInfo>) -> Track {
        let (size, modified) = path
            .metadata()
            .map(|meta| (meta.len(), modified_secs(&meta)))
            .unwrap_or((0, 0));
        Track {
            id: match &cue {
                Some(cue) => format!("{}#cue={:.3}", path.to_string_lossy(), cue.start),
                None => path.to_string_lossy().to_string(),
            },
            path: path.to_string_lossy().to_string(),
            folder: path
                .parent()
                .map(|parent| parent.to_string_lossy().to_string())
                .unwrap_or_default(),
            title: title.to_string(),
            artist: "测试歌手".to_string(),
            album: "测试专辑".to_string(),
            album_artist: None,
            genre: None,
            year: None,
            track_no: Some(1),
            track_total: None,
            disc_no: None,
            disc_total: None,
            comment: None,
            duration: 100.0,
            sample_rate: None,
            bit_depth: None,
            bitrate: None,
            channels: None,
            format: "MP3".to_string(),
            lossless: false,
            size,
            modified,
            cue,
        }
    }

    fn sample_cue_group(dir: &Path, audio: &Path, modified: u64) -> CueGroup {
        CueGroup {
            cue_path: dir.join("album.cue"),
            folder: dir.to_string_lossy().to_string(),
            modified,
            sheet: cue::CueSheet {
                title: "新专辑".to_string(),
                performer: "新歌手".to_string(),
                year: Some(2024),
                genre: None,
                entries: vec![cue::CueEntry {
                    audio_path: audio.to_path_buf(),
                    number: 1,
                    title: "新标题".to_string(),
                    performer: String::new(),
                    start: 0.0,
                }],
            },
        }
    }

    #[test]
    fn plain_track_is_reused_only_while_file_is_unchanged() {
        let dir = temp_dir("incremental-plain");
        let file = dir.join("song.mp3");
        fs::write(&file, b"abc").unwrap();
        let mut cached = HashMap::new();
        cached.insert(path_key(&file), sample_track(&file, "缓存标题", None));
        assert_eq!(
            cached_track_for(&cached, &file).map(|track| track.title),
            Some("缓存标题".to_string())
        );

        // Appending bytes changes the size, so the cache must not be reused.
        fs::write(&file, b"abcdef").unwrap();
        assert!(cached_track_for(&cached, &file).is_none());
    }

    #[test]
    fn cue_tracks_are_reused_when_sheet_is_unchanged() {
        let dir = temp_dir("incremental-cue-reuse");
        let audio = dir.join("album.flac");
        fs::write(&audio, b"audio").unwrap();
        let group = sample_cue_group(&dir, &audio, 100);
        let cached = sample_track(
            &audio,
            "缓存里的标题",
            Some(CueInfo {
                cue_path: group.cue_path.to_string_lossy().to_string(),
                start: 0.0,
                end: 100.0,
            }),
        );
        let mut mtimes = HashMap::new();
        mtimes.insert(path_key(&group.cue_path), 100);

        let (tracks, referenced, next_mtimes, reused) =
            build_cue_tracks(&[group], &[cached], &mtimes, false);
        assert_eq!(reused, 1);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "缓存里的标题");
        assert!(referenced.contains(&path_key(&audio)));
        assert_eq!(next_mtimes.get(&path_key(&dir.join("album.cue"))), Some(&100));
    }

    #[test]
    fn cue_tracks_are_rebuilt_when_sheet_changes() {
        let dir = temp_dir("incremental-cue-rebuild");
        let audio = dir.join("album.flac");
        fs::write(&audio, b"audio").unwrap();
        let group = sample_cue_group(&dir, &audio, 200);
        let cached = sample_track(
            &audio,
            "缓存里的标题",
            Some(CueInfo {
                cue_path: group.cue_path.to_string_lossy().to_string(),
                start: 0.0,
                end: 100.0,
            }),
        );
        let mut mtimes = HashMap::new();
        mtimes.insert(path_key(&group.cue_path), 100);

        let (tracks, _referenced, next_mtimes, reused) =
            build_cue_tracks(&[group], &[cached], &mtimes, false);
        assert_eq!(reused, 0);
        assert_eq!(tracks.len(), 1);
        assert_eq!(tracks[0].title, "新标题");
        assert_eq!(next_mtimes.get(&path_key(&dir.join("album.cue"))), Some(&200));
    }

    #[test]
    fn scan_reuses_unchanged_files_and_picks_up_changes() {
        let dir = temp_dir("scan-incremental");
        write_wav(&dir.join("a.wav"), 1.0);
        write_wav(&dir.join("b.wav"), 1.0);
        let folders = folder_list(&dir);
        let empty_mtimes = HashMap::new();

        let (first, mtimes, reused) = run_scan(&folders, &[], &empty_mtimes, false);
        assert_eq!(first.len(), 2);
        assert_eq!(reused, 0);

        // Second pass: both files are byte-identical, so nothing is parsed.
        let (second, mtimes, reused) = run_scan(&folders, &first, &mtimes, false);
        assert_eq!(second.len(), 2);
        assert_eq!(reused, 2);

        // A new file is parsed while the existing two stay cached.
        write_wav(&dir.join("c.wav"), 1.0);
        let (third, mtimes, reused) = run_scan(&folders, &second, &mtimes, false);
        assert_eq!(third.len(), 3);
        assert_eq!(reused, 2);

        // A deleted file drops out; the remaining ones are still reused.
        fs::remove_file(dir.join("a.wav")).unwrap();
        let (fourth, mtimes, reused) = run_scan(&folders, &third, &mtimes, false);
        assert_eq!(fourth.len(), 2);
        assert_eq!(reused, 2);

        // Forced rebuild ignores the cache entirely.
        let (forced, _mtimes, reused) = run_scan(&folders, &fourth, &mtimes, true);
        assert_eq!(forced.len(), 2);
        assert_eq!(reused, 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn scan_reuses_cue_tracks_until_the_sheet_changes() {
        let dir = temp_dir("scan-cue-incremental");
        let audio = dir.join("album.wav");
        let cue = dir.join("album.cue");
        write_wav(&audio, 5.0);
        write_cue(&cue, "album.wav", &["第一轨", "第二轨"], 2);
        let folders = folder_list(&dir);
        let empty_mtimes = HashMap::new();

        let (first, mtimes, reused) = run_scan(&folders, &[], &empty_mtimes, false);
        assert_eq!(first.len(), 2);
        assert_eq!(reused, 0);
        let first_id = first[0].id.clone();

        // Unchanged sheet: virtual tracks come straight from the cache.
        let (second, mtimes, reused) = run_scan(&folders, &first, &mtimes, false);
        assert_eq!(second.len(), 2);
        assert_eq!(reused, 2);
        assert_eq!(second[0].id, first_id);

        // Touching the sheet (new mtime) forces a reparse of the whole group.
        write_cue(&cue, "album.wav", &["新第一轨", "新第二轨"], 2);
        let future = SystemTime::now() + Duration::from_secs(60);
        fs::File::options()
            .write(true)
            .open(&cue)
            .unwrap()
            .set_modified(future)
            .unwrap();
        let (third, mtimes, reused) = run_scan(&folders, &second, &mtimes, false);
        assert_eq!(third.len(), 2);
        assert_eq!(reused, 0);
        assert_eq!(third[0].title, "新第一轨");

        // Changing the referenced audio also invalidates the cached tracks.
        fs::write(&audio, b"changed audio bytes").unwrap();
        let (_fourth, _mtimes, reused) = run_scan(&folders, &third, &mtimes, false);
        assert_eq!(reused, 0);

        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn load_ignores_leftover_temp_file_after_interrupted_write() {
        let dir = temp_dir("cache-tmp-leftover");
        let cache = dir.join("library.json");
        write_cache_atomic(&cache, &cache_bytes(&dir, 11)).unwrap();
        // A crash between "write tmp" and "rename" leaves the temp file behind;
        // the previous good index must still load unchanged.
        fs::write(temp_path(&cache), b"{\"version\": 4, \"tracks\": [").unwrap();

        let state = LibraryState::load(cache);
        let data = state.data.lock().unwrap();
        assert_eq!(data.scanned_at, 11);
    }

    /// Same benchmark against a real folder; set `MOONDOT_BENCH_FOLDER`.
    #[test]
    #[ignore = "manual timing benchmark; needs MOONDOT_BENCH_FOLDER"]
    fn incremental_scan_real_folder() {
        let Ok(folder) = std::env::var("MOONDOT_BENCH_FOLDER") else {
            println!("MOONDOT_BENCH_FOLDER 未设置，跳过");
            return;
        };
        if !Path::new(&folder).is_dir() {
            println!("MOONDOT_BENCH_FOLDER 不存在：{folder}");
            return;
        }
        let folders = vec![folder];
        let empty_mtimes = HashMap::new();

        let start = Instant::now();
        let (first, mtimes, reused) = run_scan(&folders, &[], &empty_mtimes, false);
        let full_scan = start.elapsed();
        assert_eq!(reused, 0);

        let start = Instant::now();
        let (second, _mtimes, reused) = run_scan(&folders, &first, &mtimes, false);
        let incremental_scan = start.elapsed();
        assert_eq!(second.len(), first.len());
        assert_eq!(reused, first.len());

        println!(
            "real folder {:?}: {} tracks | full scan: {full_scan:?} | incremental scan: {incremental_scan:?} | speedup: {:.1}x",
            folders[0],
            first.len(),
            full_scan.as_secs_f64() / incremental_scan.as_secs_f64()
        );
    }

    /// Manual timing check for the roadmap's incremental-scan target.
    ///
    /// Run with:
    /// `cargo test --lib incremental_scan_benchmark_10k -- --ignored --nocapture`
    #[test]
    #[ignore = "manual timing benchmark"]
    fn incremental_scan_benchmark_10k() {
        let dir = temp_dir("bench-10k");
        let count = 10_000;
        for index in 0..count {
            write_wav(&dir.join(format!("track-{index:05}.wav")), 0.05);
        }
        let folders = folder_list(&dir);
        let empty_mtimes = HashMap::new();

        let start = Instant::now();
        let (first, mtimes, reused) = run_scan(&folders, &[], &empty_mtimes, false);
        let full_scan = start.elapsed();
        assert_eq!(first.len(), count);
        assert_eq!(reused, 0);

        let start = Instant::now();
        let (second, _mtimes, reused) = run_scan(&folders, &first, &mtimes, false);
        let incremental_scan = start.elapsed();
        assert_eq!(second.len(), count);
        assert_eq!(reused, count);

        println!(
            "full scan: {full_scan:?} | incremental scan: {incremental_scan:?} | speedup: {:.1}x | reused: {reused}/{count}",
            full_scan.as_secs_f64() / incremental_scan.as_secs_f64()
        );
        let _ = fs::remove_dir_all(&dir);
    }

    fn batch_track(id: &str, path: &str, cue: bool) -> Track {
        let mut value = serde_json::json!({
            "id": id,
            "path": path,
            "folder": "C:\\music",
            "title": "标题",
            "artist": "艺术家",
            "album": "专辑",
            "duration": 1.0,
            "format": "WAV",
            "lossless": true,
            "size": 10,
            "modified": 1
        });
        if cue {
            value["cue"] = serde_json::json!({
                "cuePath": "C:\\music\\a.cue",
                "start": 0.0,
                "end": 1.0
            });
        }
        serde_json::from_value(value).unwrap()
    }

    fn batch_data(tracks: Vec<Track>) -> LibraryData {
        LibraryData {
            version: CACHE_VERSION,
            folders: vec!["C:\\music".to_string()],
            tracks,
            ..Default::default()
        }
    }

    #[test]
    fn batch_plan_skips_cue_and_missing_tracks() {
        let data = batch_data(vec![
            batch_track("C:\\music\\a.wav", "C:\\music\\a.wav", false),
            batch_track("C:\\music\\c.wav#cue=0.000", "C:\\music\\c.wav", true),
        ]);
        let paths = vec![
            "c:\\music\\A.WAV".to_string(),
            "C:\\music\\a.wav".to_string(), // duplicate collapses to one candidate
            "C:\\music\\c.wav".to_string(), // CUE virtual track is skipped
            "C:\\music\\missing.wav".to_string(),
        ];

        let (candidates, skipped, failed) = plan_batch(&data, &paths, false);

        assert_eq!(candidates.len(), 1);
        assert_eq!(candidates[0].path, "C:\\music\\a.wav");
        assert_eq!(skipped.len(), 1);
        assert!(skipped[0].path.eq_ignore_ascii_case("C:\\music\\c.wav"));
        assert_eq!(failed.len(), 1);
        assert!(failed[0].path.ends_with("missing.wav"));
    }

    #[test]
    fn batch_plan_renumbers_only_actionable_tracks() {
        let data = batch_data(vec![
            batch_track("C:\\music\\a.wav", "C:\\music\\a.wav", false),
            batch_track("C:\\music\\b.wav", "C:\\music\\b.wav", false),
            batch_track("C:\\music\\c.wav#cue=0.000", "C:\\music\\c.wav", true),
        ]);
        let paths = vec![
            "C:\\music\\b.wav".to_string(),
            "C:\\music\\c.wav".to_string(),
            "C:\\music\\a.wav".to_string(),
        ];

        let (candidates, _skipped, _failed) = plan_batch(&data, &paths, true);

        assert_eq!(candidates.len(), 2);
        assert_eq!(candidates[0].path, "C:\\music\\b.wav");
        assert_eq!(candidates[0].track_no, Some(1));
        assert_eq!(candidates[1].path, "C:\\music\\a.wav");
        assert_eq!(candidates[1].track_no, Some(2));
    }
}
