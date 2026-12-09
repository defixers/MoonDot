<script setup lang="ts">
import { computed, ref } from 'vue'
import { Play, Shuffle, UserRound } from 'lucide-vue-next'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import ContextMenu from '../components/ContextMenu.vue'
import CoverThumb from '../components/CoverThumb.vue'
import PlaylistPicker from '../components/PlaylistPicker.vue'
import TrackList from '../components/TrackList.vue'
import { buildArtists, type Album } from '../lib/albums'
import { useCover } from '../lib/cover'
import { formatTime } from '../lib/format'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Track } from '../types'

const library = useLibraryStore()
const player = usePlayerStore()
const ui = useUiStore()

const artist = computed(() => {
  if (ui.view.kind !== 'artist' || !ui.view.id) return undefined
  const name = ui.view.id
  return buildArtists(library.data.tracks, library.allAlbums).find((item) => item.name === name)
})

const cover = useCover(computed(() => artist.value?.coverTrack.path ?? null))

const albums = computed(() => artist.value?.albums ?? [])
const tracks = computed(() => artist.value?.tracks ?? [])

const chips = computed(() => {
  if (!artist.value) return []
  return [
    `${artist.value.albumCount} 张专辑`,
    `${artist.value.trackCount} 首`,
    formatTime(artist.value.totalDuration),
  ]
})

const menu = ref<{ x: number; y: number; track: Track } | null>(null)
const pickerTracks = ref<Track[] | null>(null)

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

function albumMeta(album: Album): string {
  return [album.year ? String(album.year) : '', `${album.tracks.length} 首`]
    .filter(Boolean)
    .join(' · ')
}

function openAlbum(album: Album) {
  ui.navigate({ kind: 'album', id: album.key, title: album.title })
}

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

function backToArtists() {
  ui.navigate({ kind: 'artists', title: '艺术家' })
}
</script>

<template>
  <section class="artist-view">
    <div v-if="artist" class="artist-head">
      <div class="cover-frame">
        <img v-if="cover" :src="cover.dataUrl" alt="" />
        <UserRound v-else :size="42" class="muted-icon" />
      </div>

      <div class="head-copy">
        <span class="eyebrow">艺术家</span>
        <h1>{{ artist.name }}</h1>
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
      <UserRound :size="28" class="muted-icon" />
      <h2>这位艺术家不在了</h2>
      <p>曲库可能已重新扫描，返回艺术家列表查看现有内容。</p>
      <button class="btn btn-ghost" @click="backToArtists">返回艺术家列表</button>
    </div>

    <template v-if="artist">
      <div class="album-strip">
        <button
          v-for="album in albums"
          :key="album.key"
          class="album-card"
          :title="album.title"
          @click="openAlbum(album)"
        >
          <CoverThumb :path="album.coverTrack.path" :alt="album.title" />
          <span class="album-title text-ellipsis">{{ album.title }}</span>
          <span class="album-meta text-ellipsis">{{ albumMeta(album) }}</span>
        </button>
      </div>

      <div class="table-area">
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
    </template>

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
.artist-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: var(--view-pad-top) var(--page-px) 0;
}

.artist-head {
  display: flex;
  flex: none;
  gap: 22px;
  padding: 8px 2px 18px;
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

.album-strip {
  display: flex;
  flex: none;
  flex-wrap: wrap;
  gap: 14px 12px;
  padding: 0 2px 18px;
}

.album-card {
  display: flex;
  flex: 0 0 116px;
  flex-direction: column;
  gap: 4px;
  width: 116px;
  min-width: 0;
  padding: 6px;
  border-radius: var(--radius-md);
  text-align: left;
  cursor: pointer;
  transition: background var(--duration-fast) var(--ease);
}

.album-card:hover {
  background: var(--bg-hover);
}

.album-card :deep(.cover-thumb) {
  margin-bottom: 4px;
  box-shadow: var(--shadow-sm);
  transition: transform var(--duration-base) var(--ease);
}

.album-card:hover :deep(.cover-thumb) {
  transform: translateY(-2px);
}

.album-title {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 550;
}

.album-meta {
  color: var(--text-tertiary);
  font-size: 10px;
  letter-spacing: 0.02em;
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
  .artist-head {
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

@media (max-height: 680px) {
  .cover-frame {
    width: 148px;
    height: 148px;
  }

  h1 {
    font-size: var(--text-xl);
  }

  .album-card {
    flex-basis: 96px;
    width: 96px;
  }
}
</style>
