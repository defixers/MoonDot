//! Library scanning, metadata extraction and the on-disk library cache.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use std::time::{SystemTime, UNIX_EPOCH};

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use lofty::prelude::*;
use lofty::tag::ItemKey;
use rayon::prelude::*;
use serde_json;
use tauri::{AppHandle, Emitter, State};
use walkdir::WalkDir;

use crate::models::{
    LibraryData, LyricsData, ScanProgress, Track, CoverData, AUDIO_EXTENSIONS,
};

const CACHE_VERSION: u32 = 1;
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
}

impl LibraryState {
    pub fn load(cache_path: PathBuf) -> Self {
        let data = fs::read(&cache_path)
            .ok()
            .and_then(|bytes| serde_json::from_slice::<LibraryData>(&bytes).ok())
            .filter(|data| data.version == CACHE_VERSION)
            .unwrap_or_default();
        Self {
            data: Mutex::new(data),
            cache_path,
        }
    }
}

fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn save_cache_async(state: &LibraryState, data: &LibraryData) {
    let cache_path = state.cache_path.clone();
    let bytes = match serde_json::to_vec(data) {
        Ok(bytes) => bytes,
        Err(_) => return,
    };
    tauri::async_runtime::spawn_blocking(move || {
        if let Some(parent) = cache_path.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(cache_path, bytes);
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
fn discover_files(folders: &[String]) -> Vec<(PathBuf, String)> {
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
            if !is_audio(path) {
                continue;
            }
            let key = path.to_string_lossy().to_lowercase();
            if seen.insert(key) {
                files.push((path.to_path_buf(), folder.clone()));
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
        disc_no: None,
        duration: 0.0,
        sample_rate: None,
        bit_depth: None,
        bitrate: None,
        channels: None,
        format: ext.to_uppercase(),
        lossless: LOSSLESS_EXTENSIONS.contains(&ext.as_str()),
        size: 0,
        modified: 0,
    };

    if let Ok(meta) = path.metadata() {
        track.size = meta.len();
        track.modified = meta
            .modified()
            .ok()
            .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
            .map(|d| d.as_secs())
            .unwrap_or(0);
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
            track.disc_no = tag.disk();
        }
    }

    if track.duration <= 0.0 {
        if let Some(duration) = crate::ffmpeg::probe_duration(path) {
            track.duration = duration;
        }
    }

    track
}

async fn scan_folders(app: &AppHandle, folders: &[String]) -> Result<Vec<Track>, String> {
    // Quick validation: at least one folder has to be usable.
    let usable: Vec<String> = folders
        .iter()
        .filter(|folder| Path::new(folder.as_str()).is_dir())
        .cloned()
        .collect();
    if usable.is_empty() {
        return Err("没有可扫描的文件夹，请检查文件夹是否仍然存在".to_string());
    }

    let files = discover_files(&usable);
    let total = files.len();
    let _ = app.emit(
        "library:scan-progress",
        ScanProgress {
            scanned: 0,
            total,
            folder: usable.first().cloned().unwrap_or_default(),
            phase: "scanning",
        },
    );

    let scanned = AtomicUsize::new(0);
    let mut tracks: Vec<Track> = files
        .par_iter()
        .map(|(path, folder)| {
            let track = read_track(path, folder);
            let done = scanned.fetch_add(1, Ordering::Relaxed) + 1;
            if done % 25 == 0 || done == total {
                let _ = app.emit(
                    "library:scan-progress",
                    ScanProgress {
                        scanned: done,
                        total,
                        folder: folder.clone(),
                        phase: "scanning",
                    },
                );
            }
            track
        })
        .collect();

    sort_tracks(&mut tracks);
    let _ = app.emit(
        "library:scan-progress",
        ScanProgress {
            scanned: total,
            total,
            folder: usable.first().cloned().unwrap_or_default(),
            phase: "done",
        },
    );
    Ok(tracks)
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
) -> LibraryData {
    data.tracks = tracks;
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
    if data
        .folders
        .iter()
        .any(|existing| existing.eq_ignore_ascii_case(&folder))
    {
        return Ok(data);
    }
    data.folders.push(folder);
    data.version = CACHE_VERSION;

    let tracks = scan_folders(&app, &data.folders).await?;
    Ok(commit(&state, data, tracks))
}

#[tauri::command]
pub async fn rescan_library(
    app: AppHandle,
    state: State<'_, LibraryState>,
) -> Result<LibraryData, String> {
    let data = state.data.lock().unwrap().clone();
    if data.folders.is_empty() {
        return Ok(data);
    }
    let tracks = scan_folders(&app, &data.folders).await?;
    Ok(commit(&state, data, tracks))
}

#[tauri::command]
pub async fn remove_library_folder(
    app: AppHandle,
    state: State<'_, LibraryState>,
    folder: String,
) -> Result<LibraryData, String> {
    let folder = normalize_dir(&folder);
    let mut data = state.data.lock().unwrap().clone();
    data.folders
        .retain(|existing| !existing.eq_ignore_ascii_case(&folder));
    data.tracks
        .retain(|track| !track.folder.eq_ignore_ascii_case(&folder));
    data.scanned_at = now_secs();
    *state.data.lock().unwrap() = data.clone();
    save_cache_async(&state, &data);
    let _ = app.emit(
        "library:scan-progress",
        ScanProgress {
            scanned: 0,
            total: 0,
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
