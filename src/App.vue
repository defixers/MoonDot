<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, watch } from 'vue'
import { getCurrentWindow } from '@tauri-apps/api/window'
import SideBar from './components/SideBar.vue'
import TitleBar from './components/TitleBar.vue'
import PlayerBar from './components/PlayerBar.vue'
import QueuePanel from './components/QueuePanel.vue'
import ToastStack from './components/ToastStack.vue'
import ConfirmDialog from './components/ConfirmDialog.vue'
import TagEditor from './components/TagEditor.vue'
import LibraryView from './views/LibraryView.vue'
import AlbumsView from './views/AlbumsView.vue'
import AlbumView from './views/AlbumView.vue'
import ArtistsView from './views/ArtistsView.vue'
import ArtistView from './views/ArtistView.vue'
import NowPlayingView from './views/NowPlayingView.vue'
import SettingsView from './views/SettingsView.vue'
import { useLibraryStore } from './stores/library'
import { usePlayerStore } from './stores/player'
import { useUiStore } from './stores/ui'

const ui = useUiStore()
const library = useLibraryStore()
const player = usePlayerStore()

const viewComponent = computed(() => {
  if (ui.view.kind === 'albums') return AlbumsView
  if (ui.view.kind === 'album') return AlbumView
  if (ui.view.kind === 'artists') return ArtistsView
  if (ui.view.kind === 'artist') return ArtistView
  if (ui.view.kind === 'now') return NowPlayingView
  if (ui.view.kind === 'settings') return SettingsView
  return LibraryView
})

const viewKey = computed(() => `${ui.view.kind}:${ui.view.id ?? ''}`)

function isTyping(target: EventTarget | null): boolean {
  const element = target as HTMLElement | null
  if (!element) return false
  // Let focused controls own Space / arrows; otherwise a focused play button
  // would be activated by the browser and toggled a second time by our shortcut.
  if (element.closest('button, a, input, textarea, select, [contenteditable="true"]')) {
    return true
  }
  return element.isContentEditable
}

function handleKeydown(event: KeyboardEvent) {
  if (ui.editingTrack) return
  if (isTyping(event.target)) return
  if (event.altKey || event.metaKey) return

  if (event.code === 'Space') {
    event.preventDefault()
    player.toggle()
    return
  }

  if (event.code === 'ArrowLeft' || event.code === 'ArrowRight') {
    const direction = event.code === 'ArrowLeft' ? -1 : 1
    event.preventDefault()
    if (event.ctrlKey) {
      if (direction < 0) player.prev()
      else player.next()
      return
    }
    player.seek(player.position + direction * 5)
    return
  }

  if (event.code === 'KeyM' && !event.ctrlKey) {
    event.preventDefault()
    player.toggleMute()
  }
}

watch(
  () => player.current,
  (track) => {
    document.title = track ? `${track.title} · MoonDot` : 'MoonDot · 月句'
  },
)

onMounted(async () => {
  ui.initTheme()
  player.initialize()
  // Restore only after the library is loaded so saved track ids can resolve;
  // a failed restore must never block the shell from showing.
  library
    .init()
    .then(() => player.restoreState())
    .catch(() => undefined)
  window.addEventListener('keydown', handleKeydown)

  try {
    const appWindow = getCurrentWindow()
    await appWindow.show()
    await appWindow.setFocus()
  } catch {
    // Not running inside Tauri (e.g. plain browser preview).
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', handleKeydown)
})
</script>

<template>
  <div class="app-shell">
    <div class="app-body">
      <SideBar />
      <section class="workspace">
        <TitleBar />
        <main class="app-content">
          <Transition name="view" mode="out-in">
            <component :is="viewComponent" :key="viewKey" />
          </Transition>
        </main>
      </section>
    </div>
    <PlayerBar />
    <QueuePanel v-if="ui.queueOpen" />
  </div>
  <ToastStack />
  <ConfirmDialog />
  <TagEditor
    v-if="ui.editingTrack"
    :track="ui.editingTrack"
    @close="ui.closeTagEditor()"
  />
</template>
