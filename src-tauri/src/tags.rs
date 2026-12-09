//! Reading and writing editable tags for the tag editor.
//!
//! The editor works on *raw* tag values. Display fallbacks such as
//! “未知艺术家” stay in the UI layer, so an empty input removes the field
//! instead of writing the fallback text into the file.

use std::fs;
use std::path::Path;

use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use lofty::config::WriteOptions;
use lofty::picture::{MimeType, Picture, PictureType};
use lofty::prelude::*;
use lofty::tag::items::Timestamp;
use lofty::tag::{ItemKey, Tag, TagType};

use crate::models::{BatchTagPatch, CoverUpdate, EditableTags, TagUpdate};

const MAX_IMAGE_BYTES: u64 = 8 * 1024 * 1024;

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

/// 部分国内播放器把加密元数据写进注释；对用户隐藏，但保存时不要粗暴清掉。
fn is_proprietary_comment(value: &str) -> bool {
    value.starts_with("163 key(Don't modify):")
}

fn is_read_only(path: &Path) -> bool {
    path.metadata()
        .map(|meta| meta.permissions().readonly())
        .unwrap_or(true)
}

/// Read the current raw tag values for the editor.
pub fn read_editable(path: &Path) -> Result<EditableTags, String> {
    if !path.is_file() {
        return Err("文件不存在，可能已被移动或删除".to_string());
    }

    let tagged = lofty::read_from_path(path).map_err(|error| format!("无法读取标签：{error}"))?;
    let tag_type = tagged.primary_tag_type();
    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let mut editable = EditableTags {
        can_write: tagged.tag_support(tag_type).is_writable() && !is_read_only(path),
        tag_type: format!("{tag_type:?}"),
        ..Default::default()
    };

    if let Some(tag) = tag {
        editable.title = non_empty(tag.title().map(|value| value.into_owned()));
        editable.artist = non_empty(tag.artist().map(|value| value.into_owned()));
        editable.album = non_empty(tag.album().map(|value| value.into_owned()));
        editable.genre = non_empty(tag.genre().map(|value| value.into_owned()));
        editable.comment = non_empty(tag.comment().map(|value| value.into_owned()))
            .filter(|value| !is_proprietary_comment(value));
        editable.album_artist = non_empty(
            tag.get_string(ItemKey::AlbumArtist)
                .map(str::to_string),
        );
        editable.year = tag.date().map(|date| date.year as u32);
        editable.track_no = tag.track();
        editable.track_total = tag.track_total();
        editable.disc_no = tag.disk();
        editable.disc_total = tag.disk_total();
        editable.lyrics = non_empty(
            tag.get_string(ItemKey::Lyrics)
                .or_else(|| tag.get_string(ItemKey::UnsyncLyrics))
                .map(str::to_string),
        );
        editable.has_embedded_cover = !tag.pictures().is_empty();
    }

    Ok(editable)
}

/// Apply a batch of edits and persist them next to the original audio data.
pub fn write_tags(update: &TagUpdate) -> Result<(), String> {
    let cover = match &update.cover {
        CoverUpdate::Keep => BatchCover::Keep,
        CoverUpdate::Clear => BatchCover::Clear,
        CoverUpdate::Set { path } => BatchCover::Set(prepare_cover(Path::new(path))?),
    };
    write_tags_with_cover(update, cover)
}

/// An image decoded once and reused by every file in a batch.
pub struct PreparedCover {
    pub data: Vec<u8>,
    pub mime: MimeType,
}

impl PreparedCover {
    fn picture(&self) -> Picture {
        Picture::unchecked(self.data.clone())
            .pic_type(PictureType::CoverFront)
            .mime_type(self.mime.clone())
            .build()
    }
}

impl Clone for PreparedCover {
    fn clone(&self) -> Self {
        Self {
            data: self.data.clone(),
            mime: self.mime.clone(),
        }
    }
}

/// Embedded cover action prepared outside the per-file write loop.
#[derive(Clone)]
pub enum BatchCover {
    Keep,
    Clear,
    Set(PreparedCover),
}

pub fn prepare_cover(path: &Path) -> Result<PreparedCover, String> {
    let (data, mime) = read_image(path)?;
    Ok(PreparedCover { data, mime })
}

