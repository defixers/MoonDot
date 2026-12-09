<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, watch } from 'vue'
import {
  ArrowUpDown,
  Check,
  Folder,
  FolderPlus,
  Heart,
  History,
  ListMusic,
  LoaderCircle,
  Music2,
  Play,
  RefreshCw,
  Search,
  Shuffle,
  Trash2,
} from 'lucide-vue-next'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import BatchTagEditor from '../components/BatchTagEditor.vue'
import ContextMenu from '../components/ContextMenu.vue'
import MoonLogo from '../components/MoonLogo.vue'
import PlaylistPicker from '../components/PlaylistPicker.vue'
import SelectionBar from '../components/SelectionBar.vue'
import TrackList from '../components/TrackList.vue'
import TrackRow from '../components/TrackRow.vue'
import { useSelection } from '../composables/useSelection'
import { folderLabel } from '../lib/format'
import { clearRecent, recentDayLabel, recentEntries } from '../lib/recent'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { usePlaylistsStore } from '../stores/playlists'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Track } from '../types'

type SortKey = 'default' | 'title' | 'artist' | 'album' | 'duration' | 'added'

const library = useLibraryStore()
const playlists = usePlaylistsStore()
const player = usePlayerStore()
const ui = useUiStore()

const sortKey = ref<SortKey>('default')
const menu = ref<{ x: number; y: number; track: Track } | null>(null)
const pickerTracks = ref<Track[] | null>(null)
const batchTracks = ref<Track[] | null>(null)

const sortOptions: { value: SortKey; label: string }[] = [
  { value: 'default', label: '默认排序' },
  { value: 'title', label: '标题' },
  { value: 'artist', label: '艺术家' },
  { value: 'album', label: '专辑' },
  { value: 'duration', label: '时长' },
  { value: 'added', label: '最近添加' },
]

const currentPlaylist = computed(() =>
  ui.view.kind === 'playlist' && ui.view.id ? playlists.get(ui.view.id) : undefined,
)

const canRemoveFolder = computed(
  () => ui.view.kind === 'folder' && !!ui.view.id && library.isFolderRoot(ui.view.id),
)

const recentRows = computed(() =>
  recentEntries.value
    .map((entry) => ({ entry, track: library.trackById(entry.id) }))
    .filter(
      (row): row is { entry: (typeof recentEntries.value)[number]; track: Track } =>
        !!row.track,
    ),
)

const baseTracks = computed<Track[]>(() => {
  if (ui.view.kind === 'favorites') {
    return library.data.tracks.filter((track) => library.favoriteSet.has(track.id))
  }
  if (ui.view.kind === 'folder' && ui.view.id) {
    return library.folderTracksDeep(ui.view.id)
  }
  if (ui.view.kind === 'playlist' && currentPlaylist.value) {
    return playlists
      .trackIdsDeep(currentPlaylist.value.id)
      .map((id) => library.trackById(id))
      .filter((track): track is Track => !!track)
  }
  // Keep the stored order (newest first); sort / search are applied on top.
  if (ui.view.kind === 'recent') return recentRows.value.map((row) => row.track)
  return library.data.tracks
})

const filteredTracks = computed<Track[]>(() => {
  const query = ui.search.trim().toLowerCase()
  if (!query) return baseTracks.value
  return baseTracks.value.filter((track) => {
    const haystack = [
      track.title,
      track.artist,
      track.album,
      track.albumArtist ?? '',
      track.genre ?? '',
      track.format,
    ]
      .join(' ')
      .toLowerCase()
    return haystack.includes(query)
  })
})

const displayTracks = computed<Track[]>(() => {
  const list = [...filteredTracks.value]
  switch (sortKey.value) {
    case 'title':
      return list.sort((a, b) => a.title.localeCompare(b.title, 'zh'))
    case 'artist':
      return list.sort((a, b) => a.artist.localeCompare(b.artist, 'zh'))
    case 'album':
      return list.sort((a, b) => a.album.localeCompare(b.album, 'zh'))
    case 'duration':
      return list.sort((a, b) => b.duration - a.duration)
    case 'added':
      return list.sort((a, b) => b.modified - a.modified)
    default:
      return list
  }
})

