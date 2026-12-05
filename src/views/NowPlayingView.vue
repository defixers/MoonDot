<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import {
  Heart,
  ListPlus,
  LoaderCircle,
  MicVocal,
  Music2,
  Pencil,
  Play,
} from 'lucide-vue-next'
import MoonLogo from '../components/MoonLogo.vue'
import PlaylistPicker from '../components/PlaylistPicker.vue'
import { useCover } from '../lib/cover'
import { qualityLabel } from '../lib/format'
import { activeLyricIndex, parseLyrics } from '../lib/lyrics'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'

const player = usePlayerStore()
const library = useLibraryStore()
const ui = useUiStore()

const showPicker = ref(false)
const lyricsScroller = ref<HTMLElement | null>(null)
const followLyrics = ref(true)
let followTimer: number | null = null

const current = computed(() => player.current)
const cover = useCover(computed(() => current.value?.path ?? null))
const parsedLyrics = computed(() =>
  player.lyrics?.text ? parseLyrics(player.lyrics.text) : null,
)
const isPlain = computed(() => parsedLyrics.value?.plain ?? false)
const activeIndex = computed(() => {
  if (!parsedLyrics.value || parsedLyrics.value.plain) return -1
  return activeLyricIndex(parsedLyrics.value.lines, player.position)
})
const favorite = computed(() =>
  current.value ? library.isFavorite(current.value.id) : false,
)
const title = computed(() => current.value?.title || '未知曲目')
const artist = computed(() => current.value?.artist || '未知艺术家')
const album = computed(() => current.value?.album || '未知专辑')
const year = computed(() => current.value?.year ?? null)

const chips = computed(() => {
  const track = current.value
  if (!track) return []
  const values: string[] = [track.format.toUpperCase()]
  const quality = qualityLabel(track)
  if (quality !== track.format) values.push(quality)
  if (track.lossless) values.push('无损')
  return values
})

const lyricsSource = computed(() => {
  if (!player.lyrics) return ''
  return player.lyrics.source === 'sidecar' ? 'LRC 文件' : '内嵌歌词'
})

function scrollActiveLine() {
  if (!followLyrics.value || activeIndex.value < 0 || !lyricsScroller.value) return
  const line = lyricsScroller.value.querySelector<HTMLElement>(
    `[data-line="${activeIndex.value}"]`,
  )
  line?.scrollIntoView({ block: 'center', behavior: 'smooth' })
}

function onLyricsWheel() {
  followLyrics.value = false
  if (followTimer !== null) window.clearTimeout(followTimer)
  followTimer = window.setTimeout(() => {
    followLyrics.value = true
    scrollActiveLine()
  }, 3500)
}

function seekToLine(time: number) {
  if (isPlain.value) return
  followLyrics.value = true
  void player.seek(time)
}

function togglePlay() {
  void player.toggle()
}

function editCurrent() {
  if (current.value) ui.editTags(current.value)
}

function toggleFavorite() {
  if (current.value) library.toggleFavorite(current.value.id)
}

function openLibrary() {
  ui.navigate({ kind: 'library', title: '全部音乐' })
}

watch(activeIndex, async () => {
  await nextTick()
  scrollActiveLine()
})

watch(
  () => current.value?.id,
  async () => {
    followLyrics.value = true
    await nextTick()
    if (lyricsScroller.value) lyricsScroller.value.scrollTop = 0
  },
)
</script>

