<script setup lang="ts">
import { computed } from 'vue'
import { Check, Heart, Music2, Play } from 'lucide-vue-next'
import { useCover } from '../lib/cover'
import { formatTime } from '../lib/format'
import type { Track } from '../types'

const props = withDefaults(
  defineProps<{
    track: Track
    index: number
    active: boolean
    playing: boolean
    favorite: boolean
    /** Row is part of the current multi-selection. */
    selected?: boolean
    /** Show the leading checkbox column (the list head must match). */
    selectable?: boolean
  }>(),
  { selected: false, selectable: false },
)

const emit = defineEmits<{
  play: [track: Track]
  favorite: [track: Track]
  contextmenu: [track: Track, event: MouseEvent]
  select: [track: Track, event: MouseEvent]
}>()

const coverPath = computed(() => props.track.path)
const cover = useCover(coverPath)

const artist = computed(() => props.track.artist || '未知艺术家')
const album = computed(() => props.track.album || '未知专辑')
const duration = computed(() => formatTime(props.track.duration))
const format = computed(() => props.track.format.toUpperCase())

function play() {
  emit('play', props.track)
}

function onRowClick(event: MouseEvent) {
  // Modifier clicks belong to the selection model; a plain click still plays.
  if (props.selectable && (event.ctrlKey || event.metaKey || event.shiftKey)) {
    emit('select', props.track, event)
    return
  }
  play()
}

function onContextMenu(event: MouseEvent) {
  emit('contextmenu', props.track, event)
}
</script>

<template>
  <div
    class="track-row track-grid"
    :class="{ 'is-active': active, 'is-selectable': selectable, 'is-selected': selected }"
    role="row"
    @click="onRowClick"
    @contextmenu.prevent="onContextMenu"
  >
    <div v-if="selectable" class="select-cell">
      <button
        class="row-check"
        :class="{ 'is-checked': selected }"
        :title="selected ? '取消选择' : '选择'"
        :aria-pressed="selected"
        @click.stop="emit('select', track, $event)"
      >
        <Check v-if="selected" :size="12" />
      </button>
    </div>

    <div class="index-cell track-col-index">
      <span v-if="active && playing" class="equalizer" aria-hidden="true">
        <i /><i /><i />
      </span>
      <span v-else class="track-number">{{ index + 1 }}</span>
      <button class="row-play" title="播放" @click.stop="play">
        <Play :size="12" fill="currentColor" />
      </button>
    </div>

    <div class="title-cell">
      <div class="thumbnail">
        <img v-if="cover" :src="cover.dataUrl" alt="" loading="lazy" />
        <Music2 v-else :size="14" />
      </div>
      <div class="title-copy">
        <span class="track-title text-ellipsis">{{ track.title || '未知曲目' }}</span>
        <span class="track-artist text-ellipsis">{{ artist }}</span>
      </div>
    </div>

    <div class="album-cell text-ellipsis track-col-album">{{ album }}</div>

    <div class="format-cell track-col-format">
      <span class="format-text">{{ format }}</span>
      <span v-if="track.cue" class="cue-tag" title="CUE 分轨">CUE</span>
      <span v-if="track.lossless" class="lossless-dot" title="无损音源" />
    </div>

    <div class="duration-cell">{{ duration }}</div>

    <div class="favorite-cell">
      <button
        class="row-fav"
        :class="{ 'is-favorite': favorite }"
        :title="favorite ? '取消收藏' : '收藏'"
        @click.stop="emit('favorite', track)"
      >
        <Heart :size="14" :fill="favorite ? 'currentColor' : 'none'" />
      </button>
    </div>
  </div>
</template>

<style scoped>
.track-row {
  position: relative;
  height: var(--row-height, 56px);
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  cursor: default;
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.track-row:hover {
  background: var(--bg-hover);
}

/* Rows are entered from the keyboard through their inner buttons; reveal them
   on focus so Tab users are not left with an invisible focus target. */
.track-row:focus-within {
  background: var(--bg-hover);
}

.track-row:focus-within .row-play,
.track-row:focus-within .row-fav {
  opacity: 1;
}

.track-row:focus-within .row-play {
  transform: scale(1);
}

.track-row.is-active {
  background: var(--accent-softer);
}

.track-row.is-selected {
  background: var(--accent-soft);
}

.track-row.is-selected .track-title {
  color: var(--accent-strong);
}

.select-cell {
  display: grid;
  place-items: center;
}

.row-check {
  display: grid;
  place-items: center;
  width: 16px;
  height: 16px;
  border: 1px solid var(--border-strong);
  border-radius: 4px;
  background: transparent;
  color: var(--accent-contrast);
  opacity: 0;
  transition:
    opacity var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease),
    border-color var(--duration-fast) var(--ease);
}