const selection = useSelection(() => displayTracks.value.map((track) => track.id))
const selectedIds = computed(() => selection.selected.value)
const selectedCount = computed(() => selection.count.value)
const selectedTracks = computed(() =>
  displayTracks.value.filter((track) => selection.has(track.id)),
)
/** The recent view is a grouped timeline; batch actions stay on the table list. */
const selectable = computed(() => ui.view.kind !== 'recent')
const allSelected = computed(
  () =>
    displayTracks.value.length > 0 &&
    selection.count.value === displayTracks.value.length,
)
const allFavorite = computed(
  () =>
    selectedTracks.value.length > 0 &&
    selectedTracks.value.every((track) => library.isFavorite(track.id)),
)
const removableSelection = computed(
  () => ui.view.kind === 'playlist' && !!ui.view.id,
)

const title = computed(() => {
  if (ui.view.kind === 'favorites') return '我的收藏'
  if (ui.view.kind === 'playlist') return currentPlaylist.value?.name ?? '播放列表'
  if (ui.view.kind === 'folder') return ui.view.title || '文件夹'
  if (ui.view.kind === 'recent') return '最近播放'
  return '全部音乐'
})

/** Recent view keeps the stored newest-first order but groups rows by day. */
const recentGroups = computed(() => {
  const query = ui.search.trim().toLowerCase()
  const groups: { label: string; rows: { track: Track; index: number }[] }[] = []
  let position = 0
  for (const row of recentRows.value) {
    if (query) {
      const haystack = [row.track.title, row.track.artist, row.track.album]
        .join(' ')
        .toLowerCase()
      if (!haystack.includes(query)) continue
    }
    const label = recentDayLabel(row.entry.playedAt)
    const last = groups[groups.length - 1]
    const item = { track: row.track, index: position }
    position += 1
    if (last && last.label === label) last.rows.push(item)
    else groups.push({ label, rows: [item] })
  }
  return groups
})

async function clearRecentHistory() {
  const confirmed = await ui.confirm({
    title: '清空最近播放记录？',
    message: '只会清空播放历史，不会影响曲库中的音乐文件。',
    confirmText: '清空',
    danger: true,
  })
  if (!confirmed) return
  clearRecent()
  ui.toast('最近播放记录已清空', 'success')
}

const eyebrow = computed(() => {
  if (ui.view.kind === 'favorites') return '曲库'
  if (ui.view.kind === 'playlist') return '播放列表'
  if (ui.view.kind === 'folder') return '文件夹'
  return '曲库'
})

const description = computed(() => {
  if (ui.view.kind === 'folder') return ui.view.id ?? ''
  return ''
})

const emptyKind = computed(() => {
  if (ui.view.kind === 'library' && library.data.folders.length === 0) return 'no-folders'
  if (library.scanning && displayTracks.value.length === 0) return 'scanning'
  if (ui.search.trim()) return 'search'
  if (ui.view.kind === 'favorites') return 'favorites'
  if (ui.view.kind === 'playlist') return 'playlist'
  if (ui.view.kind === 'folder') return 'folder'
  return 'library'
})

const scanFolder = computed(() => {
  const progress = library.scanProgress
  return progress?.folder ? folderLabel(progress.folder) : ''
})

const menuItems = computed<ContextMenuItem[]>(() => {
  const track = menu.value?.track
  if (!track) return []
  const isFavorite = library.isFavorite(track.id)
  const items: ContextMenuItem[] = [
    { label: '播放', action: 'play', icon: 'play' },
    { label: '下一首播放', action: 'play-next', icon: 'play' },
    { label: '添加到播放列表', action: 'playlist', icon: 'playlist' },
    {
      label: isFavorite ? '取消收藏' : '收藏',
      action: 'favorite',
      icon: 'heart',
    },
    {
      label: '编辑标签…',
      action: 'edit-tags',
      icon: 'tag',
      disabled: Boolean(track.cue),
      divider: true,
    },
    { label: '在文件夹中显示', action: 'reveal', icon: 'reveal' },
  ]
  if (ui.view.kind === 'playlist' && ui.view.id) {
    items.push({
      label: '从播放列表移除',
      action: 'remove',
      icon: 'remove',
      danger: true,
      divider: true,
    })
  }
  return items
})

