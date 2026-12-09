<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  Disc3,
  FolderPlus,
  Heart,
  History,
  Library,
  LoaderCircle,
  MicVocal,
  Moon,
  Plus,
  Settings,
  Sun,
} from 'lucide-vue-next'
import MoonLogo from './MoonLogo.vue'
import ContextMenu from './ContextMenu.vue'
import FolderNode from './FolderNode.vue'
import NameDialog from './NameDialog.vue'
import PlaylistNode from './PlaylistNode.vue'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import { isTauri } from '../lib/env'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { usePlaylistsStore } from '../stores/playlists'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Playlist, Track } from '../types'

const library = useLibraryStore()
const player = usePlayerStore()
const playlists = usePlaylistsStore()
const ui = useUiStore()

const showCreate = ref(false)
const createParent = ref<Playlist | null>(null)
const renameTarget = ref<Playlist | null>(null)
const menu = ref<{ x: number; y: number; playlist: Playlist } | null>(null)
const folderMenu = ref<{ x: number; y: number; folder: string; label: string } | null>(null)
const expandedPlaylists = ref<Set<string>>(new Set())

const playlistMenu = computed<ContextMenuItem[]>(() => {
  const target = menu.value?.playlist
  const items: ContextMenuItem[] = [
    { label: '随机播放（含子列表）', action: 'shuffle' },
    { label: '新建子播放列表…', action: 'create-child' },
    { label: '重命名…', action: 'rename', divider: true },
  ]
  if (target?.parentId) {
    items.push({ label: '移到上一层', action: 'move-root' })
  }
  items.push({
    label: '删除播放列表',
    action: 'delete',
    icon: 'remove',
    danger: true,
    divider: true,
  })
  return items
})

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

function goAlbums() {
  ui.navigate({ kind: 'albums', title: '专辑' })
}

function goArtists() {
  ui.navigate({ kind: 'artists', title: '艺术家' })
}

function goRecent() {
  ui.navigate({ kind: 'recent', title: '最近播放' })
}

function goPlaylist(playlist: Playlist) {
  ui.navigate({ kind: 'playlist', id: playlist.id, title: playlist.name })
}

function goFolder(folder: string, label: string) {
  ui.navigate({ kind: 'folder', id: folder, title: label })
}

function togglePlaylist(id: string) {
  const next = new Set(expandedPlaylists.value)
  if (next.has(id)) next.delete(id)
  else next.add(id)
  expandedPlaylists.value = next
}

function expandPlaylist(id: string) {
  if (expandedPlaylists.value.has(id)) return
  expandedPlaylists.value = new Set([...expandedPlaylists.value, id])
}

function playlistTracks(playlist: Playlist): Track[] {
  return playlists
    .trackIdsDeep(playlist.id)
    .map((id) => library.trackById(id))
    .filter((track): track is Track => !!track)
}

function shuffleAndPlay(tracks: Track[]) {
  if (tracks.length === 0) {
    ui.toast('这里还没有歌曲', 'info')
    return
  }
  if (!player.shuffle) player.toggleShuffle()
  const index = Math.floor(Math.random() * tracks.length)
  void player.playTracks(tracks, index)
}

function shufflePlaylist(playlist: Playlist) {
  shuffleAndPlay(playlistTracks(playlist))
}

function shuffleFolder(folder: string) {
  shuffleAndPlay(library.folderTracksDeep(folder))
}

function createPlaylist(name: string) {
  const parent = createParent.value
  const id = playlists.create(name, parent?.id ?? null)
  showCreate.value = false
  createParent.value = null
  if (!id) return
  if (parent) expandPlaylist(parent.id)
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
  const nested = playlists.descendantIds(playlist.id).length - 1
  const confirmed = await ui.confirm({
    title: `删除「${playlist.name}」？`,
    message:
      nested > 0
        ? `其中的 ${nested} 个子播放列表会一起删除，不会删除本地音乐文件。`
        : '只会移除这个播放列表，不会删除本地音乐文件。',
    confirmText: '删除',
    danger: true,
  })
  if (!confirmed) return
  const removed = new Set(playlists.descendantIds(playlist.id))
  playlists.removeTree(playlist.id)
  if (ui.view.kind === 'playlist' && ui.view.id && removed.has(ui.view.id)) goLibrary()
  ui.toast('播放列表已删除', 'success')
}

function openMenu(playlist: Playlist, event: MouseEvent) {
  menu.value = { x: event.clientX, y: event.clientY, playlist }
}

