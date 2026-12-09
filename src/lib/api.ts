import { invoke } from '@tauri-apps/api/core'
import type {
  AppInfo,
  AudioSnapshot,
  BatchTagPatch,
  BatchTagResult,
  CoverData,
  EditableTags,
  LibraryData,
  LyricsData,
  MediaUpdate,
  TagUpdate,
  Track,
} from '../types'

/**
 * Single typed surface over the Rust command layer.
 * Keeping command names and argument names in one place makes backend
 * refactors a one-file change on the frontend.
 */
export const api = {
  library: {
    get: () => invoke<LibraryData>('get_library'),
    addFolder: (folder: string) =>
      invoke<LibraryData>('add_library_folder', { folder }),
    rescan: () => invoke<LibraryData>('rescan_library'),
    rebuild: () => invoke<LibraryData>('rebuild_library'),
    removeFolder: (folder: string) =>
      invoke<LibraryData>('remove_library_folder', { folder }),
  },
  audio: {
    state: () => invoke<AudioSnapshot>('audio_state'),
    load: (
      path: string,
      durationHint: number | null,
      start?: number,
      segment?: number | null,
    ) =>
      invoke<AudioSnapshot>('audio_load', {
        path,
        durationHint,
        start: start ?? 0,
        segment: segment ?? null,
      }),
    play: () => invoke<void>('audio_play'),
    pause: () => invoke<void>('audio_pause'),
    seek: (position: number) => invoke<void>('audio_seek', { position }),
    setVolume: (volume: number) => invoke<void>('audio_set_volume', { volume }),
    stop: () => invoke<void>('audio_stop'),
  },
  cover: (path: string) => invoke<CoverData | null>('get_cover', { path }),
  lyrics: (path: string) => invoke<LyricsData | null>('get_lyrics', { path }),
  tags: {
    read: (path: string) => invoke<EditableTags>('get_editable_tags', { path }),
    previewCover: (path: string) =>
      invoke<string>('tag_cover_preview', { path }),
    save: (update: TagUpdate) =>
      invoke<Track>('update_track_tags', { update }),
    batchSave: (paths: string[], patch: BatchTagPatch) =>
      invoke<BatchTagResult>('batch_update_tracks', { paths, patch }),
    cancelBatch: () => invoke<void>('cancel_batch_tags'),
  },
  appInfo: () => invoke<AppInfo>('app_info'),
  media: {
    update: (update: MediaUpdate) => invoke<void>('media_update', { update }),
    cover: (cover: string | null) => invoke<void>('media_cover', { cover }),
  },
}
