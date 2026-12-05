import { invoke } from '@tauri-apps/api/core'
import type {
  AppInfo,
  AudioSnapshot,
  CoverData,
  LibraryData,
  LyricsData,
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
  appInfo: () => invoke<AppInfo>('app_info'),
}