watch(
  () => ui.view,
  () => {
    sortKey.value = 'default'
    selection.clear()
  },
)

watch([() => ui.search, sortKey], () => {
  selection.clear()
})

function onSelect(track: Track, event: MouseEvent) {
  // Checkbox clicks carry no modifiers; Shift extends from the last anchor.
  if (event.shiftKey) selection.selectRange(track.id)
  else selection.toggle(track.id)
}

function toggleSelectAll() {
  if (allSelected.value) selection.clear()
  else selection.selectAll()
}

function addSelectionToPlaylist() {
  if (selectedTracks.value.length === 0) return
  pickerTracks.value = [...selectedTracks.value]
}

function openBatchEditor() {
  if (selectedTracks.value.length === 0) return
  batchTracks.value = [...selectedTracks.value]
}

function closeBatchEditor() {
  batchTracks.value = null
  selection.clear()
}

function toggleSelectionFavorite() {
  const ids = selectedTracks.value.map((track) => track.id)
  library.setFavorites(ids, !allFavorite.value)
  selection.clear()
}

function removeSelectionFromPlaylist() {
  if (ui.view.kind !== 'playlist' || !ui.view.id) return
  const count = selectedTracks.value.length
  for (const track of selectedTracks.value) playlists.removeTrack(ui.view.id, track.id)
  selection.clear()
  ui.toast(`已从播放列表移除 ${count} 首`, 'success')
}

function isTypingTarget(target: EventTarget | null): boolean {
  if (!(target instanceof HTMLElement)) return false
  return (
    target.tagName === 'INPUT' ||
    target.tagName === 'TEXTAREA' ||
    target.tagName === 'SELECT' ||
    target.isContentEditable
  )
}

function onKeydown(event: KeyboardEvent) {
  if (!selectable.value || isTypingTarget(event.target)) return
  if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'a') {
    if (displayTracks.value.length === 0) return
    event.preventDefault()
    selection.selectAll()
    return
  }
  if (event.key === 'Escape' && selection.count.value > 0) {
    event.preventDefault()
    selection.clear()
  }
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
})

function onPlay(track: Track) {
  if (player.current?.id === track.id) {
    void player.toggle()
    return
  }
  void player.playTrack(track, displayTracks.value)
}

function playAll() {
  if (displayTracks.value.length === 0) return
  void player.playTracks(displayTracks.value, 0)
}

function shuffleAll() {
  if (displayTracks.value.length === 0) return
  if (!player.shuffle) player.toggleShuffle()
  const index = Math.floor(Math.random() * displayTracks.value.length)
  void player.playTracks(displayTracks.value, index)
}

function toggleFavorite(track: Track) {
  library.toggleFavorite(track.id)
}

function openContext(track: Track, event: MouseEvent) {
  menu.value = { x: event.clientX, y: event.clientY, track }
}

async function onMenuSelect(action: string) {
  const track = menu.value?.track
  menu.value = null
  if (!track) return
  switch (action) {
    case 'play':
      onPlay(track)
      break
    case 'play-next':
      player.playNextInQueue(track)
      break
    case 'playlist':
      pickerTracks.value = [track]
      break
    case 'favorite':
      library.toggleFavorite(track.id)
      break
    case 'edit-tags':
      ui.editTags(track)
      break
    case 'reveal':
      try {
        await revealItemInDir(track.path)
      } catch (error) {
        ui.toast(`无法打开文件夹：${String(error)}`, 'error')
      }
      break
    case 'remove':
      if (ui.view.kind === 'playlist' && ui.view.id) {
        playlists.removeTrack(ui.view.id, track.id)
        ui.toast('已从播放列表移除', 'success')
      }
      break
  }
}

