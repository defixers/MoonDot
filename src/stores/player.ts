import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import { listen } from '@tauri-apps/api/event'
import { api } from '../lib/api'
import { getCover } from '../lib/cover'
import { isTauri } from '../lib/env'
import { clamp } from '../lib/format'
import { readPlayerState, writePlayerState, clearPlayerState } from '../lib/player-state'
import { recordRecent } from '../lib/recent'
import type { LyricsData, RepeatMode, Track } from '../types'
import { useLibraryStore } from './library'
import { useUiStore } from './ui'

function messageOf(error: unknown): string {
  if (error instanceof Error) return error.message
  return String(error)
}

export const usePlayerStore = defineStore('player', () => {
  const ui = useUiStore()

  const queue = ref<Track[]>([])
  const index = ref(-1)
  const position = ref(0)
  const duration = ref(0)
  const playing = ref(false)
  const loading = ref(false)
  const error = ref<string | null>(null)
  const repeat = ref<RepeatMode>('off')
  const shuffle = ref(false)
  const lyrics = ref<LyricsData | null>(null)
  const lyricsLoading = ref(false)

  const current = computed<Track | null>(() =>
    index.value >= 0 ? (queue.value[index.value] ?? null) : null,
  )
  const hasCurrent = computed(() => current.value !== null)
  const hasNext = computed(() => queue.value.length > 1)
  /** Tracks still waiting behind the current one, in play order. */
  const upcomingTracks = computed<Track[]>(() =>
    index.value >= 0 ? queue.value.slice(index.value + 1) : [],
  )
  /** Recently played tracks (newest first), deduplicated for the queue panel. */
  const historyTracks = computed<Track[]>(() => {
    const seen = new Set<string>()
    const result: Track[] = []
    for (let i = history.value.length - 1; i >= 0 && result.length < HISTORY_LIMIT; i -= 1) {
      const id = history.value[i]
      if (seen.has(id)) continue
      seen.add(id)
      const track = queue.value.find((item) => item.id === id)
      if (track) result.push(track)
    }
    return result
  })

  let tickTimer: number | null = null
  let pollBusy = false
  let loadToken = 0
  let lyricsToken = 0
  let coverToken = 0
  let endedHandled = true
  /** Track ids behind the current one; ids survive queue edits better than indexes. */
  const history = ref<string[]>([])
  const HISTORY_LIMIT = 60
  let volumeTimer: number | null = null
  let stateTimer: number | null = null
  let initialized = false
  let restored = false
  const lyricsCache = new Map<string, LyricsData | null>()

  /**
   * Mirror the player state into the Windows media session. The backend keeps
   * the timeline moving from the audio snapshot; this call is mainly for
   * metadata and play/pause transitions.
   */
  function syncMedia() {
    if (!isTauri) return
    const track = current.value
    void api.media
      .update({
        hasTrack: !!track,
        title: track ? titleFor(track) : '',
        artist: track?.artist ?? '',
        album: track?.album ?? '',
        duration: duration.value || track?.duration || 0,
        position: position.value,
        playing: playing.value,
      })
      .catch(() => undefined)
  }

  /** Keep the SMTC thumbnail in sync with the current track's artwork. */
  async function syncMediaCover(track: Track, token: number) {
    const request = ++coverToken
    try {
      const cover = await getCover(track.path)
      if (token !== loadToken || request !== coverToken) return
      await api.media.cover(cover?.dataUrl ?? null)
    } catch {
      // Missing artwork is not a playback failure.
    }
  }

  function startTicker() {
    if (tickTimer !== null) return
    tickTimer = window.setInterval(() => void poll(), 250)
    startStateTimer()
  }

  function stopTicker() {
    if (tickTimer === null) return
    window.clearInterval(tickTimer)
    tickTimer = null
    stopStateTimer()
  }

  /**
   * Persist the live queue and position every few seconds while playing, plus
   * on pause/seek/queue edits so a crash or a hard close still resumes close
   * to where the user left off.
   */
  function persistState() {
    if (!ui.rememberProgress || !isTauri) return
    if (queue.value.length === 0 || index.value < 0) {
      clearPlayerState()
      return
    }
    writePlayerState({
      trackIds: queue.value.map((track) => track.id),
      index: index.value,
      position: position.value,
      repeat: repeat.value,
      shuffle: shuffle.value,
    })
  }

  function startStateTimer() {
    if (stateTimer !== null) return
    stateTimer = window.setInterval(persistState, 5000)
  }

  function stopStateTimer() {
    if (stateTimer === null) return
    window.clearInterval(stateTimer)
    stateTimer = null
  }

  async function poll() {
    if (!current.value || pollBusy) return
    pollBusy = true
    try {
      const snapshot = await api.audio.state()
      if (!current.value) return
      playing.value = snapshot.playing
      if (!loading.value) position.value = snapshot.position
      if (snapshot.duration > 0) duration.value = snapshot.duration
      error.value = snapshot.error ?? null
      if (snapshot.ended && !endedHandled) {
        endedHandled = true
        void handleEnded()
      }
      if (!snapshot.playing && !loading.value) stopTicker()
    } catch {
      // A transient IPC failure should not tear down the UI.
    } finally {
      pollBusy = false
    }
  }

  async function loadLyrics(track: Track) {
    const token = ++lyricsToken
    lyrics.value = null
    if (lyricsCache.has(track.path)) {
      lyrics.value = lyricsCache.get(track.path) ?? null
      lyricsLoading.value = false
      return
    }
    lyricsLoading.value = true
    try {
      const result = await api.lyrics(track.path)
      lyricsCache.set(track.path, result)
      if (token === lyricsToken) lyrics.value = result
    } catch {
      lyricsCache.set(track.path, null)
    } finally {
      if (token === lyricsToken) lyricsLoading.value = false
    }
  }

  async function loadCurrent(autoplay: boolean, quiet = false) {
    const track = current.value
    if (!track) return
    const token = ++loadToken
    endedHandled = false
    loading.value = true
    error.value = null
    position.value = 0
    duration.value = track.duration > 0 ? track.duration : 0
    syncMedia()
    void syncMediaCover(track, token)
    try {
      await api.audio.setVolume(ui.effectiveVolume)
      const start = track.cue?.start ?? 0
      const segment = track.cue && track.duration > 0 ? track.duration : null
      await api.audio.load(
        track.path,
        track.duration > 0 ? track.duration : null,
        start,
        segment,
      )
      if (token !== loadToken) return
      if (autoplay) {
        await api.audio.play()
        playing.value = true
        startTicker()
        // Only a track that actually started playing belongs in the history;
        // a stale load token means the user already moved on.
        if (token === loadToken) recordRecent(track.id)
      } else {
        // Loading always starts the native player; keep the paused selection
        // actually paused so the play button remains truthful.
        await api.audio.pause()
        playing.value = false
        stopTicker()
      }
      void loadLyrics(track)
      void poll()
      syncMedia()
      persistState()
    } catch (cause) {
      if (token !== loadToken) return
      playing.value = false
      error.value = messageOf(cause)
      syncMedia()
      // Silent when restoring a dead file: the caller degrades instead of
      // interrupting launch with a toast the user did not ask for.
      if (!quiet) ui.toast(`无法播放「${track.title}」：${messageOf(cause)}`, 'error', 5000)
    } finally {
      if (token === loadToken) loading.value = false
    }
  }

  async function select(target: number, autoplay = true) {
    if (target < 0 || target >= queue.value.length) return
    index.value = target
    await loadCurrent(autoplay)
  }

  /** Jump to an absolute queue position (queue panel double click). */
  function jumpTo(target: number) {
    if (target < 0 || target >= queue.value.length) return
    if (target === index.value) {
      void toggle()
      return
    }
    void select(target, true)
  }

  async function playTracks(tracks: Track[], startIndex = 0) {
    const list = tracks.filter((track) => !!track)
    if (list.length === 0) return
    queue.value = list
    history.value = []
    await select(clamp(startIndex, 0, list.length - 1), true)
  }

  async function playTrack(track: Track, contextTracks?: Track[]) {
    if (contextTracks && contextTracks.length > 0) {
      const startIndex = Math.max(
        0,
        contextTracks.findIndex((item) => item.id === track.id),
      )
      await playTracks(contextTracks, startIndex)
      return
    }
    const existing = queue.value.findIndex((item) => item.id === track.id)
    if (existing >= 0) {
      index.value = existing
      await loadCurrent(true)
      return
    }
    queue.value = [track]
    history.value = []
    await select(0, true)
  }

  async function toggle() {
    if (!current.value) {
      ui.toast('先选一首歌，再开始播放', 'info')
      return
    }
    if (loading.value) return
    try {
      if (playing.value) {
        await api.audio.pause()
        playing.value = false
        await poll()
        stopTicker()
        syncMedia()
        persistState()
      } else {
        if (error.value) {
          await loadCurrent(true)
          return
        }
        // The native player's queue is empty after a natural ending; reload the
        // current track instead of trying to resume a finished source.
        if (duration.value > 0 && position.value >= duration.value - 0.5) {
          await loadCurrent(true)
          return
        }
        await api.audio.play()
        playing.value = true
        startTicker()
        syncMedia()
        persistState()
      }
    } catch (cause) {
      ui.toast(messageOf(cause), 'error')
    }
  }

  async function seek(seconds: number) {
    if (!current.value) return
    const target = clamp(seconds, 0, duration.value > 0 ? duration.value : seconds)
    position.value = target
    try {
      await api.audio.seek(target)
      await poll()
      syncMedia()
      persistState()
    } catch (cause) {
      ui.toast(messageOf(cause), 'error')
    }
  }

  function nextIndex(auto: boolean): number | null {
    const length = queue.value.length
    if (length === 0) return null
    if (shuffle.value && length > 1) {
      let target = index.value
      for (let attempt = 0; attempt < 12 && target === index.value; attempt += 1) {
        target = Math.floor(Math.random() * length)
      }
      return target === index.value ? (index.value + 1) % length : target
    }
    const target = index.value + 1
    if (target >= length) {
      if (auto && repeat.value !== 'all') return null
      return 0
    }
    return target
  }

  async function next(auto = false) {
    const target = nextIndex(auto)
    if (target === null) {
      playing.value = false
      position.value = duration.value
      stopTicker()
      syncMedia()
      return
    }
    if (current.value) {
      history.value = [...history.value, current.value.id].slice(-HISTORY_LIMIT)
    }
    await select(target, true)
  }

  async function prev() {
    if (!current.value) return
    if (duration.value > 0 && position.value >= duration.value - 0.5) {
      await loadCurrent(true)
      return
    }
    if (position.value > 4) {
      await seek(0)
      return
    }
    if (shuffle.value && history.value.length > 0) {
      const lastId = history.value[history.value.length - 1]
      history.value = history.value.slice(0, -1)
      const found = queue.value.findIndex((track) => track.id === lastId)
      if (found >= 0) {
        await select(found, true)
        return
      }
    }
    let target = index.value - 1
    if (target < 0) target = queue.value.length - 1
    await select(target, true)
  }

  async function handleEnded() {
    if (repeat.value === 'one') {
      await loadCurrent(true)
      return
    }
    if (index.value < queue.value.length - 1 || repeat.value === 'all') {
      await next(true)
      return
    }
    playing.value = false
    position.value = duration.value
    stopTicker()
    syncMedia()
    persistState()
  }

  function playNextInQueue(track: Track) {
    if (!current.value || index.value < 0) {
      void playTrack(track)
      return
    }
    queue.value = [
      ...queue.value.slice(0, index.value + 1),
      track,
      ...queue.value.slice(index.value + 1),
    ]
    history.value = []
    ui.toast('已添加到下一首播放', 'success')
    persistState()
  }

  function removeFromQueue(trackId: string) {
    const removedIndex = queue.value.findIndex((track) => track.id === trackId)
    if (removedIndex < 0) return
    if (queue.value.length === 1) {
      void clearQueue()
      return
    }
    queue.value = queue.value.filter((track) => track.id !== trackId)
    if (removedIndex < index.value) index.value -= 1
    else if (removedIndex === index.value) {
      index.value = Math.min(index.value, queue.value.length - 1)
      void loadCurrent(playing.value)
    }
    persistState()
  }

  async function clearQueue() {
    try {
      await api.audio.stop()
    } catch {
      // Ignore.
    }
    stopTicker()
    queue.value = []
    index.value = -1
    position.value = 0
    duration.value = 0
    playing.value = false
    loading.value = false
    error.value = null
    lyrics.value = null
    lyricsToken += 1
    history.value = []
    syncMedia()
    persistState()
  }

  function setVolume(value: number) {
    ui.setVolume(value)
    scheduleVolume()
  }

  function toggleMute() {
    ui.toggleMute()
    scheduleVolume()
  }

  function scheduleVolume() {
    if (volumeTimer !== null) window.clearTimeout(volumeTimer)
    volumeTimer = window.setTimeout(() => {
      volumeTimer = null
      void api.audio.setVolume(ui.effectiveVolume).catch(() => undefined)
    }, 60)
  }

  function toggleRepeat() {
    repeat.value =
      repeat.value === 'off' ? 'all' : repeat.value === 'all' ? 'one' : 'off'
  }

  function toggleShuffle() {
    shuffle.value = !shuffle.value
    history.value = []
  }

  function handleMediaControl(action: string) {
    switch (action) {
      case 'play':
        if (current.value && !playing.value) void toggle()
        break
      case 'pause':
        if (playing.value) void toggle()
        break
      case 'stop':
        void stopPlayback()
        break
      case 'next':
        void next()
        break
      case 'prev':
        void prev()
        break
      case 'forward':
        void seek(position.value + 10)
        break
      case 'rewind':
        void seek(position.value - 10)
        break
    }
  }

  async function stopPlayback() {
    if (!current.value) return
    try {
      await api.audio.pause()
    } catch {
      // The session may already be stopped.
    }
    playing.value = false
    position.value = 0
    try {
      await api.audio.seek(0)
    } catch {
      // Ignore a race with the audio thread.
    }
    stopTicker()
    syncMedia()
    persistState()
  }

  async function initialize() {
    if (initialized) return
    initialized = true
    try {
      await api.audio.setVolume(ui.effectiveVolume)
    } catch {
      // Audio device may be absent; the first play attempt will report it.
    }
    if (isTauri) {
      void listen<string>('media:control', (event) => {
        handleMediaControl(event.payload)
      }).catch(() => undefined)
    }
    // Flush the position on close; the 5s interval covers crashes in between.
    window.addEventListener('beforeunload', persistState)
    window.addEventListener('pagehide', persistState)
    watch(
      () => ui.rememberProgress,
      (enabled) => {
        if (enabled) persistState()
        else clearPlayerState()
      },
    )
    syncMedia()
  }

  /**
   * Restore the previous session once the library is loaded. The track is
   * loaded paused — reopening the app should never startle the user with sound.
   * Missing ids are dropped; a track whose file disappeared is skipped instead
   * of failing the whole restore.
   */
  async function restoreState() {
    if (restored) return
    restored = true
    if (!isTauri) return
    if (!ui.rememberProgress) {
      clearPlayerState()
      return
    }
    const saved = readPlayerState()
    if (!saved) return
    const library = useLibraryStore()
    const resolved = saved.trackIds
      .map((id) => library.trackById(id))
      .filter((track): track is Track => !!track)
    if (resolved.length === 0) {
      clearPlayerState()
      return
    }
    repeat.value = saved.repeat
    shuffle.value = saved.shuffle
    queue.value = resolved
    history.value = []
    let target = Math.min(saved.index, resolved.length - 1)
    for (let attempt = 0; attempt < resolved.length; attempt += 1) {
      index.value = Math.min(target, queue.value.length - 1)
      if (index.value < 0) break
      await loadCurrent(false, true)
      if (!error.value) break
      queue.value = queue.value.filter((_, i) => i !== index.value)
      target = Math.min(index.value, queue.value.length - 1)
      if (queue.value.length === 0) break
    }
    if (queue.value.length === 0 || !current.value || error.value) {
      queue.value = []
      index.value = -1
      position.value = 0
      duration.value = 0
      loading.value = false
      error.value = null
      stopTicker()
      syncMedia()
      clearPlayerState()
      return
    }
    if (saved.position > 0.5) await seek(saved.position)
    persistState()
  }

  function titleFor(track: Track): string {
    return track.title || '未知曲目'
  }

  /** Keep the queue and now-playing view in sync after a tag edit. */
  function refreshTrack(track: Track) {
    queue.value = queue.value.map((item) =>
      item.id === track.id ? track : item,
    )
    if (current.value?.id === track.id) {
      lyricsCache.delete(track.path)
      void loadLyrics(track)
      syncMedia()
      void syncMediaCover(track, loadToken)
    }
  }

  return {
    queue,
    index,
    current,
    hasCurrent,
    hasNext,
    upcomingTracks,
    historyTracks,
    jumpTo,
    position,
    duration,
    playing,
    loading,
    error,
    repeat,
    shuffle,
    lyrics,
    lyricsLoading,
    initialize,
    restoreState,
    playTracks,
    playTrack,
    toggle,
    next,
    prev,
    seek,
    handleEnded,
    playNextInQueue,
    removeFromQueue,
    clearQueue,
    setVolume,
    toggleMute,
    toggleRepeat,
    toggleShuffle,
    titleFor,
    refreshTrack,
  }
})