<template>
  <section class="now-view">
    <div class="backdrop">
      <img v-if="cover" :src="cover.dataUrl" alt="" class="backdrop-image" />
      <div class="backdrop-tint" />
      <div class="backdrop-fade" />
    </div>

    <div v-if="!current" class="now-empty">
      <MoonLogo :size="62" />
      <h2>暂无播放</h2>
      <button class="btn btn-primary" @click="openLibrary">
        <Play :size="14" fill="currentColor" />
        去曲库
      </button>
    </div>

    <div v-else class="now-content">
      <div class="artwork-column">
        <div class="artwork">
          <img v-if="cover" :src="cover.dataUrl" alt="" />
          <div v-else class="artwork-fallback">
            <MoonLogo :size="76" />
            <span>MoonDot</span>
          </div>
        </div>

        <div class="track-info">
          <h1 class="now-title">{{ title }}</h1>
          <p class="now-artist">{{ artist }}</p>
          <p class="now-album">
            {{ album }}
            <span v-if="year"> · {{ year }}</span>
          </p>

          <div class="chips">
            <span v-for="chip in chips" :key="chip" class="chip">{{ chip }}</span>
          </div>

          <div class="info-actions">
            <button class="btn btn-ghost btn-sm" :class="{ 'is-fav': favorite }" @click="toggleFavorite">
              <Heart :size="14" :fill="favorite ? 'currentColor' : 'none'" />
              {{ favorite ? '已收藏' : '收藏' }}
            </button>
            <button class="btn btn-ghost btn-sm" @click="showPicker = true">
              <ListPlus :size="14" />
              加入歌单
            </button>
            <button
              class="btn btn-ghost btn-sm"
              :disabled="Boolean(current.cue)"
              @click="editCurrent"
            >
              <Pencil :size="14" />
              编辑标签
            </button>
            <button class="btn btn-soft btn-sm" @click="togglePlay">
              <LoaderCircle v-if="player.loading" :size="14" class="spin" />
              <template v-else>{{ player.playing ? '暂停' : '播放' }}</template>
            </button>
          </div>
        </div>
      </div>

      <div class="lyrics-panel">
        <header class="lyrics-head">
          <div class="lyrics-title">
            <MicVocal :size="15" />
            <span>歌词</span>
          </div>
          <span v-if="lyricsSource" class="chip">{{ lyricsSource }}</span>
        </header>

        <div
          ref="lyricsScroller"
          class="lyrics-scroll scroll-area"
          @wheel.passive="onLyricsWheel"
        >
          <div v-if="player.lyricsLoading" class="lyrics-status">
            <LoaderCircle :size="18" class="spin" />
            <span>正在读取歌词…</span>
          </div>

          <template v-else-if="parsedLyrics">
            <div v-if="isPlain" class="lyrics-plain">
              <p v-for="(line, index) in parsedLyrics.lines" :key="index">{{ line.text }}</p>
            </div>
            <div v-else class="lyrics-timed">
              <button
                v-for="(line, index) in parsedLyrics.lines"
                :key="`${line.time}-${index}`"
                :data-line="index"
                class="lyric-line"
                :class="{
                  'is-active': index === activeIndex,
                  'is-past': index < activeIndex,
                }"
                @click="seekToLine(line.time)"
              >
                {{ line.text }}
              </button>
            </div>
          </template>

          <div v-else class="lyrics-status">
            <Music2 :size="18" />
            <div class="status-copy">
              <span>这首歌还没有歌词</span>
              <span class="status-hint">支持同名 .lrc 文件。</span>
            </div>
          </div>
        </div>
      </div>
    </div>

    <PlaylistPicker
      v-if="showPicker && current"
      :tracks="[current]"
      @close="showPicker = false"
    />
  </section>
</template>

<style scoped>
.now-view {
  position: relative;
  display: flex;
  height: 100%;
  min-height: 0;
  overflow: hidden;
}

.backdrop {
  position: absolute;
  inset: 0;
  overflow: hidden;
  pointer-events: none;
}

.backdrop-image {
  position: absolute;
  inset: -12%;
  width: 124%;
  height: 124%;
  object-fit: cover;
  filter: blur(56px) saturate(1.15);
  opacity: 0.5;
  transform: scale(1.05);
}

.backdrop-tint {
  position: absolute;
  inset: 0;
  background: color-mix(in srgb, var(--bg-app) 46%, transparent);
}

.backdrop-fade {
  position: absolute;
  inset: 0;
  background: linear-gradient(
    180deg,
    transparent 0%,
    color-mix(in srgb, var(--bg-app) 24%, transparent) 45%,
    var(--bg-app) 96%
  );
}

.now-content {
  position: relative;
  z-index: 1;
  display: grid;
  grid-template-columns: minmax(240px, 340px) minmax(0, 1fr);
  align-items: center;
  gap: clamp(28px, 5vw, 72px);
  width: 100%;
  max-width: 1120px;
  height: 100%;
  margin: 0 auto;
  padding: 16px 38px 22px;
}

.artwork-column {
  display: flex;
  flex-direction: column;
  gap: 24px;
  min-width: 0;
}

