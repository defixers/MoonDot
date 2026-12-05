<script setup lang="ts">
import {
  computed,
  onMounted,
  onUnmounted,
  ref,
  watch,
} from 'vue'
import TrackRow from './TrackRow.vue'
import type { Track } from '../types'

const ROW_HEIGHT = 56
const OVERSCAN = 8

const props = defineProps<{
  tracks: Track[]
  activeId?: string | null
  playing: boolean
  favorites: Set<string>
}>()

const emit = defineEmits<{
  play: [track: Track]
  favorite: [track: Track]
  contextmenu: [track: Track, event: MouseEvent]
}>()

const scroller = ref<HTMLElement | null>(null)
const scrollTop = ref(0)
const viewportHeight = ref(0)
let observer: ResizeObserver | null = null

const startIndex = computed(() =>
  Math.max(0, Math.floor(scrollTop.value / ROW_HEIGHT) - OVERSCAN),
)
const endIndex = computed(() =>
  Math.min(
    props.tracks.length,
    Math.ceil((scrollTop.value + viewportHeight.value) / ROW_HEIGHT) + OVERSCAN,
  ),
)
const visibleTracks = computed(() => props.tracks.slice(startIndex.value, endIndex.value))
const totalHeight = computed(() => props.tracks.length * ROW_HEIGHT)
const offsetY = computed(() => startIndex.value * ROW_HEIGHT)

function onScroll(event: Event) {
  scrollTop.value = (event.target as HTMLElement).scrollTop
}

function measure() {
  viewportHeight.value = scroller.value?.clientHeight ?? 0
}

watch(
  () => props.tracks,
  () => {
    scrollTop.value = 0
    if (scroller.value) scroller.value.scrollTop = 0
  },
)

onMounted(() => {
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
          @play="emit('play', $event)"
          @favorite="emit('favorite', $event)"
          @contextmenu="(item, event) => emit('contextmenu', item, event)"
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
