/** Shapes mirrored from the Rust backend (`src-tauri/src/models.rs`). */

export interface CueInfo {
  cuePath: string
  start: number
  end: number
}

export interface Track {
  id: string
  path: string
  folder: string
  title: string
  artist: string
  album: string
  albumArtist?: string | null
  genre?: string | null
  year?: number | null
  trackNo?: number | null
  trackTotal?: number | null
  discNo?: number | null
  discTotal?: number | null
  comment?: string | null
  duration: number
  sampleRate?: number | null
  bitDepth?: number | null
  bitrate?: number | null
  channels?: number | null
  format: string
  lossless: boolean
  size: number
  modified: number
  cue?: CueInfo | null
}

export interface LibraryData {
  version: number
  folders: string[]
  folderPaths?: string[]
  excludedFolders?: string[]
  /** Lower-case `.cue` path → modification time (seconds); incremental-scan state. */
  cueMtimes?: Record<string, number>
  tracks: Track[]
  scannedAt: number
}

export interface ScanProgress {
  scanned: number
  total: number
  folder: string
  phase: 'scanning' | 'done'
  /** Tracks served from the index cache instead of being freshly parsed. */
  reused: number
}

export interface AudioSnapshot {
  path: string | null
  playing: boolean
  ended: boolean
  position: number
  duration: number
  volume: number
  error: string | null
}

export interface MediaUpdate {
  hasTrack: boolean
  title: string
  artist: string
  album: string
  duration: number
  position: number
  playing: boolean
}

export interface CoverData {
  dataUrl: string
  mime: string
  source: 'embedded' | 'sidecar'
}

export interface LyricsData {
  source: 'sidecar' | 'embedded'
  text: string
}

export interface AppInfo {
  name: string
  version: string
  author: string
  license: string
}

export interface EditableTags {
  title: string | null
  artist: string | null
  album: string | null
  albumArtist: string | null
  genre: string | null
  comment: string | null
  lyrics: string | null
  year: number | null
  trackNo: number | null
  trackTotal: number | null
  discNo: number | null
  discTotal: number | null
  hasEmbeddedCover: boolean
  canWrite: boolean
  tagType: string
}

export type CoverUpdate =
  | { action: 'keep' }
  | { action: 'clear' }
  | { action: 'set'; path: string }

export interface TagUpdate {
  path: string
  title: string
  artist: string
  album: string
  albumArtist: string
  genre: string
  comment: string
  lyrics: string
  year: number | null
  trackNo: number | null
  trackTotal: number | null
  discNo: number | null
  discTotal: number | null
  cover: CoverUpdate
}

/**
 * Partial edits for batch operations. Omitted fields are left untouched;
 * text fields sent as `''` clear the tag, number fields sent as `0` clear it.
 */
export interface BatchTagPatch {
  album?: string
  albumArtist?: string
  genre?: string
  comment?: string
  year?: number
  discNo?: number
  discTotal?: number
  cover?: CoverUpdate
  renumberTracks?: boolean
}

export interface BatchSkipped {
  path: string
  reason: string
}

export interface BatchFailed {
  path: string
  error: string
}

export interface BatchTagResult {
  updated: Track[]
  skipped: BatchSkipped[]
  failed: BatchFailed[]
  cancelled: boolean
}

export interface BatchTagProgress {
  done: number
  total: number
  current: string
}

export type ThemeMode = 'system' | 'light' | 'dark'
export type ResolvedTheme = 'light' | 'dark'
export type Density = 'compact' | 'standard' | 'spacious'

export type ViewKind =
  | 'library'
  | 'favorites'
  | 'playlist'
  | 'folder'
  | 'albums'
  | 'album'
  | 'artists'
  | 'artist'
  | 'recent'
  | 'now'
  | 'settings'

export interface View {
  kind: ViewKind
  id?: string
  title?: string
}

export interface Playlist {
  id: string
  name: string
  trackIds: string[]
  /** Parent playlist id; null/undefined means a top-level playlist. */
  parentId?: string | null
}

export type ToastKind = 'info' | 'success' | 'error'

export interface Toast {
  id: number
  message: string
  kind: ToastKind
}

export type RepeatMode = 'off' | 'all' | 'one'

export interface ContextMenuItem {
  label: string
  action: string
  icon?: string
  danger?: boolean
  disabled?: boolean
  divider?: boolean
}
