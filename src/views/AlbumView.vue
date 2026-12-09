<script setup lang="ts">
import { computed, ref } from 'vue'
import { Disc3, Play, Shuffle } from 'lucide-vue-next'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import ContextMenu from '../components/ContextMenu.vue'
import PlaylistPicker from '../components/PlaylistPicker.vue'
import TrackList from '../components/TrackList.vue'
import { albumFolderLabel } from '../lib/albums'
import { useCover } from '../lib/cover'
import { formatTime } from '../lib/format'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Track } from '../types'

const library = useLibraryStore()
const player = usePlayerStore()
const ui = useUiStore()

const album = computed(() => {
  if (ui.view.kind !== 'album' || !ui.view.id) return undefined
  return library.allAlbums.find((item) => item.key === ui.view.id)
})

const cover = useCover(computed(() => album.value?.coverTrack.path ?? null))

const menu = ref<{ x: number; y: number; track: Track } | null>(null)
const pickerTracks = ref<Track[] | null>(null)

const tracks = computed(() => album.value?.tracks ?? [])

const subtitle = computed(() => {
  if (!album.value) return ''
  return album.value.unknown ? albumFolderLabel(album.value) : album.value.albumArtist
})

const chips = computed(() => {
  if (!album.value) return []
  return [
    album.value.year ? String(album.value.year) : '',
    album.value.genre ?? '',
    album.value.discCount > 1 ? `${album.value.discCount} 碟` : '',
    `${album.value.tracks.length} 首`,
    formatTime(album.value.totalDuration),
  ].filter(Boolean)
})

const menuItems = computed<ContextMenuItem[]>(() => {
  const track = menu.value?.track
  if (!track) return []
  const isFavorite = library.isFavorite(track.id)
  return [
    { label: '播放', action: 'play', icon: 'play' },
    { label: '下一首播放', action: 'play-next', icon: 'play' },
    { label: '添加到播放列表', action: 'playlist', icon: 'playlist' },
    { label: isFavorite ? '取消收藏' : '收藏', action: 'favorite', icon: 'heart' },
    {
      label: '编辑标签…',
      action: 'edit-tags',
      icon: 'tag',
      disabled: Boolean(track.cue),
      divider: true,
    },
    { label: '在文件夹中显示', action: 'reveal', icon: 'reveal' },
  ]
})

function onPlay(track: Track) {
  if (player.current?.id === track.id) {
    void player.toggle()
    return
  }
  void player.playTrack(track, tracks.value)
}

function playAll() {
  if (tracks.value.length === 0) return
  void player.playTracks(tracks.value, 0)
}

function shuffleAll() {
  if (tracks.value.length === 0) return
  if (!player.shuffle) player.toggleShuffle()
  void player.playTracks(tracks.value, Math.floor(Math.random() * tracks.value.length))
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
  }
}

function backToAlbums() {
  ui.navigate({ kind: 'albums', title: '专辑' })
}
</script>

<template>
  <section class="album-view">
    <div v-if="album" class="album-head">
      <div class="cover-frame">
        <img v-if="cover" :src="cover.dataUrl" alt="" />
        <Disc3 v-else :size="42" class="muted-icon" />
      </div>

      <div class="head-copy">
        <span class="eyebrow">专辑</span>
        <h1>{{ album.title }}</h1>
        <p class="artist text-ellipsis">{{ subtitle }}</p>
        <div class="chips">
          <span v-for="chip in chips" :key="chip" class="chip">{{ chip }}</span>
        </div>

        <div class="head-actions">
          <button class="btn btn-primary" :disabled="tracks.length === 0" @click="playAll">
            <Play :size="14" fill="currentColor" />
            播放全部
          </button>
          <button class="btn btn-ghost" :disabled="tracks.length === 0" @click="shuffleAll">
            <Shuffle :size="15" />
            随机播放
          </button>
        </div>
      </div>
    </div>

    <div v-else class="empty-state">
      <Disc3 :size="28" class="muted-icon" />
      <h2>这张专辑不在了</h2>
      <p>曲库可能已重新扫描，返回专辑列表查看现有内容。</p>
      <button class="btn btn-ghost" @click="backToAlbums">返回专辑列表</button>
    </div>

    <div v-if="album" class="table-area">
      <div class="table-head track-grid">
        <span class="head-index">#</span>
        <span>标题</span>
        <span class="track-col-album">专辑</span>
        <span class="track-col-format">格式</span>
        <span class="head-duration">时长</span>
        <span />
      </div>

      <TrackList
        :tracks="tracks"
        :active-id="player.current?.id ?? null"
        :playing="player.playing"
        :favorites="library.favoriteSet"
        @play="onPlay"
        @favorite="(track) => library.toggleFavorite(track.id)"
        @contextmenu="openContext"
      />
    </div>

    <ContextMenu
      v-if="menu"
      :items="menuItems"
      :x="menu.x"
      :y="menu.y"
      @select="onMenuSelect"
      @close="menu = null"
    />
    <PlaylistPicker
      v-if="pickerTracks"
      :tracks="pickerTracks"
      @close="pickerTracks = null"
    />
  </section>
</template>

<style scoped>
.album-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: var(--view-pad-top) var(--page-px) 0;
}

.album-head {
  display: flex;
  flex: none;
  gap: 22px;
  padding: 8px 2px 20px;
}

.cover-frame {
  display: grid;
  place-items: center;
  width: 196px;
  height: 196px;
  flex: none;
  border-radius: var(--radius-lg);
  background:
    linear-gradient(145deg, var(--accent-softer), transparent),
    var(--bg-hover);
  box-shadow: var(--shadow-md);
  overflow: hidden;
}

.cover-frame img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.head-copy {
  display: flex;
  flex-direction: column;
  justify-content: flex-end;
  min-width: 0;
  padding-bottom: 2px;
}

.eyebrow {
  display: block;
  margin-bottom: 6px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.12em;
}

h1 {
  font-family: var(--font-display);
  font-size: var(--text-2xl);
  font-weight: 650;
  letter-spacing: -0.02em;
  color: var(--text-primary);
  line-height: 1.15;
}

.artist {
  margin-top: 6px;
  color: var(--text-secondary);
  font-size: var(--text-md);
}

.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 12px;
}

.head-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 18px;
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
  min-height: 300px;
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

.muted-icon {
  color: var(--text-tertiary);
  opacity: 0.75;
}

@media (max-width: 900px) {
  .cover-frame {
    width: 148px;
    height: 148px;
  }

  h1 {
    font-size: var(--text-xl);
  }
}

@media (max-width: 640px) {
  .album-head {
    flex-direction: column;
    gap: 14px;
    padding-bottom: 14px;
  }

  .cover-frame {
    width: 112px;
    height: 112px;
  }

  .head-copy {
    justify-content: flex-start;
  }
}
</style>
