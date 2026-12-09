<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  Heart,
  ListMusic,
  ListPlus,
  LoaderCircle,
  MicVocal,
  Music2,
  Pause,
  Play,
  Repeat,
  Repeat1,
  Shuffle,
  SkipBack,
  SkipForward,
  Volume1,
  Volume2,
  VolumeX,
} from 'lucide-vue-next'
import PlaylistPicker from './PlaylistPicker.vue'
import { useCover } from '../lib/cover'
import { clamp, formatTime } from '../lib/format'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'

const player = usePlayerStore()
const library = useLibraryStore()
const ui = useUiStore()

const showPicker = ref(false)
const dragging = ref(false)
const dragValue = ref(0)

const currentPath = computed(() => player.current?.path ?? null)
const cover = useCover(currentPath)
const favorite = computed(() =>
  player.current ? library.isFavorite(player.current.id) : false,
)

const maxDuration = computed(() => {
  if (player.duration > 0) return player.duration
  return player.current?.duration ?? 0
})
const displayPosition = computed(() =>
  dragging.value ? dragValue.value : player.position,
)
const progressPercent = computed(() => {
  if (maxDuration.value <= 0) return 0
  return clamp((displayPosition.value / maxDuration.value) * 100, 0, 100)
})
const volumePercent = computed(() => ui.effectiveVolume * 100)
const volumeIcon = computed(() => {
  if (ui.muted || ui.effectiveVolume === 0) return VolumeX
  if (ui.effectiveVolume < 0.5) return Volume1
  return Volume2
})
const repeatTitle = computed(() => {
  if (player.repeat === 'one') return '单曲循环'
  if (player.repeat === 'all') return '列表循环'
  return '循环播放：关闭'
})
const upcomingCount = computed(() =>
  Math.max(0, player.queue.length - player.index - 1),
)
const queueTitle = computed(() =>
  upcomingCount.value > 0 ? `播放队列 · 待播 ${upcomingCount.value} 首` : '播放队列',
)

function onSeekInput(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)
  dragging.value = true
  dragValue.value = clamp(value, 0, maxDuration.value || value)
}

function onSeekChange(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)
  dragging.value = false
  void player.seek(value)
}

function onVolumeInput(event: Event) {
  const value = Number((event.target as HTMLInputElement).value)
  player.setVolume(value / 100)
}

function toggleFavorite() {
  if (player.current) library.toggleFavorite(player.current.id)
}

function openNow() {
  if (player.current) ui.openNow()
}
</script>

<template>
  <footer class="player-bar">
    <div class="now-mini" :class="{ 'has-track': player.current }" @click="openNow">
      <div class="mini-cover">
        <img v-if="cover" :src="cover.dataUrl" alt="" />
        <Music2 v-else :size="17" />
      </div>
      <div class="mini-copy">
        <template v-if="player.current">
          <span class="mini-title text-ellipsis">{{ player.current.title }}</span>
          <span class="mini-artist text-ellipsis">
            {{ player.current.artist || '未知艺术家' }}
          </span>
        </template>
        <template v-else>
          <span class="mini-title">MoonDot</span>
          <span class="mini-artist">未在播放</span>
        </template>
      </div>
      <button
        v-if="player.current"
        class="icon-btn mini-fav"
        :class="{ 'is-active': favorite }"
        :title="favorite ? '取消收藏' : '收藏'"
        @click.stop="toggleFavorite"
      >
        <Heart :size="15" :fill="favorite ? 'currentColor' : 'none'" />
      </button>
      <button
        v-if="player.current"
        class="icon-btn mini-add"
        title="添加到播放列表"
        @click.stop="showPicker = true"
      >
        <ListPlus :size="15" />
      </button>
    </div>

    <div class="player-center">
      <div class="transport">
        <button
          class="icon-btn transport-side"
          :class="{ 'is-active': player.shuffle }"
          title="随机播放"
          :disabled="!player.current"
          @click="player.toggleShuffle()"
        >
          <Shuffle :size="15" />
        </button>
        <button
          class="icon-btn"
          title="上一首"
          :disabled="!player.current"
          @click="player.prev()"
        >
          <SkipBack :size="17" fill="currentColor" />
        </button>
        <button
          class="play-btn"
          :title="player.playing ? '暂停' : '播放'"
          :disabled="!player.current"
          @click="player.toggle()"
        >
          <LoaderCircle v-if="player.loading" :size="18" class="spin" />
          <Pause v-else-if="player.playing" :size="18" fill="currentColor" />
          <Play v-else :size="18" fill="currentColor" class="play-glyph" />
        </button>
        <button
          class="icon-btn"
          title="下一首"
          :disabled="!player.current"
          @click="player.next()"
        >
          <SkipForward :size="17" fill="currentColor" />
        </button>
        <button
          class="icon-btn transport-side"
          :class="{ 'is-active': player.repeat !== 'off' }"
          :title="repeatTitle"
          :disabled="!player.current"
          @click="player.toggleRepeat()"
        >
          <Repeat1 v-if="player.repeat === 'one'" :size="15" />
          <Repeat v-else :size="15" />
        </button>
      </div>

      <div class="progress-row">
        <span class="time">{{ formatTime(displayPosition) }}</span>
        <input
          class="range"
          type="range"
          min="0"
          :max="Math.max(maxDuration, 0.01)"
          step="0.1"
          :value="Math.min(displayPosition, maxDuration || 0)"
          :style="{ '--range-progress': `${progressPercent}%` }"
          :disabled="!player.current || maxDuration <= 0"
          aria-label="播放进度"
          @input="onSeekInput"
          @change="onSeekChange"
        />
        <span class="time">{{ maxDuration > 0 ? formatTime(maxDuration) : '--:--' }}</span>
      </div>
    </div>

    <div class="player-right">
      <button
        class="icon-btn queue-btn"
        :class="{ 'is-active': ui.queueOpen }"
        :title="queueTitle"
        @click="ui.toggleQueue()"
      >
        <ListMusic :size="16" />
        <span v-if="upcomingCount > 0" class="queue-badge">
          {{ upcomingCount > 99 ? '99+' : upcomingCount }}
        </span>
      </button>
      <button
        class="icon-btn lyrics-btn"
        :class="{ 'is-active': ui.view.kind === 'now' }"
        title="歌词"
        :disabled="!player.current"
        @click="ui.openNow()"
      >
        <MicVocal :size="16" />
      </button>
      <button
        class="icon-btn"
        :title="ui.muted ? '取消静音' : '静音'"
        @click="player.toggleMute()"
      >
        <component :is="volumeIcon" :size="16" />
      </button>
      <input
        class="range volume-range"
        type="range"
        min="0"
        max="100"
        step="1"
        :value="volumePercent"
        :style="{ '--range-progress': `${volumePercent}%` }"
        aria-label="音量"
        @input="onVolumeInput"
      />
    </div>

    <PlaylistPicker
      v-if="showPicker && player.current"
      :tracks="[player.current]"
      @close="showPicker = false"
    />
  </footer>
