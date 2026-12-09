import { ref } from 'vue'

/** Recently played tracks, stored newest-first in localStorage. */

const STORAGE_KEY = 'moondot.recent'
const STORAGE_VERSION = 1
const LIMIT = 200

export interface RecentEntry {
  id: string
  playedAt: number
}

interface StoredRecent {
  version: number
  ids: string[]
  at: number[]
}

function read(): RecentEntry[] {
  try {
    const raw = localStorage.getItem(STORAGE_KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw) as unknown
    if (!parsed || typeof parsed !== 'object') return []
    const stored = parsed as Partial<StoredRecent>
    if (stored.version !== STORAGE_VERSION || !Array.isArray(stored.ids)) return []
    const at = Array.isArray(stored.at) ? stored.at : []
    const entries: RecentEntry[] = []
    for (let index = 0; index < stored.ids.length; index += 1) {
      const id = stored.ids[index]
      if (typeof id !== 'string' || !id) continue
      const playedAt = at[index]
      entries.push({
        id,
        playedAt: typeof playedAt === 'number' && Number.isFinite(playedAt) ? playedAt : 0,
      })
    }
    return entries
  } catch {
    return []
  }
}

function write(entries: RecentEntry[]) {
  try {
    const stored: StoredRecent = {
      version: STORAGE_VERSION,
      ids: entries.map((entry) => entry.id),
      at: entries.map((entry) => entry.playedAt),
    }
    localStorage.setItem(STORAGE_KEY, JSON.stringify(stored))
  } catch {
    // Storage being unavailable must never break playback.
  }
}

/** Newest-first list; the view maps ids to the live library. */
export const recentEntries = ref<RecentEntry[]>(read())

/** Record only when a track actually starts playing; duplicates move to the top. */
export function recordRecent(id: string) {
  if (!id) return
  const next = recentEntries.value.filter((entry) => entry.id !== id)
  next.unshift({ id, playedAt: Date.now() })
  recentEntries.value = next.slice(0, LIMIT)
  write(recentEntries.value)
}

export function clearRecent() {
  recentEntries.value = []
  write(recentEntries.value)
}

/** Day label for the recent view: 今天 / 昨天 / 月日（跨年带年份）。 */
export function recentDayLabel(playedAt: number, now = Date.now()): string {
  const date = new Date(playedAt)
  const today = new Date(now)
  const todayStart = new Date(today.getFullYear(), today.getMonth(), today.getDate()).getTime()
  if (playedAt >= todayStart) return '今天'
  if (playedAt >= todayStart - 24 * 60 * 60 * 1000) return '昨天'
  const prefix = date.getFullYear() === today.getFullYear() ? '' : `${date.getFullYear()}年`
  return `${prefix}${date.getMonth() + 1}月${date.getDate()}日`
}
