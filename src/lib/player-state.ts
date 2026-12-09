import type { RepeatMode } from '../types'

/**
 * Last playback session, restored on the next launch. Only ids and a position
 * are stored — never cover art, lyrics or full track snapshots — so a changed
 * library degrades by dropping ids that no longer resolve.
 */

const STORAGE_KEY = 'moondot.player'
const STORAGE_VERSION = 1
/** Keep localStorage writes bounded even for very large queues. */
const MAX_TRACKS = 1000
const REPEAT_MODES: RepeatMode[] = ['off', 'all', 'one']

export interface SavedPlayerState {
  version: number
  trackIds: string[]
  index: number
  position: number
  repeat: RepeatMode
  shuffle: boolean
}

export function readPlayerState(): SavedPlayerState | null {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return null
    const parsed = JSON.parse(raw) as unknown
    if (!parsed || typeof parsed !== 'object') return null
    const saved = parsed as Partial<SavedPlayerState>
    if (saved.version !== STORAGE_VERSION || !Array.isArray(saved.trackIds)) return null
    const trackIds = saved.trackIds
      .filter((id): id is string => typeof id === 'string' && id.length > 0)
      .slice(0, MAX_TRACKS)
    if (trackIds.length === 0) return null
    const rawIndex =
      typeof saved.index === 'number' && Number.isFinite(saved.index) ? saved.index : 0
    const position =
      typeof saved.position === 'number' && Number.isFinite(saved.position) && saved.position > 0
        ? saved.position
        : 0
    return {
      version: STORAGE_VERSION,
      trackIds,
      index: Math.min(Math.max(0, Math.floor(rawIndex)), trackIds.length - 1),
      position,
      repeat: REPEAT_MODES.includes(saved.repeat as RepeatMode)
        ? (saved.repeat as RepeatMode)
        : 'off',
      shuffle: saved.shuffle === true,
    }
  } catch {
    return null
  }
}

export function writePlayerState(state: {
  trackIds: string[]
  index: number
  position: number
  repeat: RepeatMode
  shuffle: boolean
}) {
  try {
    const stored: SavedPlayerState = {
      version: STORAGE_VERSION,
      trackIds: state.trackIds.slice(0, MAX_TRACKS),
      index: Math.max(0, Math.floor(state.index)),
      position: Math.max(0, state.position),
      repeat: state.repeat,
      shuffle: state.shuffle,
    }
    localStorage.setItem(STORAGE_KEY, JSON.stringify(stored))
  } catch {
    // Storage being unavailable must never break playback.
  }
}

/** Forget the session (queue cleared or the preference turned off). */
export function clearPlayerState() {
  try {
    localStorage.removeItem(STORAGE_KEY)
  } catch {
    // Ignore storage failures.
  }
}
