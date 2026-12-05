<script setup lang="ts">
import { ref } from 'vue'
import {
  Ellipsis,
  Folder,
  FolderPlus,
  Heart,
  Library,
  ListMusic,
  LoaderCircle,
  Moon,
  Plus,
  Settings,
  Sun,
} from 'lucide-vue-next'
import MoonLogo from './MoonLogo.vue'
import ContextMenu from './ContextMenu.vue'
import NameDialog from './NameDialog.vue'
import { useLibraryStore } from '../stores/library'
import { usePlaylistsStore } from '../stores/playlists'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Playlist } from '../types'

const library = useLibraryStore()
const playlists = usePlaylistsStore()
const ui = useUiStore()

const showCreate = ref(false)
const renameTarget = ref<Playlist | null>(null)
const menu = ref<{ x: number; y: number; playlist: Playlist } | null>(null)

const playlistMenu: ContextMenuItem[] = [
  { label: '重命名', action: 'rename', icon: 'rename' },
  {
    label: '删除播放列表',
    action: 'delete',
    icon: 'remove',
    danger: true,
    divider: true,
  },
]

function isActive(kind: string, id?: string): boolean {
  if (ui.view.kind !== kind) return false
  return id === undefined ? true : ui.view.id === id
}

function goLibrary() {
  ui.navigate({ kind: 'library', title: '全部音乐' })
}

function goFavorites() {
  ui.navigate({ kind: 'favorites', title: '我的收藏' })
}

function goPlaylist(playlist: Playlist) {
  ui.navigate({ kind: 'playlist', id: playlist.id, title: playlist.name })
}

function goFolder(folder: string) {
  ui.navigate({ kind: 'folder', id: folder, title: library.folderName(folder) })
}

function createPlaylist(name: string) {
  const id = playlists.create(name)
  showCreate.value = false
  if (!id) return
  const playlist = playlists.get(id)
  if (playlist) goPlaylist(playlist)
  ui.toast(`已创建播放列表「${name}」`, 'success')
}

function renamePlaylist(name: string) {
  const target = renameTarget.value
  renameTarget.value = null
  if (!target) return
  playlists.rename(target.id, name)
  if (ui.view.kind === 'playlist' && ui.view.id === target.id) {
    ui.navigate({ kind: 'playlist', id: target.id, title: name })
  }
  ui.toast('播放列表已重命名', 'success')
}

async function deletePlaylist(playlist: Playlist) {
  menu.value = null
  const confirmed = await ui.confirm({
    title: `删除「${playlist.name}」？`,
    message: '只会移除这个播放列表，不会删除本地音乐文件。',
    confirmText: '删除',
    danger: true,
  })
  if (!confirmed) return
  playlists.remove(playlist.id)
  if (ui.view.kind === 'playlist' && ui.view.id === playlist.id) goLibrary()
  ui.toast('播放列表已删除', 'success')
}

function openMenu(event: MouseEvent, playlist: Playlist) {
  menu.value = { x: event.clientX, y: event.clientY, playlist }
}

function onMenuSelect(action: string) {
  const target = menu.value?.playlist
  menu.value = null
  if (!target) return
  if (action === 'rename') renameTarget.value = target
  if (action === 'delete') void deletePlaylist(target)
}

function toggleTheme() {
  ui.toggleTheme()
}
</script>

