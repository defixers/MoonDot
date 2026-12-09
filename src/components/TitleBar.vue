<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import {
  ArrowLeft,
  Copy,
  Minus,
  Search,
  Square,
  X,
} from 'lucide-vue-next'
import { getCurrentWindow } from '@tauri-apps/api/window'
import { isTauri } from '../lib/env'
import { useUiStore } from '../stores/ui'

const ui = useUiStore()
const searchInput = ref<HTMLInputElement | null>(null)
const maximized = ref(false)

function windowHandle() {
  if (!isTauri) return null
  try {
    return getCurrentWindow()
  } catch {
    return null
  }
}

// Only track lists own the titlebar search; browse pages (albums / artists)
// keep their own filter input so the titlebar semantics stay unchanged.
const supportsSearch = computed(() =>
  ['library', 'favorites', 'playlist', 'folder', 'recent'].includes(ui.view.kind),
)
const showBack = computed(() => !ui.isTopLevel(ui.view))

let unlisten: (() => void) | null = null

async function refreshMaximized() {
  const appWindow = windowHandle()
  if (!appWindow) return
  try {
    maximized.value = await appWindow.isMaximized()
  } catch {
    // Window APIs are unavailable when previewing in a plain browser.
  }
}

async function minimize() {
  const appWindow = windowHandle()
  if (!appWindow) return
  try {
    await appWindow.minimize()
  } catch {
    // Ignore.
  }
}

async function toggleMaximize() {
  const appWindow = windowHandle()
  if (!appWindow) return
  try {
    await appWindow.toggleMaximize()
    await refreshMaximized()
  } catch {
    // Ignore.
  }
}

async function close() {
  const appWindow = windowHandle()
  if (!appWindow) return
  try {
    await appWindow.close()
  } catch {
    // Ignore.
  }
}

function onDoubleClick(event: MouseEvent) {
  const target = event.target as HTMLElement
  if (target.closest('button, input')) return
  void toggleMaximize()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape' && document.activeElement === searchInput.value) {
    ui.search = ''
    searchInput.value?.blur()
    return
  }
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'f') {
    event.preventDefault()
    searchInput.value?.focus()
    searchInput.value?.select()
  }
}

onMounted(async () => {
  window.addEventListener('keydown', onKeydown)
  const appWindow = windowHandle()
  if (!appWindow) return
  await refreshMaximized()
  try {
    unlisten = await appWindow.onResized(() => {
      void refreshMaximized()
    })
  } catch {
    // Ignore.
  }
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
  unlisten?.()
})
</script>

<template>
  <header class="titlebar" data-tauri-drag-region @dblclick="onDoubleClick">
    <div class="titlebar-left" data-tauri-drag-region>
      <button
        v-if="showBack"
        class="icon-btn back"
        title="返回"
        @click="ui.back()"
      >
        <ArrowLeft :size="16" />
      </button>
      <span
        v-if="!supportsSearch"
        class="titlebar-label"
        data-tauri-drag-region
      >{{ ui.view.title }}</span>

      <label v-else class="field search-field">
        <Search :size="15" />
        <input
          ref="searchInput"
          v-model="ui.search"
          type="text"
          placeholder="搜索歌曲、艺术家或专辑"
          spellcheck="false"
          autocomplete="off"
        />
        <button
          v-if="ui.search"
          class="icon-btn clear"
          title="清除搜索"
          @click.prevent="ui.search = ''"
        >
          <X :size="13" />
        </button>
      </label>
    </div>

    <div class="drag-spacer" data-tauri-drag-region />

    <div class="window-controls">
      <button class="window-btn" title="最小化" @click="minimize">
        <Minus :size="15" />
      </button>
      <button
        class="window-btn"
        :title="maximized ? '还原' : '最大化'"
        @click="toggleMaximize"
      >
        <Copy v-if="maximized" :size="13" />
        <Square v-else :size="12" />
      </button>
      <button class="window-btn close" title="关闭" @click="close">
        <X :size="15" />
      </button>
    </div>
  </header>
</template>

<style scoped>
.titlebar {
  display: flex;
  align-items: center;
  height: var(--titlebar-height);
  padding: 0 6px 0 24px;
  flex: none;
  user-select: none;
  -webkit-user-select: none;
}

.titlebar-left {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
  flex: 1;
}

.back {
  margin-left: -6px;
}

.titlebar-label {
  font-family: var(--font-display);
  font-size: var(--text-sm);
  font-weight: 600;
  color: var(--text-secondary);
  letter-spacing: 0.01em;
}

.search-field {
  width: 100%;
  max-width: 400px;
  height: 32px;
}

.search-field input {
  height: 100%;
}

.clear {
  width: 20px;
  height: 20px;
  border-radius: 50%;
}

.drag-spacer {
  align-self: stretch;
  flex: 1;
  min-width: 24px;
}

.window-controls {
  display: flex;
  align-items: center;
  gap: 2px;
  margin-left: 8px;
}

.window-btn {
  display: grid;
  place-items: center;
  width: 38px;
  height: 30px;
  border-radius: var(--radius-xs);
  color: var(--text-secondary);
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.window-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.window-btn.close:hover {
  background: #c84343;
  color: #fff;
}
</style>
