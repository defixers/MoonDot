import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import type { Playlist } from '../types'

const PLAYLISTS_KEY = 'moondot.playlists'

function normalizeParent(value: unknown): string | null {
  return typeof value === 'string' && value.length > 0 ? value : null
}

function readPlaylists(): Playlist[] {
  try {
    const raw = localStorage.getItem(PLAYLISTS_KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    const items: Playlist[] = parsed
      .filter(
        (item): item is Playlist =>
          !!item &&
          typeof item.id === 'string' &&
          typeof item.name === 'string' &&
          Array.isArray(item.trackIds),
      )
      .map((item) => ({
        id: item.id,
        name: item.name,
        trackIds: item.trackIds.filter((id: unknown) => typeof id === 'string'),
        parentId: normalizeParent(item.parentId),
      }))
    const byId = new Map(items.map((item) => [item.id, item]))
    // Repair old/imported data: missing parents and cycles become top-level.
    for (const item of items) {
      const seen = new Set<string>([item.id])
      let parent = item.parentId ?? null
      while (parent) {
        if (!byId.has(parent) || seen.has(parent)) {
          item.parentId = null
          break
        }
        seen.add(parent)
        parent = byId.get(parent)?.parentId ?? null
      }
    }
    return items
  } catch {
    return []
  }
}

function newId(): string {
  const random = Math.random().toString(36).slice(2, 8)
  return `pl-${Date.now().toString(36)}-${random}`
}

export const usePlaylistsStore = defineStore('playlists', () => {
  const playlists = ref<Playlist[]>(readPlaylists())

  const byId = computed(() => {
    const map = new Map<string, Playlist>()
    for (const playlist of playlists.value) map.set(playlist.id, playlist)
    return map
  })

  function get(id: string): Playlist | undefined {
    return byId.value.get(id)
  }

  function children(parentId: string | null): Playlist[] {
    return playlists.value.filter((playlist) => (playlist.parentId ?? null) === parentId)
  }

  function hasChildren(id: string): boolean {
    return playlists.value.some((playlist) => (playlist.parentId ?? null) === id)
  }

  /** Depth-first list for flat pickers and menus. */
  const flatList = computed(() => {
    const result: { playlist: Playlist; depth: number }[] = []
    const visit = (parentId: string | null, depth: number) => {
      for (const playlist of children(parentId)) {
        result.push({ playlist, depth })
        visit(playlist.id, depth + 1)
      }
    }
    visit(null, 0)
    return result
  })

  /** Self plus every descendant, with cycle protection. */
  function descendantIds(id: string): string[] {
    const result: string[] = []
    const seen = new Set<string>()
    const visit = (current: string) => {
      if (seen.has(current)) return
      seen.add(current)
      result.push(current)
      for (const child of children(current)) visit(child.id)
    }
    visit(id)
    return result
  }

  /** All track ids of a playlist and its nested playlists, de-duplicated. */
  function trackIdsDeep(id: string): string[] {
    const seen = new Set<string>()
    const result: string[] = []
    for (const playlistId of descendantIds(id)) {
      const playlist = get(playlistId)
      if (!playlist) continue
      for (const trackId of playlist.trackIds) {
        if (seen.has(trackId)) continue
        seen.add(trackId)
        result.push(trackId)
      }
    }
    return result
  }

  /** Returns the new playlist id, or null when the name is blank. */
  function create(name: string, parentId: string | null = null): string | null {
    const trimmed = name.trim()
    if (!trimmed) return null
    const normalizedParent = parentId && byId.value.has(parentId) ? parentId : null
    const id = newId()
    playlists.value = [
      ...playlists.value,
      { id, name: trimmed, trackIds: [], parentId: normalizedParent },
    ]
    return id
  }

  function rename(id: string, name: string) {
    const trimmed = name.trim()
    if (!trimmed) return
    playlists.value = playlists.value.map((playlist) =>
      playlist.id === id ? { ...playlist, name: trimmed } : playlist,
    )
  }

  /** Move a playlist under another one, or back to the top level. */
  function move(id: string, parentId: string | null): boolean {
    const playlist = get(id)
    if (!playlist) return false
    if (parentId) {
      if (!byId.value.has(parentId)) return false
      if (parentId === id) return false
      if (descendantIds(id).includes(parentId)) return false
    }
    playlists.value = playlists.value.map((item) =>
      item.id === id ? { ...item, parentId } : item,
    )
    return true
  }

  /** Remove the playlist itself, lifting children to its parent. */
  function remove(id: string) {
    const target = get(id)
    if (!target) return
    const parentId = target.parentId ?? null
    playlists.value = playlists.value
      .filter((playlist) => playlist.id !== id)
      .map((playlist) =>
        (playlist.parentId ?? null) === id ? { ...playlist, parentId } : playlist,
      )
  }

  /** Remove a playlist together with everything nested inside it. */
  function removeTree(id: string) {
    const removed = new Set(descendantIds(id))
    playlists.value = playlists.value.filter((playlist) => !removed.has(playlist.id))
  }

  function addTracks(id: string, trackIds: string[]): number {
    const playlist = get(id)
    if (!playlist || trackIds.length === 0) return 0
    const existing = new Set(playlist.trackIds)
    const additions = trackIds.filter((trackId) => !existing.has(trackId))
    if (additions.length > 0) {
      playlists.value = playlists.value.map((item) =>
        item.id === id ? { ...item, trackIds: [...item.trackIds, ...additions] } : item,
      )
    }
    return additions.length
  }

  function removeTrack(id: string, trackId: string) {
    playlists.value = playlists.value.map((playlist) =>
      playlist.id === id
        ? { ...playlist, trackIds: playlist.trackIds.filter((item) => item !== trackId) }
        : playlist,
    )
  }

  watch(
    playlists,
    (value) => {
      try {
        localStorage.setItem(PLAYLISTS_KEY, JSON.stringify(value))
      } catch {
        // Ignore storage failures.
      }
    },
    { deep: true },
  )

  return {
    playlists,
    byId,
    get,
    children,
    hasChildren,
    flatList,
    descendantIds,
    trackIdsDeep,
    create,
    rename,
    move,
    remove,
    removeTree,
    addTracks,
    removeTrack,
  }
})
