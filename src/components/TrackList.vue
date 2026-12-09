<script setup lang="ts">
import {
  computed,
  nextTick,
  onMounted,
  onUnmounted,
  ref,
  watch,
} from 'vue'
import TrackRow from './TrackRow.vue'
import { useUiStore } from '../stores/ui'
import type { Track } from '../types'

const OVERSCAN = 8

const props = withDefaults(
  defineProps<{
    tracks: Track[]
    activeId?: string | null
    playing: boolean
    favorites: Set<string>
    /** Selected track ids; only meaningful when `selectable` is true. */
    selected?: Set<string>
    /** Show the leading checkbox column, matching `.track-grid.is-selectable`. */
    selectable?: boolean
  }>(),
  { selectable: false },
)

const emit = defineEmits<{
  play: [track: Track]
  favorite: [track: Track]
  contextmenu: [track: Track, event: MouseEvent]
  select: [track: Track, event: MouseEvent]
}>()

const ui = useUiStore()
const scroller = ref<HTMLElement | null>(null)
const scrollTop = ref(0)
const viewportHeight = ref(0)
const rowHeight = ref(56)
let observer: ResizeObserver | null = null

function syncRowHeight() {
  const raw = getComputedStyle(document.documentElement).getPropertyValue('--row-height')
  const parsed = Number.parseFloat(raw)
  if (Number.isFinite(parsed) && parsed > 0) rowHeight.value = parsed
}

const startIndex = computed(() =>
  Math.max(0, Math.floor(scrollTop.value / rowHeight.value) - OVERSCAN),
)
const endIndex = computed(() =>
  Math.min(
    props.tracks.length,
    Math.ceil((scrollTop.value + viewportHeight.value) / rowHeight.value) + OVERSCAN,
  ),
)
const visibleTracks = computed(() => props.tracks.slice(startIndex.value, endIndex.value))
const totalHeight = computed(() => props.tracks.length * rowHeight.value)
const offsetY = computed(() => startIndex.value * rowHeight.value)

function onScroll(event: Event) {
  scrollTop.value = (event.target as HTMLElement).scrollTop
}

function measure() {
  viewportHeight.value = scroller.value?.clientHeight ?? 0
  syncRowHeight()
}

function resetScroll() {
  scrollTop.value = 0
  if (scroller.value) scroller.value.scrollTop = 0
}

watch(
  () => props.tracks,
  () => {
    resetScroll()
  },
)

watch(
  () => ui.density,
  async () => {
    await nextTick()
    syncRowHeight()
    resetScroll()
  },
)

onMounted(() => {
  syncRowHeight()
  measure()
  if (scroller.value && typeof ResizeObserver !== 'undefined') {
    observer = new ResizeObserver(measure)
    observer.observe(scroller.value)
  }
})

onUnmounted(() => {
  observer?.disconnect()
  observer = null
})
</script>

<template>
  <div ref="scroller" class="track-scroll scroll-area" @scroll.passive="onScroll">
    <div class="track-spacer" :style="{ height: `${totalHeight}px` }">
      <div class="track-window" :style="{ transform: `translateY(${offsetY}px)` }">
        <TrackRow
          v-for="(track, offset) in visibleTracks"
          :key="track.id"
          :track="track"
          :index="startIndex + offset"
          :active="track.id === activeId"
          :playing="playing"
          :favorite="favorites.has(track.id)"
          :selected="selected?.has(track.id) ?? false"
          :selectable="selectable"
          @play="emit('play', $event)"
          @favorite="emit('favorite', $event)"
          @contextmenu="(item, event) => emit('contextmenu', item, event)"
          @select="(item, event) => emit('select', item, event)"
        />
      </div>
    </div>
  </div>
</template>

<style scoped>
.track-scroll {
  flex: 1;
  min-height: 0;
  padding: 0 0 18px;
  scrollbar-gutter: stable;
}

.track-spacer {
  position: relative;
}

.track-window {
  position: absolute;
  inset: 0 0 auto;
  display: flex;
  flex-direction: column;
}
</style>
