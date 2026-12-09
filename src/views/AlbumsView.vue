<script setup lang="ts">
import { computed, ref } from 'vue'
import { ArrowUpDown, Disc3, FolderPlus, Search } from 'lucide-vue-next'
import CoverThumb from '../components/CoverThumb.vue'
import {
  albumFolderLabel,
  filterAlbums,
  sortAlbums,
  type Album,
  type AlbumSort,
} from '../lib/albums'
import { useLibraryStore } from '../stores/library'
import { useUiStore } from '../stores/ui'

const library = useLibraryStore()
const ui = useUiStore()

const sort = ref<AlbumSort>('title')
const query = ref('')

const sortOptions: { value: AlbumSort; label: string }[] = [
  { value: 'title', label: '专辑名' },
  { value: 'artist', label: '艺术家' },
  { value: 'year', label: '年份' },
  { value: 'added', label: '最近添加' },
]

const albums = computed(() =>
  sortAlbums(filterAlbums(library.allAlbums, query.value), sort.value),
)

function open(album: Album) {
  ui.navigate({ kind: 'album', id: album.key, title: album.title })
}

function subtitle(album: Album): string {
  return album.unknown ? albumFolderLabel(album) : album.albumArtist
}

function meta(album: Album): string {
  return [album.year ? String(album.year) : '', `${album.tracks.length} 首`]
    .filter(Boolean)
    .join(' · ')
}
</script>

<template>
  <section class="browse-view">
    <header class="view-header">
      <div class="heading">
        <span class="eyebrow">曲库</span>
        <h1>专辑 <span class="count">{{ albums.length }} 张</span></h1>
      </div>

      <div class="header-actions">
        <label class="field filter-field">
          <Search :size="14" />
          <input v-model="query" type="search" placeholder="过滤专辑 / 艺术家" />
        </label>
        <label class="sort-field" title="排序">
          <ArrowUpDown :size="14" />
          <select v-model="sort" class="sort-select">
            <option v-for="option in sortOptions" :key="option.value" :value="option.value">
              {{ option.label }}
            </option>
          </select>
        </label>
      </div>
    </header>

    <div class="album-scroll scroll-area">
      <div v-if="albums.length > 0" class="album-grid">
        <button
          v-for="album in albums"
          :key="album.key"
          class="album-card"
          :title="album.title"
          @click="open(album)"
        >
          <CoverThumb :path="album.coverTrack.path" :alt="album.title" />
          <span class="album-title text-ellipsis">{{ album.title }}</span>
          <span class="album-sub text-ellipsis">{{ subtitle(album) }}</span>
          <span class="album-meta">{{ meta(album) }}</span>
        </button>
      </div>

      <div v-else class="empty-state">
        <Disc3 :size="28" class="muted-icon" />
        <template v-if="library.data.folders.length === 0">
          <h2>还没有音乐</h2>
          <p>添加音乐文件夹后，这里会按专辑整理你的曲库。</p>
          <button class="btn btn-primary" @click="library.addFolder()">
            <FolderPlus :size="15" />
            添加音乐文件夹
          </button>
        </template>
        <template v-else-if="query.trim()">
          <h2>没有找到匹配的专辑</h2>
          <button class="btn btn-ghost" @click="query = ''">清除过滤</button>
        </template>
        <template v-else>
          <h2>暂无专辑</h2>
          <p>曲目缺少专辑信息时，会按文件夹分组显示。</p>
        </template>
      </div>
    </div>
  </section>
</template>

<style scoped>
.browse-view {
  display: flex;
  flex-direction: column;
  height: 100%;
  min-height: 0;
  padding: var(--view-pad-top) var(--page-px) 0;
}

.view-header {
  display: flex;
  flex: none;
  align-items: flex-end;
  justify-content: space-between;
  gap: 22px;
  flex-wrap: wrap;
  padding: 2px 2px 16px;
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

.header-actions {
  display: flex;
  align-items: center;
  gap: 8px;
  flex-wrap: wrap;
}

.filter-field {
  display: flex;
  align-items: center;
  gap: 7px;
  width: 210px;
  height: 34px;
  padding: 0 11px;
  border-radius: var(--radius-full);
  color: var(--text-tertiary);
}

.filter-field input {
  flex: 1;
  min-width: 0;
  height: 100%;
  border: 0;
  background: transparent;
  color: var(--text-primary);
  font-size: var(--text-sm);
  outline: none;
}

.filter-field input::placeholder {
  color: var(--text-tertiary);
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

.album-scroll {
  flex: 1;
  min-height: 0;
  padding: 2px 2px 24px;
  scrollbar-gutter: stable;
}

.album-grid {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(146px, 1fr));
  gap: 20px 16px;
}

.album-card {
  display: flex;
  flex-direction: column;
  gap: 5px;
  min-width: 0;
  padding: 8px;
  border-radius: var(--radius-md);
  text-align: left;
  cursor: pointer;
  transition: background var(--duration-fast) var(--ease);
}

.album-card:hover {
  background: var(--bg-hover);
}

.album-card :deep(.cover-thumb) {
  margin-bottom: 6px;
  box-shadow: var(--shadow-sm);
  transition: transform var(--duration-base) var(--ease);
}

.album-card:hover :deep(.cover-thumb) {
  transform: translateY(-2px);
}

.album-title {
  color: var(--text-primary);
  font-size: var(--text-base);
  font-weight: 550;
}

.album-sub {
  color: var(--text-secondary);
  font-size: var(--text-xs);
}

.album-meta {
  color: var(--text-tertiary);
  font-size: 10px;
  letter-spacing: 0.02em;
}

.empty-state {
  display: flex;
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

.empty-state .btn {
  margin-top: 8px;
}

.muted-icon {
  color: var(--text-tertiary);
  opacity: 0.75;
}

@media (max-width: 1100px) {
  .view-header {
    align-items: flex-start;
    flex-direction: column;
    gap: 12px;
  }

  .header-actions {
    width: 100%;
  }
}
</style>
