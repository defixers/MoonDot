<script setup lang="ts">
import { useUiStore } from '../stores/ui'

const ui = useUiStore()
</script>

<template>
  <section class="album-view">
    <header class="view-header">
      <span class="eyebrow">专辑</span>
      <h1>{{ ui.view.title || '专辑' }}</h1>
    </header>
  </section>
</template>

<style scoped>
.album-view {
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
</style>
