import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import type { Playlist, Track } from '../types'

const PLAYLISTS_KEY = 'moondot.playlists'

function readPlaylists(): Playlist[] {
  try {
    const raw = localStorage.getItem(PLAYLISTS_KEY)
    if (!raw) return []
    const parsed = JSON.parse(raw)
    if (!Array.isArray(parsed)) return []
    return parsed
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
      }))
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

  /** Returns the new playlist id, or null when the name is blank. */
  function create(name: string): string | null {
    const trimmed = name.trim()
    if (!trimmed) return null
    const id = newId()
    playlists.value = [...playlists.value, { id, name: trimmed, trackIds: [] }]
    return id
  }

  function rename(id: string, name: string) {
    const trimmed = name.trim()
    if (!trimmed) return
    playlists.value = playlists.value.map((playlist) =>
      playlist.id === id ? { ...playlist, name: trimmed } : playlist,
    )
  }

  function remove(id: string) {
    playlists.value = playlists.value.filter((playlist) => playlist.id !== id)
  }

  function addTracks(id: string, tracks: Track[]): number {
    const playlist = get(id)
    if (!playlist || tracks.length === 0) return 0
    const existing = new Set(playlist.trackIds)
    const additions = tracks.map((track) => track.id).filter((trackId) => !existing.has(trackId))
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
    create,
    rename,
    remove,
    addTracks,
    removeTrack,
  }
})
