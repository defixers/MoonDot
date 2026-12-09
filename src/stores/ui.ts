import { defineStore } from 'pinia'
import { computed, ref, watch } from 'vue'
import type {
  Density,
  ResolvedTheme,
  ThemeMode,
  Toast,
  ToastKind,
  Track,
  View,
  ViewKind,
} from '../types'
import { clamp } from '../lib/format'

const UI_KEY = 'moondot.ui'

interface PersistedUi {
  themeMode?: ThemeMode
  volume?: number
  muted?: boolean
  accent?: string | null
  density?: Density
  rememberProgress?: boolean
}

const DENSITIES: Density[] = ['compact', 'standard', 'spacious']

function normalizeHex(value: unknown): string | null {
  if (typeof value !== 'string') return null
  const hex = value.trim().toLowerCase()
  return /^#[0-9a-f]{6}$/.test(hex) ? hex : null
}

function accentContrast(hex: string): string {
  const raw = hex.slice(1)
  const channels = [0, 2, 4].map((offset) => Number.parseInt(raw.slice(offset, offset + 2), 16))
  const dark = document.documentElement.dataset.theme === 'dark'
  // 暗色主题里主题色会被 CSS 提亮 18%，对比度也要按提亮后的颜色算。
  const [r, g, b] = channels.map((channel) =>
    dark ? Math.round(channel + (255 - channel) * 0.18) : channel,
  )
  const linear = [r, g, b].map((channel) => {
    const value = channel / 255
    return value <= 0.03928 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4
  })
  const luminance = 0.2126 * linear[0] + 0.7152 * linear[1] + 0.0722 * linear[2]
  return luminance > 0.56 ? '#061a14' : '#ffffff'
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

  // ---------- accent ----------
  const accent = ref<string | null>(normalizeHex(saved.accent))
  const density = ref<Density>(
    DENSITIES.includes(saved.density as Density) ? (saved.density as Density) : 'standard',
  )

  function applyAccent() {
    const root = document.documentElement
    if (!accent.value) {
      root.removeAttribute('data-accent')
      root.style.removeProperty('--accent-base')
      root.style.removeProperty('--accent-contrast')
      return
    }
    root.dataset.accent = 'custom'
    root.style.setProperty('--accent-base', accent.value)
    root.style.setProperty('--accent-contrast', accentContrast(accent.value))
  }

  function applyDensity() {
    document.documentElement.dataset.density = density.value
  }

  function setAccent(value: string | null) {
    accent.value = normalizeHex(value)
    applyAccent()
  }

  function setDensity(value: Density) {
    if (!DENSITIES.includes(value)) return
    density.value = value
    applyDensity()
  }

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
    applyAccent()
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
    applyDensity()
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

  // ---------- playback session ----------
  // Restore the last track/queue/position on launch. Defaults to on; turning it
  // off also drops the stored state so nothing lingers in localStorage.
  const rememberProgress = ref(saved.rememberProgress ?? true)

  function setRememberProgress(value: boolean) {
    rememberProgress.value = value
  }

  // ---------- navigation ----------
  // Searchable track lists; these keep `lastListView` so back from Now Playing
  // or Settings always lands on a browsable list.
  const LIST_KINDS: ViewKind[] = ['library', 'favorites', 'playlist', 'folder', 'recent']
  // Sidebar destinations. Navigating here starts a fresh level instead of
  // stacking, so the titlebar never shows a back button on them.
  const TOP_LEVEL_KINDS: ViewKind[] = [...LIST_KINDS, 'albums', 'artists']

  const view = ref<View>({ kind: 'library', title: '全部音乐' })
  const lastListView = ref<View>({ kind: 'library', title: '全部音乐' })
  const backStack = ref<View[]>([])
  const search = ref('')

  const isList = (candidate: View) => LIST_KINDS.includes(candidate.kind)
  const isTopLevel = (candidate: View) => TOP_LEVEL_KINDS.includes(candidate.kind)

  function sameView(a: View, b: View): boolean {
    return a.kind === b.kind && (a.id ?? '') === (b.id ?? '')
  }

  function applyView(next: View) {
    search.value = ''
    view.value = next
    if (isList(next)) lastListView.value = next
  }

  function navigate(next: View) {
    const previous = view.value
    if (isTopLevel(next)) {
      // Fresh sidebar navigation: drop the detail breadcrumb.
      backStack.value = []
    } else if (!sameView(previous, next)) {
      // Detail pages (album / artist / now / settings) push one lightweight
      // entry so back returns to where the user came from.
      backStack.value = [...backStack.value, previous].slice(-20)
    }
    applyView(next)
  }

  function openNow() {
    if (view.value.kind !== 'now') navigate({ kind: 'now', title: '正在播放' })
  }

  function openSettings() {
    navigate({ kind: 'settings', title: '设置' })
  }

  function back() {
    const stack = backStack.value
    const target = stack.length > 0 ? stack[stack.length - 1] : lastListView.value
    backStack.value = stack.slice(0, -1)
    applyView(target)
  }

  // ---------- queue panel ----------
  // The queue drawer lives beside the player bar; it is transient UI state, not
  // persisted. It closes itself after the queue is cleared.
  const queueOpen = ref(false)

  function toggleQueue() {
    queueOpen.value = !queueOpen.value
  }

  function closeQueue() {
    queueOpen.value = false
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
    [themeMode, volume, muted, accent, density, rememberProgress],
    () => {
      try {
        localStorage.setItem(
          UI_KEY,
          JSON.stringify({
            themeMode: themeMode.value,
            volume: volume.value,
            muted: muted.value,
            accent: accent.value,
            density: density.value,
            rememberProgress: rememberProgress.value,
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
    accent,
    density,
    volume,
    muted,
    effectiveVolume,
    lastVolume,
    rememberProgress,
    view,
    lastListView,
    backStack,
    search,
    queueOpen,
    isTopLevel,
    isList,
    toasts,
    confirmState,
    editingTrack,
    initTheme,
    setTheme,
    toggleTheme,
    setAccent,
    setDensity,
    setVolume,
    toggleMute,
    setRememberProgress,
    navigate,
    openNow,
    openSettings,
    back,
    toggleQueue,
    closeQueue,
    toast,
    dismissToast,
    confirm,
    resolveConfirm,
    editTags,
    closeTagEditor,
  }
})
