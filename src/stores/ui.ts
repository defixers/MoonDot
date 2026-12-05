import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import type {
  ResolvedTheme,
  ThemeMode,
  Toast,
  ToastKind,
  Track,
  View,
} from '../types'
import { clamp } from '../lib/format'

const UI_KEY = 'moondot.ui'

interface PersistedUi {
  themeMode?: ThemeMode
  volume?: number
  muted?: boolean
}

interface ConfirmOptions {
  title: string
  message?: string
  confirmText?: string
  cancelText?: string
  danger?: boolean
}

interface ConfirmState extends ConfirmOptions {
  resolve: (value: boolean) => void
}

function readPersisted(): PersistedUi {
  try {
    const raw = localStorage.getItem(UI_KEY)
    return raw ? (JSON.parse(raw) as PersistedUi) : {}
  } catch {
    return {}
  }
}

export const useUiStore = defineStore('ui', () => {
  const saved = readPersisted()

  // ---------- theme ----------
  const themeMode = ref<ThemeMode>(saved.themeMode ?? 'system')
  const resolvedTheme = ref<ResolvedTheme>('dark')
  const systemDark = ref(true)
  let mediaQuery: MediaQueryList | null = null

  function applyTheme() {
    resolvedTheme.value =
      themeMode.value === 'system'
        ? systemDark.value
          ? 'dark'
          : 'light'
        : themeMode.value
    const root = document.documentElement
    root.dataset.theme = resolvedTheme.value
    root.style.colorScheme = resolvedTheme.value
  }

  function initTheme() {
    if (mediaQuery) return
    mediaQuery = window.matchMedia('(prefers-color-scheme: dark)')
    systemDark.value = mediaQuery.matches
    mediaQuery.addEventListener('change', (event) => {
      systemDark.value = event.matches
      if (themeMode.value === 'system') applyTheme()
    })
    applyTheme()
  }

  function setTheme(mode: ThemeMode) {
    themeMode.value = mode
    applyTheme()
  }

  function toggleTheme() {
    setTheme(resolvedTheme.value === 'dark' ? 'light' : 'dark')
  }

  // ---------- volume ----------
  const volume = ref(clamp(saved.volume ?? 0.7, 0, 1))
  const lastVolume = ref(volume.value > 0 ? volume.value : 0.7)
  const muted = ref(saved.muted ?? false)
  const effectiveVolume = computed(() => (muted.value ? 0 : volume.value))

  function setVolume(value: number) {
    const next = clamp(value, 0, 1)
    volume.value = next
    if (next > 0) {
      lastVolume.value = next
      muted.value = false
    }
  }

  function toggleMute() {
    if (muted.value || volume.value === 0) {
      muted.value = false
      volume.value = lastVolume.value > 0 ? lastVolume.value : 0.7
    } else {
      lastVolume.value = volume.value
      muted.value = true
    }
  }

  // ---------- navigation ----------
  const view = ref<View>({ kind: 'library', title: '全部音乐' })
  const lastListView = ref<View>({ kind: 'library', title: '全部音乐' })
  const search = ref('')

  const isList = (candidate: View) =>
    ['library', 'favorites', 'playlist', 'folder'].includes(candidate.kind)

  function navigate(next: View) {
    search.value = ''
    view.value = next
    if (isList(next)) lastListView.value = next
  }

  function openNow() {
    if (view.value.kind !== 'now') navigate({ kind: 'now', title: '正在播放' })
  }

  function openSettings() {
    navigate({ kind: 'settings', title: '设置' })
  }

  function back() {
    navigate(lastListView.value)
  }

  // ---------- toasts ----------
  const toasts = ref<Toast[]>([])
  const timers = new Map<number, number>()
  let toastSeq = 0

  function dismissToast(id: number) {
    const timer = timers.get(id)
    if (timer !== undefined) window.clearTimeout(timer)
    timers.delete(id)
    toasts.value = toasts.value.filter((toast) => toast.id !== id)
  }

  function toast(message: string, kind: ToastKind = 'info', duration = 2800) {
    const id = ++toastSeq
    toasts.value = [...toasts.value, { id, message, kind }]
    const timer = window.setTimeout(() => dismissToast(id), duration)
    timers.set(id, timer)
  }

  // ---------- confirm dialog ----------
  const confirmState = ref<ConfirmState | null>(null)

  function confirm(options: ConfirmOptions): Promise<boolean> {
    return new Promise((resolve) => {
      confirmState.value = { ...options, resolve }
    })
  }

  function resolveConfirm(value: boolean) {
    confirmState.value?.resolve(value)
    confirmState.value = null
  }

  // ---------- tag editor ----------
  const editingTrack = ref<Track | null>(null)

  function editTags(track: Track) {
    if (track.cue) {
      toast('CUE 分轨的标签来自 .cue 文件，暂不支持直接编辑', 'info', 4000)
      return
    }
    editingTrack.value = track
  }

  function closeTagEditor() {
    editingTrack.value = null
  }

  watch(
    [themeMode, volume, muted],
    () => {
      try {
        localStorage.setItem(
          UI_KEY,
          JSON.stringify({
            themeMode: themeMode.value,
            volume: volume.value,
            muted: muted.value,
          } satisfies PersistedUi),
        )
      } catch {
        // Storage can be disabled; persistence is a nice-to-have.
      }
    },
    { deep: false },
  )

  return {
    themeMode,
    resolvedTheme,
    volume,
    muted,
    effectiveVolume,
    lastVolume,
    view,
    lastListView,
    search,
    toasts,
    confirmState,
    editingTrack,
    initTheme,
    setTheme,
    toggleTheme,
    setVolume,
    toggleMute,
    navigate,
    openNow,
    openSettings,
    back,
    toast,
    dismissToast,
    confirm,
    resolveConfirm,
    editTags,
    closeTagEditor,
  }
})