<template>
  <aside class="sidebar">
    <button class="brand" @click="goLibrary">
      <MoonLogo :size="34" />
      <span class="brand-text">
        <span class="brand-name">MoonDot</span>
        <span class="brand-sub">月句</span>
      </span>
    </button>

    <div class="sidebar-scroll scroll-area">
      <nav class="nav">
        <button class="nav-item" :class="{ 'is-active': isActive('library') }" @click="goLibrary">
          <Library :size="16" />
          <span>全部音乐</span>
          <span class="nav-count">{{ library.data.tracks.length }}</span>
        </button>
        <button
          class="nav-item"
          :class="{ 'is-active': isActive('favorites') }"
          @click="goFavorites"
        >
          <Heart :size="16" />
          <span>我的收藏</span>
          <span class="nav-count">{{ library.favorites.length }}</span>
        </button>
      </nav>

      <section class="side-section">
        <div class="section-head">
          <span>播放列表</span>
          <button class="section-add" title="新建播放列表" @click="showCreate = true">
            <Plus :size="14" />
          </button>
        </div>
        <div v-if="playlists.playlists.length > 0" class="section-list">
          <div
            v-for="playlist in playlists.playlists"
            :key="playlist.id"
            class="side-row"
            :class="{ 'is-active': isActive('playlist', playlist.id) }"
            role="button"
            tabindex="0"
            @click="goPlaylist(playlist)"
            @keydown.enter="goPlaylist(playlist)"
            @contextmenu.prevent="openMenu($event, playlist)"
          >
            <ListMusic :size="15" class="row-icon" />
            <span class="row-label">{{ playlist.name }}</span>
            <span class="row-count">{{ playlist.trackIds.length }}</span>
            <button
              class="row-more"
              title="更多"
              @click.stop="openMenu($event, playlist)"
            >
              <Ellipsis :size="14" />
            </button>
          </div>
        </div>
      </section>

      <section class="side-section">
        <div class="section-head">
          <span>文件夹</span>
          <button class="section-add" title="添加音乐文件夹" @click="library.addFolder()">
            <FolderPlus :size="14" />
          </button>
        </div>
        <div v-if="library.data.folders.length === 0" class="section-empty">
          暂无文件夹
        </div>
        <div v-else class="section-list">
          <div
            v-for="folder in library.data.folders"
            :key="folder"
            class="side-row"
            :class="{ 'is-active': isActive('folder', folder) }"
            role="button"
            tabindex="0"
            :title="folder"
            @click="goFolder(folder)"
            @keydown.enter="goFolder(folder)"
          >
            <Folder :size="15" class="row-icon" />
            <span class="row-label">{{ library.folderName(folder) }}</span>
            <span class="row-count">{{ library.folderTrackCount(folder) }}</span>
          </div>
        </div>
      </section>
    </div>

    <div v-if="library.scanning" class="scan-note">
      <LoaderCircle :size="14" class="spin" />
      <div class="scan-copy">
        <span>正在扫描音乐</span>
        <span class="scan-progress">{{ library.scanPercent }}%</span>
      </div>
      <div class="scan-bar">
        <span :style="{ width: `${library.scanPercent}%` }" />
      </div>
    </div>

    <footer class="sidebar-foot">
      <button
        class="foot-btn"
        :title="ui.resolvedTheme === 'dark' ? '切换到亮色模式' : '切换到暗色模式'"
        @click="toggleTheme"
      >
        <Sun v-if="ui.resolvedTheme === 'dark'" :size="15" />
        <Moon v-else :size="15" />
        <span>{{ ui.resolvedTheme === 'dark' ? '亮色' : '暗色' }}</span>
      </button>
      <button
        class="foot-btn"
        :class="{ 'is-active': ui.view.kind === 'settings' }"
        title="设置"
        @click="ui.openSettings()"
      >
        <Settings :size="15" />
        <span>设置</span>
      </button>
    </footer>

    <ContextMenu
      v-if="menu"
      :items="playlistMenu"
      :x="menu.x"
      :y="menu.y"
      @select="onMenuSelect"
      @close="menu = null"
    />

    <NameDialog
      v-if="showCreate"
      title="新建播放列表"
      placeholder="播放列表名称"
      confirm-text="创建"
      @confirm="createPlaylist"
      @close="showCreate = false"
    />
    <NameDialog
      v-if="renameTarget"
      title="重命名播放列表"
      :value="renameTarget.name"
      confirm-text="保存"
      @confirm="renamePlaylist"
      @close="renameTarget = null"
    />
  </aside>
</template>