const folderMenuItems = computed<ContextMenuItem[]>(() => [
  { label: '随机播放（含子文件夹）', action: 'shuffle' },
  { label: '在文件夹中显示', action: 'reveal', divider: true },
  { label: '从曲库移除', action: 'remove', icon: 'remove', danger: true, divider: true },
])

function openFolderMenu(folder: string, event: MouseEvent) {
  folderMenu.value = { x: event.clientX, y: event.clientY, folder, label: library.folderName(folder) }
}

async function onFolderMenuSelect(action: string) {
  const target = folderMenu.value
  folderMenu.value = null
  if (!target) return
  if (action === 'shuffle') {
    shuffleFolder(target.folder)
    return
  }
  if (action === 'reveal') {
    if (!isTauri) return
    try {
      await revealItemInDir(target.folder)
    } catch {
      ui.toast('无法打开文件夹', 'error')
    }
    return
  }
  if (action === 'remove') {
    const confirmed = await ui.confirm({
      title: `移除「${target.label}」？`,
      message: '只会从曲库移除，不会删除本地音乐文件。',
      confirmText: '移除',
      danger: true,
    })
    if (!confirmed) return
    await library.removeFolder(target.folder)
    if (ui.view.kind === 'folder' && ui.view.id?.startsWith(target.folder)) goLibrary()
    ui.toast('已从曲库移除', 'success')
  }
}

function onMenuSelect(action: string) {
  const target = menu.value?.playlist
  menu.value = null
  if (!target) return
  if (action === 'shuffle') shufflePlaylist(target)
  if (action === 'create-child') {
    createParent.value = target
    showCreate.value = true
  }
  if (action === 'rename') renameTarget.value = target
  if (action === 'move-root') {
    playlists.move(target.id, null)
    ui.toast('已移到顶层', 'success')
  }
  if (action === 'delete') void deletePlaylist(target)
}

function onReparent(id: string, parentId: string | null) {
  if (id === parentId) return
  if (!playlists.move(id, parentId)) {
    ui.toast('不能把列表移到自己的子列表里', 'error')
    return
  }
  if (parentId) expandPlaylist(parentId)
  ui.toast(parentId ? '已移动到子列表' : '已移到顶层', 'success')
}

function onRootDrop(event: DragEvent) {
  const id = event.dataTransfer?.getData('application/x-moondot-playlist')
  if (id) onReparent(id, null)
}

function openCreate(parent: Playlist | null = null) {
  createParent.value = parent
  showCreate.value = true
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
        <button class="nav-item" :class="{ 'is-active': isActive('albums') }" @click="goAlbums">
          <Disc3 :size="16" />
          <span>专辑</span>
          <span class="nav-count">{{ library.albumCount }}</span>
        </button>
        <button class="nav-item" :class="{ 'is-active': isActive('artists') }" @click="goArtists">
          <MicVocal :size="16" />
          <span>艺术家</span>
          <span class="nav-count">{{ library.artistCount }}</span>
        </button>
        <button class="nav-item" :class="{ 'is-active': isActive('recent') }" @click="goRecent">
          <History :size="16" />
          <span>最近播放</span>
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
        <div
          class="section-head section-drop"
          title="拖动列表到这里可移到顶层"
          @dragover.prevent
          @drop.prevent="onRootDrop"
        >
          <span>播放列表</span>
          <button class="section-add" title="新建播放列表" @click="openCreate(null)">
            <Plus :size="14" />
          </button>
        </div>
        <div v-if="playlists.flatList.length === 0" class="section-empty">
          新建后拖到另一个列表上，即可分层
        </div>
        <div v-else class="section-list">
          <PlaylistNode
            v-for="entry in playlists.children(null)"
            :key="entry.id"
            :playlist="entry"
            :depth="0"
            :expanded="expandedPlaylists"
            :active-id="ui.view.kind === 'playlist' ? (ui.view.id ?? null) : null"
            @open="goPlaylist"
            @toggle="togglePlaylist"
            @context="openMenu"
            @reparent="onReparent"
            @shuffle="shufflePlaylist"
          />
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
          <FolderNode
            v-for="folder in library.data.folders"
            :key="folder"
            :folder="folder"
            :label="library.folderName(folder)"
            :depth="0"
            :active-id="ui.view.kind === 'folder' ? (ui.view.id ?? null) : null"
            @open="goFolder"
            @shuffle="shuffleFolder"
            @context="openFolderMenu"
          />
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
    <ContextMenu
      v-if="folderMenu"
      :items="folderMenuItems"
      :x="folderMenu.x"
      :y="folderMenu.y"
      @select="onFolderMenuSelect"
      @close="folderMenu = null"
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
  padding: 0 8px 0 28px;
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
  padding: 4px 10px 2px 28px;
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
