<script setup lang="ts">
import { useLibraryStore } from '../stores/library'

const library = useLibraryStore()
</script>

<template>
  <section class="browse-view">
    <header class="browse-header">
      <span class="eyebrow">曲库</span>
      <h1>艺术家 <span class="count">{{ library.data.tracks.length }} 首</span></h1>
    </header>
  </section>
</template>

<style scoped>
.browse-view {
  height: 100%;
  padding: var(--view-pad-top) var(--page-px) 0;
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
  font-family: var(--font-display);
  font-size: var(--text-xl);
  font-weight: 650;
  letter-spacing: -0.02em;
  color: var(--text-primary);
}

.count {
  color: var(--text-tertiary);
  font-family: var(--font-sans);
  font-size: var(--text-xs);
  font-weight: 500;
  letter-spacing: 0;
}
</style>