.artwork {
  width: 100%;
  max-width: 340px;
  aspect-ratio: 1;
  border-radius: var(--radius-lg);
  box-shadow: var(--cover-shadow);
  overflow: hidden;
  background: var(--bg-elevated);
}

.artwork img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.artwork-fallback {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 12px;
  width: 100%;
  height: 100%;
  background:
    radial-gradient(100% 100% at 20% 0%, var(--accent-soft), transparent 70%),
    var(--bg-elevated);
  color: var(--text-tertiary);
  font-family: var(--font-display);
  font-size: var(--text-sm);
  letter-spacing: 0.14em;
}

.track-info {
  min-width: 0;
}

.eyebrow {
  display: block;
  margin-bottom: 7px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-weight: 600;
  letter-spacing: 0.14em;
}

.now-title {
  font-family: var(--font-display);
  font-size: var(--text-2xl);
  font-weight: 650;
  line-height: 1.2;
  letter-spacing: -0.025em;
  color: var(--text-primary);
  overflow-wrap: anywhere;
}

.now-artist {
  margin-top: 7px;
  color: var(--text-secondary);
  font-size: var(--text-md);
}

.now-album {
  margin-top: 4px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.chips {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
  margin-top: 14px;
}

.info-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 8px;
  margin-top: 20px;
}

.info-actions .is-fav {
  color: var(--accent);
}

.lyrics-panel {
  display: flex;
  flex-direction: column;
  height: min(600px, calc(100vh - 200px));
  min-width: 0;
}

.lyrics-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 0 8px 12px;
  border-bottom: 1px solid var(--border);
}

.lyrics-title {
  display: flex;
  align-items: center;
  gap: 7px;
  color: var(--text-secondary);
  font-size: var(--text-sm);
  font-weight: 600;
}

.lyrics-title svg {
  color: var(--text-tertiary);
}

.lyrics-scroll {
  flex: 1;
  min-height: 0;
  padding: 22vh 6px 24vh;
  mask-image: linear-gradient(
    to bottom,
    transparent 0,
    #000 14%,
    #000 86%,
    transparent 100%
  );
}

.lyrics-timed {
  display: flex;
  flex-direction: column;
  align-items: flex-start;
  gap: 4px;
}

.lyric-line {
  padding: 7px 8px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: 15px;
  font-weight: 500;
  line-height: 1.55;
  text-align: left;
  opacity: 0.42;
  transition:
    opacity 260ms var(--ease),
    color 260ms var(--ease),
    transform 260ms var(--ease);
}

.lyric-line:hover {
  opacity: 0.8;
  background: var(--bg-hover);
}

.lyric-line.is-past {
  opacity: 0.3;
}

.lyric-line.is-active {
  color: var(--accent-strong);
  font-size: 17px;
  font-weight: 650;
  opacity: 1;
  transform: translateX(2px);
}

.lyrics-plain {
  display: flex;
  flex-direction: column;
  gap: 14px;
  padding: 0 8px;
}

.lyrics-plain p {
  color: var(--text-secondary);
  font-size: var(--text-md);
  line-height: 1.8;
}

.lyrics-status {
  display: flex;
  align-items: flex-start;
  gap: 10px;
  padding: 24px 8px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.status-copy {
  display: flex;
  flex-direction: column;
  gap: 4px;
}

.status-hint {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  opacity: 0.8;
}

.now-empty {
  position: relative;
  z-index: 1;
  display: flex;
  flex: 1;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: 11px;
  padding: 40px;
  text-align: center;
}

.now-empty h2 {
  font-family: var(--font-display);
  font-size: var(--text-lg);
  font-weight: 650;
}

.now-empty p {
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.now-empty .btn {
  margin-top: 10px;
}

.spin {
  animation: spin 0.9s linear infinite;
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 1040px) {
  .now-view {
    overflow: auto;
  }

  .now-content {
    grid-template-columns: 1fr;
    align-items: start;
    height: auto;
    min-height: 100%;
    padding: 10px 28px 40px;
    gap: 30px;
  }

  .artwork-column {
    flex-direction: row;
    align-items: flex-end;
    gap: 22px;
  }

  .artwork {
    width: 180px;
    flex: none;
  }

  .lyrics-panel {
    height: 460px;
  }

  .lyrics-scroll {
    padding-top: 80px;
    padding-bottom: 120px;
  }
}
</style>
