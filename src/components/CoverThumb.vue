<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { Music2 } from 'lucide-vue-next'
import { coverVersion, getCover } from '../lib/cover'
import type { CoverData } from '../types'

/** Lazy album cover: only starts reading when the card scrolls near the viewport. */
const props = withDefaults(
  defineProps<{
    path?: string | null
    alt?: string
  }>(),
  { path: null, alt: '' },
)

const root = ref<HTMLElement | null>(null)
const cover = ref<CoverData | null>(null)
const visible = ref(false)
let observer: IntersectionObserver | null = null
let token = 0

async function load() {
  const path = props.path
  if (!path) {
    cover.value = null
    return
  }
  const current = ++token
  const result = await getCover(path)
  if (current === token) cover.value = result
}

onMounted(() => {
  if (!('IntersectionObserver' in window) || !root.value) {
    visible.value = true
    void load()
    return
  }
  observer = new IntersectionObserver(
    (entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return
      visible.value = true
      observer?.disconnect()
      observer = null
      void load()
    },
    { rootMargin: '260px' },
  )
  observer.observe(root.value)
})

onBeforeUnmount(() => {
  observer?.disconnect()
  observer = null
})

watch(
  () => props.path,
  () => {
    if (visible.value) void load()
    else cover.value = null
  },
)

watch(coverVersion, () => {
  if (visible.value) void load()
})
</script>

<template>
  <div ref="root" class="cover-thumb">
    <img v-if="cover" :src="cover.dataUrl" :alt="alt" loading="lazy" />
    <Music2 v-else :size="18" />
  </div>
</template>

<style scoped>
.cover-thumb {
  display: grid;
  place-items: center;
  width: 100%;
  aspect-ratio: 1;
  border-radius: var(--radius-md);
  background:
    linear-gradient(145deg, var(--accent-softer), transparent),
    var(--bg-hover);
  color: var(--text-tertiary);
  overflow: hidden;
}

.cover-thumb img {
  display: block;
  width: 100%;
  height: 100%;
  object-fit: cover;
}
</style>