/// Write one file's tags with the cover already prepared by the caller.
///
/// Batch operations read / decode the new cover once and pass a cloned
/// [`BatchCover`] for every file instead of re-reading the image each time.
pub fn write_tags_with_cover(update: &TagUpdate, cover: BatchCover) -> Result<(), String> {
    let path = Path::new(update.path.trim());
    if !path.is_file() {
        return Err("文件不存在，可能已被移动或删除".to_string());
    }
    if is_read_only(path) {
        return Err("文件是只读的，无法写入标签".to_string());
    }

    let mut tagged = lofty::read_from_path(path).map_err(|error| format!("无法读取标签：{error}"))?;
    let tag_type = tagged.primary_tag_type();
    if !tagged.contains_tag_type(tag_type) {
        tagged.insert_tag(Tag::new(tag_type));
    }
    let tag = tagged
        .primary_tag_mut()
        .ok_or_else(|| "该文件格式不支持写入标签".to_string())?;

    set_text(tag, update.title.trim(), |tag, value| tag.set_title(value), |tag| {
        tag.remove_title()
    });
    set_text(tag, update.artist.trim(), |tag, value| tag.set_artist(value), |tag| {
        tag.remove_artist()
    });
    set_text(tag, update.album.trim(), |tag, value| tag.set_album(value), |tag| {
        tag.remove_album()
    });
    set_text(tag, update.genre.trim(), |tag, value| tag.set_genre(value), |tag| {
        tag.remove_genre()
    });
    let comment = update.comment.trim();
    if comment.is_empty() {
        // 网易云等客户端会把加密元数据塞进注释字段。用户没有主动编辑时保留它，
        // 避免一次普通的标签保存破坏播放器依赖的数据。
        let preserve = tag
            .comment()
            .map(|value| is_proprietary_comment(&value))
            .unwrap_or(false);
        if !preserve {
            tag.remove_comment();
        }
    } else {
        tag.set_comment(comment.to_string());
    }

    let album_artist = update.album_artist.trim();
    if album_artist.is_empty() {
        tag.remove_key(ItemKey::AlbumArtist);
    } else {
        tag.insert_text(ItemKey::AlbumArtist, album_artist.to_string());
    }

    match update.year.filter(|year| *year > 0) {
        Some(year) => tag.set_date(Timestamp {
            year: year.min(u16::MAX as u32) as u16,
            ..Default::default()
        }),
        None => tag.remove_date(),
    }

    set_number(
        tag,
        update.track_no,
        |tag, value| tag.set_track(value),
        |tag| tag.remove_track(),
    );
    set_number(
        tag,
        update.track_total,
        |tag, value| tag.set_track_total(value),
        |tag| tag.remove_track_total(),
    );
    set_number(
        tag,
        update.disc_no,
        |tag, value| tag.set_disk(value),
        |tag| tag.remove_disk(),
    );
    set_number(
        tag,
        update.disc_total,
        |tag, value| tag.set_disk_total(value),
        |tag| tag.remove_disk_total(),
    );

    let lyrics = update.lyrics.trim();
    if lyrics.is_empty() {
        tag.remove_key(ItemKey::Lyrics);
        tag.remove_key(ItemKey::UnsyncLyrics);
    } else {
        // UnsyncLyrics is the portable key: ID3 maps it to USLT, and the other
        // common containers map it to their lyrics field.
        tag.insert_text(ItemKey::UnsyncLyrics, lyrics.to_string());
    }

    match cover {
        BatchCover::Keep => {}
        BatchCover::Clear => clear_pictures(tag),
        BatchCover::Set(prepared) => {
            clear_pictures(tag);
            tag.push_picture(prepared.picture());
        }
    }

    tagged
        .save_to_path(path, WriteOptions::new())
        .map_err(|error| format!("写入标签失败：{error}"))
}

/// Merge one file's raw tag values with a partial batch patch.
///
/// Title / artist / lyrics are deliberately not patchable: writing the same
/// value into every selected file is almost never what a batch edit means.
/// They are carried over from the original file so `write_tags` will not clear
/// them while writing the fields the user actually enabled.
pub fn apply_batch_patch(
    path: &Path,
    editable: &EditableTags,
    patch: &BatchTagPatch,
    track_no: Option<u32>,
) -> TagUpdate {
    TagUpdate {
        path: path.to_string_lossy().to_string(),
        title: editable.title.clone().unwrap_or_default(),
        artist: editable.artist.clone().unwrap_or_default(),
        album: patched_text(&patch.album, &editable.album),
        album_artist: patched_text(&patch.album_artist, &editable.album_artist),
        genre: patched_text(&patch.genre, &editable.genre),
        comment: patched_text(&patch.comment, &editable.comment),
        lyrics: editable.lyrics.clone().unwrap_or_default(),
        year: patched_number(patch.year, editable.year),
        track_no: track_no.or(editable.track_no),
        track_total: editable.track_total,
        disc_no: patched_number(patch.disc_no, editable.disc_no),
        disc_total: patched_number(patch.disc_total, editable.disc_total),
        // The real cover action is passed separately to `write_tags_with_cover`
        // so the image is prepared once for the whole batch.
        cover: CoverUpdate::Keep,
    }
}

fn patched_text(patch: &Option<String>, original: &Option<String>) -> String {
    patch
        .clone()
        .or_else(|| original.clone())
        .unwrap_or_default()
}

fn patched_number(patch: Option<u32>, original: Option<u32>) -> Option<u32> {
    match patch {
        Some(0) => None,
        Some(value) => Some(value),
        None => original,
    }
}

fn set_text(
    tag: &mut Tag,
    value: &str,
    setter: impl FnOnce(&mut Tag, String),
    remover: impl FnOnce(&mut Tag),
) {
    if value.is_empty() {
        remover(tag);
    } else {
        setter(tag, value.to_string());
    }
}

fn set_number(
    tag: &mut Tag,
    value: Option<u32>,
    setter: impl FnOnce(&mut Tag, u32),
    remover: impl FnOnce(&mut Tag),
) {
    match value.filter(|value| *value > 0) {
        Some(value) => setter(tag, value),
        None => remover(tag),
    }
}