async function removeFolder() {
  if (ui.view.kind !== 'folder' || !ui.view.id) return
  const confirmed = await ui.confirm({
    title: '移除此文件夹？',
    message: '只会从曲库中移除，不会删除电脑中的音乐文件。',
    confirmText: '移除',
    danger: true,
  })
  if (!confirmed) return
  const folder = ui.view.id
  await library.removeFolder(folder)
  ui.navigate({ kind: 'library', title: '全部音乐' })
}

async function addFolder() {
  await library.addFolder()
}
</script>

<template>
  <section class="library-view">
    <header class="view-header">
      <div class="header-main">
        <div class="heading">
          <span class="eyebrow">{{ eyebrow }}</span>
          <h1>
            {{ title }}
            <span class="count">{{ displayTracks.length }} 首</span>
          </h1>
          <p v-if="description" class="description text-ellipsis" :title="description">{{ description }}</p>
        </div>

        <div class="header-actions">
          <label v-if="ui.view.kind !== 'recent'" class="sort-field" title="排序">
            <ArrowUpDown :size="14" />
            <select v-model="sortKey" class="sort-select">
              <option v-for="option in sortOptions" :key="option.value" :value="option.value">
                {{ option.label }}
              </option>
            </select>
          </label>

          <button
            v-if="ui.view.kind === 'recent'"
            class="btn btn-ghost"
            :disabled="recentEntries.length === 0"
            @click="clearRecentHistory"
          >
            <Trash2 :size="15" />
            清空记录
          </button>

          <button
            v-if="ui.view.kind === 'library'"
            class="btn btn-ghost"
            :disabled="library.scanning"
            @click="addFolder"
          >
            <FolderPlus :size="15" />
            添加文件夹
          </button>
          <button
            v-if="ui.view.kind === 'library' || ui.view.kind === 'folder'"
            class="icon-btn"
            title="刷新曲库"
            :disabled="library.scanning"
            @click="library.rescan()"
          >
            <RefreshCw :size="15" :class="{ spin: library.scanning }" />
          </button>
          <button
            v-if="canRemoveFolder"
            class="icon-btn"
            title="移除此文件夹"
            :disabled="library.scanning"
            @click="removeFolder"
          >
            <Trash2 :size="15" />
          </button>
          <button
            class="btn btn-ghost"
            :disabled="displayTracks.length === 0"
            @click="shuffleAll"
          >
            <Shuffle :size="15" />
            随机
          </button>
          <button
            class="btn btn-primary"
            :disabled="displayTracks.length === 0"
            @click="playAll"
          >
            <Play :size="14" fill="currentColor" />
            播放全部
          </button>
        </div>
      </div>

      <div v-if="library.scanning" class="scan-strip">
        <div class="scan-copy">
          <LoaderCircle :size="13" class="spin" />
          <span>
            正在扫描{{ scanFolder ? ` · ${scanFolder}` : '' }}
            <template v-if="library.scanProgress?.total">
              （{{ library.scanProgress.scanned }} / {{ library.scanProgress.total
              }}<template v-if="library.scanProgress.reused">
                · 复用 {{ library.scanProgress.reused }} 首</template
              >）
            </template>
            <template v-else-if="library.scanProgress?.reused">
              （复用 {{ library.scanProgress.reused }} 首）
            </template>
          </span>
        </div>
        <div class="scan-track">
          <span :style="{ width: `${library.scanPercent}%` }" />
        </div>
      </div>
    </header>

    <div v-if="ui.view.kind === 'recent'" class="recent-area">
      <div v-if="displayTracks.length > 0" class="recent-scroll scroll-area">
        <section v-for="group in recentGroups" :key="group.label" class="recent-group">
          <h2 class="recent-day">{{ group.label }}</h2>
          <TrackRow
            v-for="row in group.rows"
            :key="row.track.id"
            :track="row.track"
            :index="row.index"
            :active="player.current?.id === row.track.id"
            :playing="player.playing"
            :favorite="library.favoriteSet.has(row.track.id)"
            @play="onPlay"
            @favorite="toggleFavorite"
            @contextmenu="openContext"
          />
        </section>
      </div>

      <div v-else class="empty-state">
        <template v-if="ui.search.trim()">
          <Search :size="28" class="muted-icon" />
          <h2>没有找到匹配的歌曲</h2>
          <button class="btn btn-ghost" @click="ui.search = ''">清除搜索</button>
        </template>
        <template v-else>
          <History :size="28" class="muted-icon" />
          <h2>最近播放为空</h2>
          <p>播放过的歌曲会出现在这里。</p>
        </template>
      </div>
    </div>

    <div v-else class="table-area">
      <div v-if="displayTracks.length > 0" class="table-head track-grid is-selectable">
        <button
          class="head-check"
          :class="{ 'is-checked': allSelected }"
          :title="allSelected ? '取消全选' : '全选'"
          @click="toggleSelectAll"
        >
          <Check v-if="allSelected" :size="11" />
        </button>
        <span class="head-index">#</span>
        <span>标题</span>
        <span class="track-col-album">专辑</span>
        <span class="track-col-format">格式</span>
        <span class="head-duration">时长</span>
        <span />
      </div>

      <TrackList
        v-if="displayTracks.length > 0"
        :tracks="displayTracks"
        :active-id="player.current?.id ?? null"
        :playing="player.playing"
        :favorites="library.favoriteSet"
        :selected="selectedIds"
        :selectable="selectable"
        @play="onPlay"
        @favorite="toggleFavorite"
        @contextmenu="openContext"
        @select="onSelect"
      />

      <div v-else class="empty-state">
        <template v-if="emptyKind === 'no-folders'">
          <MoonLogo :size="58" />
          <h2>曲库为空</h2>
          <button class="btn btn-primary" @click="addFolder">
            <FolderPlus :size="15" />
            添加音乐文件夹
          </button>
        </template>
        <template v-else-if="emptyKind === 'scanning'">
          <LoaderCircle :size="30" class="spin muted-icon" />
          <h2>正在扫描音乐</h2>
        </template>
        <template v-else-if="emptyKind === 'search'">
          <Search :size="28" class="muted-icon" />
          <h2>没有找到匹配的歌曲</h2>
          <button class="btn btn-ghost" @click="ui.search = ''">清除搜索</button>
        </template>
        <template v-else-if="emptyKind === 'favorites'">
          <Heart :size="28" class="muted-icon" />
          <h2>暂无收藏</h2>
          <p>点击歌曲右侧的红心即可收藏。</p>
        </template>
        <template v-else-if="emptyKind === 'playlist'">
          <ListMusic :size="28" class="muted-icon" />
          <h2>播放列表为空</h2>
          <p>右键歌曲可添加。</p>
        </template>
        <template v-else-if="emptyKind === 'folder'">
          <Folder :size="28" class="muted-icon" />
          <h2>文件夹为空</h2>
        </template>
        <template v-else>
          <Music2 :size="28" class="muted-icon" />
          <h2>曲库为空</h2>
          <p>添加音乐文件夹以开始使用。</p>
          <button class="btn btn-primary" @click="addFolder">
            <FolderPlus :size="15" />
            添加音乐文件夹
          </button>
        </template>
      </div>
    </div>

    <SelectionBar
      v-if="selectedCount > 0"
      :count="selectedCount"
      :all-selected="allSelected"
      :all-favorite="allFavorite"
      :removable="removableSelection"
      @clear="selection.clear"
      @select-all="selection.selectAll"
      @edit="openBatchEditor"
      @playlist="addSelectionToPlaylist"
      @toggle-favorite="toggleSelectionFavorite"
      @remove="removeSelectionFromPlaylist"
    />

    <ContextMenu
      v-if="menu"
      :items="menuItems"
      :x="menu.x"
      :y="menu.y"
      @select="onMenuSelect"
      @close="menu = null"
    />
    <BatchTagEditor v-if="batchTracks" :tracks="batchTracks" @close="closeBatchEditor" />
    <PlaylistPicker
      v-if="pickerTracks"
      :tracks="pickerTracks"
      @close="pickerTracks = null"
    />
  </section>