.track-row:hover .row-check,
.track-row.is-selected .row-check {
  opacity: 1;
}

.row-check:hover {
  border-color: var(--accent);
}

.row-check.is-checked {
  border-color: var(--accent);
  background: var(--accent);
  opacity: 1;
}

.track-row.is-active .track-title {
  color: var(--accent-strong);
}

.index-cell {
  position: relative;
  display: grid;
  place-items: center;
  height: 32px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
}

.track-number {
  transition: opacity var(--duration-fast) var(--ease);
}

.track-row.is-active .track-number {
  color: var(--accent);
  font-weight: 600;
}

.row-play {
  position: absolute;
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border-radius: 50%;
  background: var(--accent-soft);
  color: var(--accent-strong);
  opacity: 0;
  transform: scale(0.9);
  transition:
    opacity var(--duration-fast) var(--ease),
    transform var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.track-row:hover .row-play {
  opacity: 1;
  transform: scale(1);
}

.track-row:hover .track-number,
.track-row:hover .equalizer {
  opacity: 0;
}

.row-play:hover {
  background: var(--accent);
  color: var(--accent-contrast);
}

.row-play:focus-visible,
.row-fav:focus-visible {
  opacity: 1;
  transform: scale(1);
}

.equalizer {
  display: flex;
  align-items: flex-end;
  gap: 2px;
  height: 13px;
  transition: opacity var(--duration-fast) var(--ease);
}

.equalizer i {
  width: 2.5px;
  height: 100%;
  border-radius: 1px;
  background: var(--accent);
  transform-origin: bottom;
  animation: eq 900ms ease-in-out infinite;
}

.equalizer i:nth-child(1) {
  height: 60%;
  animation-delay: -200ms;
}

.equalizer i:nth-child(2) {
  height: 100%;
  animation-delay: -500ms;
}

.equalizer i:nth-child(3) {
  height: 45%;
  animation-delay: -80ms;
}

@keyframes eq {
  0%,
  100% {
    transform: scaleY(0.4);
  }
  50% {
    transform: scaleY(1);
  }
}

.title-cell {
  display: flex;
  align-items: center;
  gap: 11px;
  min-width: 0;
}

.thumbnail {
  display: grid;
  place-items: center;
  width: 34px;
  height: 34px;
  border-radius: var(--radius-xs);
  background:
    linear-gradient(145deg, var(--accent-softer), transparent),
    var(--bg-hover);
  color: var(--text-tertiary);
  overflow: hidden;
  flex: none;
}

.thumbnail img {
  width: 100%;
  height: 100%;
  object-fit: cover;
}

.title-copy {
  display: flex;
  flex-direction: column;
  gap: 2px;
  min-width: 0;
}

.track-title {
  color: var(--text-primary);
  font-size: var(--text-base);
  font-weight: 500;
}

.track-artist {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.album-cell {
  color: var(--text-tertiary);
  font-size: var(--text-sm);
}

.format-cell {
  display: flex;
  align-items: center;
  gap: 6px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.04em;
}

.lossless-dot {
  width: 5px;
  height: 5px;
  border-radius: 50%;
  background: var(--accent);
  box-shadow: 0 0 0 2px var(--accent-soft);
}

.cue-tag {
  padding: 1px 4px;
  border-radius: 3px;
  background: var(--accent-soft);
  color: var(--accent-strong);
  font-size: 9px;
  line-height: 1.4;
  letter-spacing: 0.02em;
}

.duration-cell {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  text-align: right;
}

.favorite-cell {
  display: grid;
  place-items: center;
}

.row-fav {
  display: grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border-radius: 50%;
  color: var(--text-tertiary);
  opacity: 0;
  transition:
    opacity var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.track-row:hover .row-fav,
.row-fav.is-favorite {
  opacity: 1;
}

.row-fav:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.row-fav.is-favorite {
  color: var(--accent);
}
</style>