</template>

<style scoped>
.player-bar {
  display: grid;
  grid-template-columns: minmax(200px, 1fr) minmax(330px, 1.6fr) minmax(180px, 1fr);
  align-items: center;
  gap: 18px;
  height: var(--player-height);
  padding: 0 18px;
  border-top: 1px solid var(--border);
  background: var(--bg-player);
  backdrop-filter: blur(26px);
  user-select: none;
}

.now-mini {
  display: flex;
  align-items: center;
  gap: 11px;
  min-width: 0;
  padding: 4px 6px 4px 2px;
  border-radius: var(--radius-md);
}

.now-mini.has-track {
  cursor: pointer;
}

.now-mini.has-track:hover {
  background: var(--bg-hover);
}

.mini-cover {
  display: grid;
  place-items: center;
  width: 48px;
  height: 48px;
  border-radius: var(--radius-sm);
  background:
    linear-gradient(145deg, var(--accent-softer), transparent),
    var(--bg-hover);
  color: var(--text-tertiary);
  box-shadow: var(--shadow-sm);
  overflow: hidden;
  flex: none;
}

.mini-cover img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.mini-copy {
  display: flex;
  flex-direction: column;
  gap: 3px;
  min-width: 0;
  flex: 1;
}

.mini-title {
  color: var(--text-primary);
  font-size: var(--text-base);
  font-weight: 600;
}

.mini-artist {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.mini-fav,
.mini-add {
  width: 26px;
  height: 26px;
  opacity: 0;
  flex: none;
}

.now-mini:hover .mini-fav,
.now-mini:hover .mini-add,
.mini-fav.is-active {
  opacity: 1;
}

.player-center {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 5px;
  min-width: 0;
}

.transport {
  display: flex;
  align-items: center;
  gap: 5px;
}

.transport .icon-btn {
  width: 30px;
  height: 30px;
}

.transport-side.is-active {
  color: var(--accent);
}

.play-btn {
  display: grid;
  place-items: center;
  width: 38px;
  height: 38px;
  margin: 0 3px;
  border-radius: 50%;
  background: var(--accent);
  color: var(--accent-contrast);
  box-shadow: 0 6px 16px color-mix(in srgb, var(--accent) 30%, transparent);
  transition:
    transform var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.play-btn:hover:not(:disabled) {
  background: var(--accent-strong);
  transform: scale(1.04);
}

.play-btn:active:not(:disabled) {
  transform: scale(0.97);
}

.play-glyph {
  margin-left: 2px;
}

.spin {
  animation: spin 0.9s linear infinite;
}

.progress-row {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  max-width: 520px;
}

.time {
  width: 38px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-variant-numeric: tabular-nums;
  text-align: center;
  flex: none;
}

.progress-row .range {
  flex: 1;
}

.player-right {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 4px;
  min-width: 0;
}

.volume-range {
  width: 76px;
}

.queue-btn {
  position: relative;
}

.queue-btn.is-active {
  color: var(--accent);
}

.queue-badge {
  position: absolute;
  top: 1px;
  right: 0;
  min-width: 15px;
  height: 15px;
  padding: 0 4px;
  border-radius: 8px;
  background: var(--accent);
  color: var(--accent-contrast);
  font-size: 9px;
  font-weight: 600;
  line-height: 15px;
  text-align: center;
  pointer-events: none;
}

.lyrics-btn.is-active {
  color: var(--accent);
}

@keyframes spin {
  to {
    transform: rotate(360deg);
  }
}

@media (max-width: 1040px) {
  .player-bar {
    grid-template-columns: minmax(170px, 1fr) minmax(310px, 1.5fr) auto;
    gap: 10px;
  }

  .mini-add {
    display: none;
  }
}
</style>