/// 编辑器的“移除封面”语义是清空所有图片，避免旧的其他图片类型继续被
/// 当成封面显示；与“替换封面”保持一致。
fn clear_pictures(tag: &mut Tag) {
    while !tag.pictures().is_empty() {
        tag.remove_picture(0);
    }
}

/// Return a data URL for the editor preview.
pub fn image_data_url(path: &Path) -> Result<String, String> {
    let (data, mime) = read_image(path)?;
    Ok(format!(
        "data:{};base64,{}",
        mime.as_str(),
        BASE64.encode(data)
    ))
}

fn read_image(path: &Path) -> Result<(Vec<u8>, MimeType), String> {
    if !path.is_file() {
        return Err("图片文件不存在".to_string());
    }
    let size = path
        .metadata()
        .map_err(|error| format!("无法读取图片信息：{error}"))?
        .len();
    if size > MAX_IMAGE_BYTES {
        return Err("封面图片不能超过 8 MB".to_string());
    }
    let data = fs::read(path).map_err(|error| format!("无法读取图片：{error}"))?;
    let mime = detect_mime(&data)
        .ok_or_else(|| "请选择 JPG、PNG、WebP、GIF 或 BMP 图片".to_string())?;
    Ok((data, mime))
}

fn detect_mime(data: &[u8]) -> Option<MimeType> {
    if data.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some(MimeType::Jpeg)
    } else if data.starts_with(&[0x89, b'P', b'N', b'G', 0x0D, 0x0A, 0x1A, 0x0A]) {
        Some(MimeType::Png)
    } else if data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a") {
        Some(MimeType::Gif)
    } else if data.starts_with(b"BM") {
        Some(MimeType::Bmp)
    } else if data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP") {
        Some(MimeType::Unknown("image/webp".to_string()))
    } else {
        None
    }
}

/// Tag type used by a file, useful for diagnostics/tests.
#[allow(dead_code)]
fn primary_tag_type(path: &Path) -> Result<TagType, String> {
    lofty::read_from_path(path)
        .map(|tagged| tagged.primary_tag_type())
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn editable() -> EditableTags {
        EditableTags {
            title: Some("原标题".to_string()),
            artist: Some("原艺术家".to_string()),
            album: Some("旧专辑".to_string()),
            album_artist: Some("旧专辑艺术家".to_string()),
            genre: Some("旧流派".to_string()),
            comment: None,
            lyrics: Some("旧歌词".to_string()),
            year: Some(2001),
            track_no: Some(3),
            track_total: Some(12),
            disc_no: Some(2),
            disc_total: Some(2),
            has_embedded_cover: false,
            can_write: true,
            tag_type: "Id3v2".to_string(),
        }
    }

    #[test]
    fn detects_netease_encrypted_comment() {
        assert!(is_proprietary_comment("163 key(Don't modify):abc"));
        assert!(!is_proprietary_comment("普通注释"));
        assert!(!is_proprietary_comment("163 key: 只是普通文本"));
    }

    #[test]
    fn batch_patch_keeps_untouched_fields() {
        let update = apply_batch_patch(
            Path::new("C:\\music\\a.mp3"),
            &editable(),
            &BatchTagPatch::default(),
            None,
        );

        assert_eq!(update.title, "原标题");
        assert_eq!(update.artist, "原艺术家");
        assert_eq!(update.album, "旧专辑");
        assert_eq!(update.album_artist, "旧专辑艺术家");
        assert_eq!(update.genre, "旧流派");
        assert_eq!(update.lyrics, "旧歌词");
        assert_eq!(update.year, Some(2001));
        assert_eq!(update.track_no, Some(3));
        assert_eq!(update.disc_no, Some(2));
    }

    #[test]
    fn batch_patch_sets_and_clears_text_fields() {
        let patch = BatchTagPatch {
            album: Some("新专辑".to_string()),
            genre: Some(String::new()),
            ..Default::default()
        };
        let update = apply_batch_patch(Path::new("C:\\music\\a.mp3"), &editable(), &patch, None);

        assert_eq!(update.album, "新专辑");
        assert_eq!(update.genre, "");
        // Untouched text fields keep the original value.
        assert_eq!(update.album_artist, "旧专辑艺术家");
        assert_eq!(update.comment, "");
        assert_eq!(update.lyrics, "旧歌词");
    }

    #[test]
    fn batch_patch_clears_numbers_and_renumbers_track_no() {
        let patch = BatchTagPatch {
            year: Some(0),
            disc_no: Some(0),
            renumber_tracks: true,
            ..Default::default()
        };
        let update = apply_batch_patch(
            Path::new("C:\\music\\a.mp3"),
            &editable(),
            &patch,
            Some(7),
        );

        assert_eq!(update.year, None);
        assert_eq!(update.disc_no, None);
        assert_eq!(update.disc_total, Some(2));
        // Only trackNo is rewritten for renumbering; the total stays.
        assert_eq!(update.track_no, Some(7));
        assert_eq!(update.track_total, Some(12));
    }
}