<style scoped>
.sidebar {
  display: flex;
  flex-direction: column;
  min-height: 0;
  padding: 8px 10px 10px;
  border-right: 1px solid var(--border);
  background: var(--bg-sidebar);
  backdrop-filter: blur(22px);
  user-select: none;
}

.brand {
  display: flex;
  align-items: center;
  gap: 11px;
  padding: 8px 8px 16px;
  text-align: left;
}

.brand-text {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
}

.brand-name {
  font-family: var(--font-display);
  font-size: 15px;
  font-weight: 650;
  letter-spacing: -0.01em;
  color: var(--text-primary);
}

.brand-sub {
  font-size: 10px;
  font-weight: 500;
  letter-spacing: 0.34em;
  color: var(--text-tertiary);
}

.sidebar-scroll {
  flex: 1;
  min-height: 0;
  padding: 0 2px;
}

.nav {
  display: flex;
  flex-direction: column;
  gap: 2px;
}

.nav-item {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 36px;
  padding: 0 10px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: var(--text-base);
  font-weight: 500;
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.nav-item svg {
  color: var(--text-tertiary);
  transition: color var(--duration-fast) var(--ease);
}

.nav-item:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.nav-item.is-active {
  background: var(--accent-soft);
  color: var(--accent-strong);
  font-weight: 600;
}

.nav-item.is-active svg {
  color: var(--accent);
}

.nav-count {
  margin-left: auto;
  font-size: var(--text-xs);
  font-weight: 500;
  color: var(--text-tertiary);
  font-variant-numeric: tabular-nums;
}

.side-section {
  margin-top: 20px;
}

.section-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 24px;
  padding: 0 8px 0 10px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.06em;
}

.section-add {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: var(--radius-xs);
  color: var(--text-tertiary);
  opacity: 0;
  transition:
    opacity var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.side-section:hover .section-add,
.section-add:focus-visible {
  opacity: 1;
}

.section-add:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.section-empty {
  padding: 4px 10px 2px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  line-height: 1.5;
}

.section-list {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.side-row {
  display: flex;
  align-items: center;
  gap: 9px;
  height: 32px;
  padding: 0 6px 0 10px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: var(--text-sm);
  cursor: default;
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.side-row:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.side-row.is-active {
  background: var(--bg-active);
  color: var(--accent-strong);
  font-weight: 600;
}

.side-row.is-active .row-icon {
  color: var(--accent);
}

.row-icon {
  color: var(--text-tertiary);
  flex: none;
}

.row-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.row-count {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  flex: none;
}

.row-more {
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  margin-right: -2px;
  border-radius: var(--radius-xs);
  color: var(--text-tertiary);
  opacity: 0;
  flex: none;
}

.side-row:hover .row-more {
  opacity: 1;
}

.row-more:hover {
  background: var(--bg-active);
  color: var(--text-primary);
}

.scan-note {
  display: grid;
  grid-template-columns: auto 1fr;
  gap: 7px;
  margin: 10px 2px 4px;
  padding: 9px 10px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--bg-elevated);
  color: var(--text-secondary);
  font-size: var(--text-xs);
}

.scan-note .spin {
  margin-top: 1px;
  color: var(--accent);
  animation: spin 0.9s linear infinite;
}

.scan-copy {
  display: flex;
  justify-content: space-between;
  gap: 8px;
}

.scan-progress {
  color: var(--text-tertiary);
  font-variant-numeric: tabular-nums;
}

.scan-bar {
  grid-column: 1 / -1;
  height: 2px;
  border-radius: var(--radius-full);
  background: var(--bg-hover);
  overflow: hidden;
}

.scan-bar span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--accent);
  transition: width 240ms var(--ease);
}

.sidebar-foot {
  display: flex;
  gap: 4px;
  margin-top: 8px;
  padding-top: 8px;
  border-top: 1px solid var(--border);
}

.foot-btn {
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 7px;
  flex: 1;
  height: 32px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: var(--text-xs);
  font-weight: 500;
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.foot-btn:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.foot-btn.is-active {
  color: var(--accent-strong);
  background: var(--accent-soft);
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}
</style>
