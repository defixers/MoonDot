import { defineStore } from 'pinia'
import { computed, ref } from 'vue'
import { listen, type UnlistenFn } from '@tauri-apps/api/event'
import { open } from '@tauri-apps/plugin-dialog'
import { api } from '../lib/api'
import { buildAlbums, artistName } from '../lib/albums'
import { isTauri } from '../lib/env'
import { folderLabel } from '../lib/format'
import type { LibraryData, ScanProgress, Track } from '../types'
import { useUiStore } from './ui'

const FAVORITES_KEY = 'moondot.favorites'

function readFavorites(): string[] {
  try {
    const raw = localStorage.getItem(FAVORITES_KEY)
    const parsed = raw ? JSON.parse(raw) : []
    return Array.isArray(parsed) ? parsed.filter((id) => typeof id === 'string') : []
  } catch {
    return []
  }
}

function emptyLibrary(): LibraryData {
  return { version: 4, folders: [], tracks: [], scannedAt: 0 }
}

function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message
  return String(error)
}

export const useLibraryStore = defineStore('library', () => {
  const ui = useUiStore()

  const data = ref<LibraryData>(emptyLibrary())
  const ready = ref(false)
  const scanning = ref(false)
  const scanProgress = ref<ScanProgress | null>(null)
  const favorites = ref<string[]>(readFavorites())
  const favoriteSet = computed(() => new Set(favorites.value))
  const trackMap = computed(() => {
    const map = new Map<string, Track>()
    for (const track of data.value.tracks) map.set(track.id, track)
    return map
  })
  const scanPercent = computed(() => {
    const progress = scanProgress.value
    if (!progress || progress.total <= 0) return 0
    return Math.round((progress.scanned / progress.total) * 100)
  })

  /** Album aggregation shared by the 专辑 / 艺术家 views and sidebar counts. */
  const allAlbums = computed(() => buildAlbums(data.value.tracks))
  const albumCount = computed(() => allAlbums.value.length)
  const artistCount = computed(
    () => new Set(data.value.tracks.map((track) => artistName(track))).size,
  )

  /** Folder tree derived from the scanned filesystem + track paths. */
  const folderIndex = computed(() => {
    const childMap = new Map<string, Set<string>>()
    const countMap = new Map<string, number>()
    const actual = new Map<string, string>()

    const ensure = (path: string) => {
      const key = path.toLowerCase()
      const existing = actual.get(key)
      if (existing) return existing
      actual.set(key, path)
      childMap.set(key, new Set())
      countMap.set(key, 0)
      return path
    }

    const rootOf = (folder: string): string | undefined => {
      const lower = folder.toLowerCase()
      return data.value.folders.find((item) => {
        const normalized = item.toLowerCase()
        return lower === normalized || lower.startsWith(`${normalized}\\`)
      })
    }

    const link = (folder: string): string | null => {
      const root = rootOf(folder)
      if (!root) return null
      ensure(root)
      let current = root
      for (const segment of folder.slice(root.length).split('\\').filter(Boolean)) {
        const next = `${current}\\${segment}`
        ensure(next)
        childMap.get(current.toLowerCase())?.add(next)
        current = next
      }
      return current
    }

    for (const root of data.value.folders) ensure(root)

    // Scan also records directories that contain no audio, so empty
    // subfolders remain browsable in the sidebar.
    for (const folder of data.value.folderPaths ?? []) link(folder)

    for (const track of data.value.tracks) {
      const folder = track.folder
      const root = rootOf(folder)
      if (!root) continue
      let current = root
      countMap.set(current.toLowerCase(), (countMap.get(current.toLowerCase()) ?? 0) + 1)
      const segments = folder.slice(root.length).split('\\').filter(Boolean)
      for (const segment of segments) {
        const next = `${current}\\${segment}`
        ensure(next)
        const parentKey = current.toLowerCase()
        childMap.get(parentKey)?.add(next)
        current = next
        countMap.set(current.toLowerCase(), (countMap.get(current.toLowerCase()) ?? 0) + 1)
      }
    }

    childMap.forEach((set, key) => {
      childMap.set(
        key,
        new Set([...set].sort((a, b) => a.localeCompare(b, 'zh'))),
      )
    })
    return { childMap, countMap }
  })

  function folderChildren(folder: string): string[] {
    return [...(folderIndex.value.childMap.get(folder.toLowerCase()) ?? [])]
  }

  function folderTrackCountDeep(folder: string): number {
    return folderIndex.value.countMap.get(folder.toLowerCase()) ?? 0
  }

  function folderTracksDeep(folder: string): Track[] {
    const lower = folder.toLowerCase()
    const prefix = `${lower}\\`
    return data.value.tracks.filter((track) => {
      const current = track.folder.toLowerCase()
      return current === lower || current.startsWith(prefix)
    })
  }

  function isFolderRoot(folder: string): boolean {
    const lower = folder.toLowerCase()
    return data.value.folders.some((root) => root.toLowerCase() === lower)
  }

  let unlisten: UnlistenFn | null = null

  async function init() {
    if (ready.value) return
    ready.value = true
    if (!isTauri) return
    if (!unlisten) {
      try {
        unlisten = await listen<ScanProgress>('library:scan-progress', (event) => {
          scanProgress.value = event.payload
        })
      } catch {
        // The event bridge is optional; scanning still works without live progress.
      }
    }
    try {
      data.value = await api.library.get()
    } catch (error) {
      ui.toast(`无法读取音乐库：${messageOf(error)}`, 'error', 5000)
    }
  }

  async function runScan(task: () => Promise<LibraryData>, successMessage: string) {
    scanning.value = true
    scanProgress.value = {
      scanned: 0,
      total: 0,
      folder: '',
      phase: 'scanning',
      reused: 0,
    }
    try {
      const next = await task()
      data.value = next
      ui.toast(`${successMessage} · 共 ${next.tracks.length} 首`, 'success')
      return true
    } catch (error) {
      ui.toast(messageOf(error), 'error', 5000)
      return false
    } finally {
      scanning.value = false
      scanProgress.value = null
    }
  }

  async function addFolder(): Promise<boolean> {
    let selected: string | null = null
    try {
      const picked = await open({
        directory: true,
        multiple: false,
        title: '选择音乐文件夹',
      })
      selected = typeof picked === 'string' ? picked : null
    } catch (error) {
      ui.toast(messageOf(error), 'error')
      return false
    }
    if (!selected) return false
    return runScan(() => api.library.addFolder(selected), '文件夹已加入曲库')
  }

  async function rescan(): Promise<boolean> {
    if (data.value.folders.length === 0) {
      ui.toast('还没有添加音乐文件夹', 'info')
      return false
    }
    return runScan(() => api.library.rescan(), '曲库已刷新')
  }

  /** Drop every cached field and read all files again from disk. */
  async function rebuild(): Promise<boolean> {
    if (data.value.folders.length === 0) {
      ui.toast('还没有添加音乐文件夹', 'info')
      return false
    }
    return runScan(() => api.library.rebuild(), '曲库索引已重建')
  }

  async function removeFolder(folder: string) {
    try {
      data.value = await api.library.removeFolder(folder)
      ui.toast('已从曲库移除该文件夹', 'success')
    } catch (error) {
      ui.toast(messageOf(error), 'error', 4000)
    }
  }

  function persistFavorites() {
    try {
      localStorage.setItem(FAVORITES_KEY, JSON.stringify(favorites.value))
    } catch {
      // Ignore storage failures.
    }
  }

  function toggleFavorite(id: string) {
    if (favorites.value.includes(id)) {
      favorites.value = favorites.value.filter((favorite) => favorite !== id)
    } else {
      favorites.value = [id, ...favorites.value]
    }
    persistFavorites()
  }

  /** Apply one favourite state to many ids with a single storage write. */
  function setFavorites(ids: string[], favorite: boolean) {
    if (ids.length === 0) return
    if (favorite) {
      const additions = ids.filter((id) => !favoriteSet.value.has(id))
      if (additions.length > 0) favorites.value = [...additions, ...favorites.value]
    } else {
      const target = new Set(ids)
      favorites.value = favorites.value.filter((id) => !target.has(id))
    }
    persistFavorites()
  }

  function isFavorite(id: string): boolean {
    return favoriteSet.value.has(id)
  }

  function trackById(id: string): Track | undefined {
    return trackMap.value.get(id)
  }

  /** Replace a track after its file tags were edited. */
  function updateTrack(track: Track) {
    const index = data.value.tracks.findIndex((item) => item.id === track.id)
    if (index >= 0) {
      data.value.tracks[index] = track
    } else {
      data.value.tracks.push(track)
    }
  }

  function folderName(path: string): string {
    return folderLabel(path)
  }

  function folderTrackCount(folder: string): number {
    return data.value.tracks.reduce(
      (count, track) =>
        track.folder.toLowerCase() === folder.toLowerCase() ? count + 1 : count,
      0,
    )
  }

  return {
    data,
    ready,
    scanning,
    scanProgress,
    scanPercent,
    favorites,
    favoriteSet,
    trackMap,
    allAlbums,
    albumCount,
    artistCount,
    init,
    addFolder,
    rescan,
    rebuild,
    removeFolder,
    toggleFavorite,
    setFavorites,
    isFavorite,
    trackById,
    updateTrack,
    folderName,
    folderTrackCount,
    folderChildren,
    folderTrackCountDeep,
    folderTracksDeep,
    isFolderRoot,
  }
})
