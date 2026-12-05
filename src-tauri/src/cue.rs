//! Minimal CUE sheet parser for album-image libraries.
//!
//! A CUE sheet describes virtual tracks inside one or more audio files. We do
//! not split or transcode anything: every entry keeps pointing at the original
//! file and carries its own start/end offsets. The audio engine seeks to the
//! offset and stops after the virtual track's duration.

use std::path::{Path, PathBuf};

#[derive(Debug, Clone, PartialEq)]
pub struct CueEntry {
    /// Resolved path to the audio file this entry belongs to.
    pub audio_path: PathBuf,
    pub number: u32,
    pub title: String,
    pub performer: String,
    pub start: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct CueSheet {
    pub title: String,
    pub performer: String,
    pub year: Option<u32>,
    pub genre: Option<String>,
    pub entries: Vec<CueEntry>,
}

#[derive(Default)]
struct TrackBuilder {
    number: u32,
    title: String,
    performer: String,
    audio_path: Option<PathBuf>,
    start: Option<f64>,
}

/// Parse a CUE sheet. `cue_dir` is used to resolve relative `FILE` paths.
pub fn parse(text: &str, cue_dir: &Path) -> Result<CueSheet, String> {
    let mut sheet = CueSheet::default();
    let mut current_file: Option<PathBuf> = None;
    let mut current_track: Option<TrackBuilder> = None;
    let mut saw_command = false;

    let flush = |track: &mut Option<TrackBuilder>, sheet: &mut CueSheet| {
        let Some(builder) = track.take() else {
            return;
        };
        let Some(audio_path) = builder.audio_path else {
            return;
        };
        let Some(start) = builder.start else {
            return;
        };
        sheet.entries.push(CueEntry {
            audio_path,
            number: builder.number,
            title: builder.title.trim().to_string(),
            performer: builder.performer.trim().to_string(),
            start,
        });
    };

    for raw_line in text.trim_start_matches('\u{feff}').lines() {
        let line = raw_line.trim();
        if line.is_empty() || line.starts_with(';') {
            continue;
        }
        let Some((command, value)) = split_command(line) else {
            continue;
        };
        saw_command = true;

        match command.as_str() {
            "FILE" => {
                flush(&mut current_track, &mut sheet);
                current_file = Some(resolve_file(cue_dir, &file_token(&value)));
            }
            "TRACK" => {
                flush(&mut current_track, &mut sheet);
                let number = value
                    .split_whitespace()
                    .next()
                    .and_then(|number| number.parse::<u32>().ok())
                    .unwrap_or(0);
                current_track = Some(TrackBuilder {
                    number,
                    audio_path: current_file.clone(),
                    ..TrackBuilder::default()
                });
            }
            "TITLE" => {
                let value = unquote(&value);
                match current_track.as_mut() {
                    Some(track) => track.title = value,
                    None => sheet.title = value,
                }
            }
            "PERFORMER" => {
                let value = unquote(&value);
                match current_track.as_mut() {
                    Some(track) => track.performer = value,
                    None => sheet.performer = value,
                }
            }
            "INDEX" => {
                let mut parts = value.split_whitespace();
                let index = parts.next().and_then(|part| part.parse::<u32>().ok());
                let time = parts.next().and_then(parse_time);
                if let (Some(1), Some(time), Some(track)) = (index, time, current_track.as_mut()) {
                    track.start = Some(time);
                }
            }
            "REM" => {
                let mut parts = value.splitn(2, char::is_whitespace);
                let key = parts.next().unwrap_or_default().to_ascii_uppercase();
                let value = unquote(parts.next().unwrap_or_default().trim());
                match key.as_str() {
                    "DATE" => sheet.year = value.get(0..4).and_then(|year| year.parse().ok()),
                    "GENRE" => {
                        if !value.is_empty() {
                            sheet.genre = Some(value);
                        }
                    }
                    _ => {}
                }
            }
            _ => {}
        }
    }

    flush(&mut current_track, &mut sheet);
    if !saw_command || sheet.entries.is_empty() {
        return Err("CUE 文件中没有可用的分轨信息".to_string());
    }
    Ok(sheet)
}

/// Split a CUE command line into an upper-case command and the remainder.
fn split_command(line: &str) -> Option<(String, String)> {
    let mut parts = line.splitn(2, char::is_whitespace);
    let command = parts.next()?.to_ascii_uppercase();
    let value = parts.next().unwrap_or_default().trim().to_string();
    Some((command, value))
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 {
        if let Some(inner) = value.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) {
            return inner.to_string();
        }
        if let Some(inner) = value.strip_prefix('\'').and_then(|rest| rest.strip_suffix('\'')) {
            return inner.to_string();
        }
    }
    value.to_string()
}