</template>

<style scoped>
.library-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: var(--view-pad-top) var(--page-px) 0;
}

.view-header {
  flex: none;
  padding: 2px 2px 12px;
}

.header-main {
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  gap: 22px;
  flex-wrap: wrap;
}

.heading {
  min-width: 0;
  padding-bottom: 2px;
}

.eyebrow {
  display: block;
  margin-bottom: 5px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.12em;
}

h1 {
  display: flex;
  align-items: baseline;
  gap: 10px;
  font-family: var(--font-display);
  font-size: var(--text-xl);
  font-weight: 650;
  letter-spacing: -0.02em;
  color: var(--text-primary);
  line-height: 1.15;
}

.count {
  color: var(--text-tertiary);
  font-family: var(--font-sans);
  font-size: var(--text-xs);
  font-weight: 500;
  letter-spacing: 0;
}

.description {
  max-width: 520px;
  margin-top: 6px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
  padding-bottom: 1px;
}

.sort-field {
  display: flex;
  align-items: center;
  gap: 6px;
  height: 34px;
  padding: 0 8px 0 11px;
  border: 1px solid var(--border);
  border-radius: var(--radius-full);
  color: var(--text-tertiary);
  cursor: pointer;
}

.sort-field:hover {
  border-color: var(--border-strong);
}