/// The `FILE` value is followed by a format word (`WAVE`, `MP3`, ...); take
/// only the path token, including quoted paths with spaces.
fn file_token(value: &str) -> String {
    let value = value.trim();
    if let Some(rest) = value.strip_prefix('"') {
        if let Some(end) = rest.find('"') {
            return rest[..end].to_string();
        }
    }
    if let Some(rest) = value.strip_prefix('\'') {
        if let Some(end) = rest.find('\'') {
            return rest[..end].to_string();
        }
    }
    value.split_whitespace().next().unwrap_or(value).to_string()
}

fn resolve_file(cue_dir: &Path, value: &str) -> PathBuf {
    let value = unquote(value);
    let path = Path::new(&value);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        cue_dir.join(path)
    }
}

/// Convert `mm:ss:ff` or `hh:mm:ss:ff` (75 frames per second) to seconds.
fn parse_time(value: &str) -> Option<f64> {
    let parts: Vec<&str> = value.split(':').collect();
    let (hours, minutes, seconds, frames) = match parts.as_slice() {
        [minutes, seconds, frames] => (
            0u64,
            minutes.parse::<u64>().ok()?,
            seconds.parse::<u64>().ok()?,
            frames.parse::<u64>().ok()?,
        ),
        [hours, minutes, seconds, frames] => (
            hours.parse::<u64>().ok()?,
            minutes.parse::<u64>().ok()?,
            seconds.parse::<u64>().ok()?,
            frames.parse::<u64>().ok()?,
        ),
        _ => return None,
    };
    Some((hours * 3600 + minutes * 60 + seconds) as f64 + frames as f64 / 75.0)
}

#[cfg(test)]
mod tests {
    use super::parse;
    use std::path::Path;

    #[test]
    fn parses_single_file_album() {
        let cue = r#"
            REM GENRE Jazz
            REM DATE 2021
            PERFORMER "Alice"
            TITLE "Live"
            FILE "album.flac" WAVE
              TRACK 01 AUDIO
                TITLE "First"
                PERFORMER "Bob"
                INDEX 01 00:00:00
              TRACK 02 AUDIO
                TITLE "Second"
                INDEX 01 03:12:37
        "#;
        let sheet = parse(cue, Path::new(r"C:\Music\Album")).unwrap();
        assert_eq!(sheet.title, "Live");
        assert_eq!(sheet.performer, "Alice");
        assert_eq!(sheet.year, Some(2021));
        assert_eq!(sheet.genre.as_deref(), Some("Jazz"));
        assert_eq!(sheet.entries.len(), 2);
        assert_eq!(sheet.entries[0].start, 0.0);
        assert_eq!(sheet.entries[1].audio_path, Path::new(r"C:\Music\Album\album.flac"));
        assert!((sheet.entries[1].start - (192.0 + 37.0 / 75.0)).abs() < 1e-6);
    }

    #[test]
    fn parses_multiple_files_and_ignores_pregap() {
        let cue = r#"
            FILE "one.wav" WAVE
              TRACK 01 AUDIO
                INDEX 00 00:00:00
                INDEX 01 00:02:00
            FILE "two.wav" WAVE
              TRACK 02 AUDIO
                INDEX 01 00:00:00
        "#;
        let sheet = parse(cue, Path::new("/music")).unwrap();
        assert_eq!(sheet.entries.len(), 2);
        assert_eq!(sheet.entries[0].start, 2.0);
        assert_eq!(sheet.entries[1].audio_path, Path::new("/music/two.wav"));
    }

    #[test]
    fn rejects_sheet_without_index() {
        let cue = r#"
            FILE "one.wav" WAVE
              TRACK 01 AUDIO
                TITLE "No index"
        "#;
        assert!(parse(cue, Path::new("/music")).is_err());
    }
}