.sort-select {
  height: 100%;
  padding: 0 2px;
  border: 0;
  background: transparent;
  color: var(--text-secondary);
  font-size: var(--text-sm);
  cursor: pointer;
  outline: none;
}

.sort-select option {
  background: var(--bg-elevated);
  color: var(--text-primary);
}

.scan-strip {
  display: flex;
  align-items: center;
  gap: 12px;
  margin-top: 13px;
  padding: 8px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--bg-elevated);
}

.scan-copy {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--text-secondary);
  font-size: var(--text-xs);
  white-space: nowrap;
}

.scan-copy .spin {
  color: var(--accent);
}

.scan-track {
  flex: 1;
  height: 3px;
  border-radius: var(--radius-full);
  background: var(--bg-hover);
  overflow: hidden;
}

.scan-track span {
  display: block;
  height: 100%;
  border-radius: inherit;
  background: var(--accent);
  transition: width 240ms var(--ease);
}

.table-area {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}

.table-head {
  flex: none;
  height: 30px;
  margin-right: var(--scrollbar-width);
  padding-top: 2px;
  padding-bottom: 4px;
  border-bottom: 1px solid var(--border);
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.07em;
}

.head-index {
  text-align: center;
}

.head-check {
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  margin: 0 auto;
  border: 1px solid var(--border-strong);
  border-radius: 4px;
  background: transparent;
  color: var(--accent-contrast);
}

.head-check:hover {
  border-color: var(--accent);
}

.head-check.is-checked {
  border-color: var(--accent);
  background: var(--accent);
}

.head-duration {
  text-align: right;
}

.empty-state {
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 10px;
  min-height: 280px;
  padding: 30px 20px 60px;
  text-align: center;
}

.empty-state h2 {
  font-family: var(--font-display);
  font-size: var(--text-lg);
  font-weight: 650;
  color: var(--text-primary);
}

.empty-state p {
  max-width: 340px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
  line-height: 1.6;
}

.empty-state .btn {
  margin-top: 8px;
}

.recent-area {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
}

.recent-scroll {
  flex: 1;
  min-height: 0;
  padding: 2px 2px 24px;
  scrollbar-gutter: stable;
}

.recent-group {
  margin-bottom: 10px;
}

.recent-day {
  position: sticky;
  top: 0;
  z-index: 1;
  padding: 8px 3px 6px;
  background: var(--bg-app);
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.06em;
}

.muted-icon {
  color: var(--text-tertiary);
  opacity: 0.75;
}

.spin {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 1100px) {
  .header-main {
    align-items: flex-start;
    flex-direction: column;
    gap: 12px;
  }

  .header-actions {
    width: 100%;
  }
}
</style>
