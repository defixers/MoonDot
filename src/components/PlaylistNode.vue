<script setup lang="ts">
import { computed } from 'vue'
import { ChevronRight, Ellipsis, Shuffle } from 'lucide-vue-next'
import { usePlaylistsStore } from '../stores/playlists'
import type { Playlist } from '../types'

defineOptions({ name: 'PlaylistNode' })

const props = defineProps<{
  playlist: Playlist
  depth: number
  expanded: Set<string>
  activeId: string | null
}>()

const emit = defineEmits<{
  open: [playlist: Playlist]
  toggle: [id: string]
  context: [playlist: Playlist, event: MouseEvent]
  reparent: [id: string, parentId: string | null]
  shuffle: [playlist: Playlist]
}>()

const playlists = usePlaylistsStore()
const children = computed(() => playlists.children(props.playlist.id))
const isExpanded = computed(() => props.expanded.has(props.playlist.id))
const trackCount = computed(() => playlists.trackIdsDeep(props.playlist.id).length)

function onDragStart(event: DragEvent) {
  event.dataTransfer?.setData('application/x-moondot-playlist', props.playlist.id)
  if (event.dataTransfer) event.dataTransfer.effectAllowed = 'move'
}

function onDragOver(event: DragEvent) {
  event.preventDefault()
  if (event.dataTransfer) event.dataTransfer.dropEffect = 'move'
}

function onDrop(event: DragEvent) {
  event.preventDefault()
  event.stopPropagation()
  const id = event.dataTransfer?.getData('application/x-moondot-playlist')
  if (id) emit('reparent', id, props.playlist.id)
}
</script>

<template>
  <div class="playlist-node">
    <div
      class="side-row"
      :class="{ 'is-active': activeId === playlist.id }"
      :style="{ paddingLeft: `${8 + depth * 12}px` }"
      role="button"
      tabindex="0"
      draggable="true"
      :title="playlist.name"
      @click="emit('open', playlist)"
      @keydown.enter="emit('open', playlist)"
      @contextmenu.prevent="emit('context', playlist, $event)"
      @dragstart="onDragStart"
      @dragover="onDragOver"
      @drop="onDrop"
    >
      <button
        v-if="children.length > 0"
        class="tree-toggle"
        :class="{ 'is-open': isExpanded }"
        :title="isExpanded ? '收起' : '展开'"
        @click.stop="emit('toggle', playlist.id)"
      >
        <ChevronRight :size="12" />
      </button>
      <span v-else class="tree-spacer" />

      <span class="row-label">{{ playlist.name }}</span>

      <span class="row-tail">
        <span class="row-count">{{ trackCount }}</span>
        <span class="row-actions">
          <button
            class="row-action"
            title="随机播放此列表（含子列表）"
            @click.stop="emit('shuffle', playlist)"
          >
            <Shuffle :size="13" />
          </button>
          <button class="row-action" title="更多" @click.stop="emit('context', playlist, $event)">
            <Ellipsis :size="14" />
          </button>
        </span>
      </span>
    </div>

    <template v-if="isExpanded">
      <PlaylistNode
        v-for="child in children"
        :key="child.id"
        :playlist="child"
        :depth="depth + 1"
        :expanded="expanded"
        :active-id="activeId"
        @open="emit('open', $event)"
        @toggle="emit('toggle', $event)"
        @context="(item, event) => emit('context', item, event)"
        @reparent="(id, parentId) => emit('reparent', id, parentId)"
        @shuffle="emit('shuffle', $event)"
      />
    </template>
  </div>
</template>

<style scoped>
.playlist-node {
  display: flex;
  flex-direction: column;
  gap: 1px;
}

.side-row {
  display: grid;
  grid-template-columns: 14px minmax(0, 1fr) 40px;
  column-gap: 6px;
  align-items: center;
  height: 30px;
  padding-right: 6px;
  border-radius: var(--radius-sm);
  color: var(--text-secondary);
  font-size: var(--text-sm);
  cursor: default;
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.side-row:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.side-row.is-active {
  background: var(--bg-active);
  color: var(--accent-strong);
  font-weight: 600;
}

.tree-toggle,
.tree-spacer {
  display: grid;
  place-items: center;
  width: 14px;
  height: 14px;
  flex: none;
}

.tree-toggle {
  border-radius: var(--radius-xs);
  color: var(--text-tertiary);
  transition:
    background var(--duration-fast) var(--ease),
    color var(--duration-fast) var(--ease);
}

.tree-toggle:hover {
  background: var(--bg-active);
  color: var(--text-primary);
}

.tree-toggle svg {
  transition: transform var(--duration-fast) var(--ease);
}

.tree-toggle.is-open svg {
  transform: rotate(90deg);
}

.row-label {
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
}

.row-tail {
  position: relative;
  display: flex;
  align-items: center;
  justify-content: flex-end;
  height: 100%;
}

.row-count {
  min-width: 100%;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  text-align: right;
  line-height: 1;
  transition: opacity var(--duration-fast) var(--ease);
}

.row-actions {
  position: absolute;
  right: 0;
  display: flex;
  align-items: center;
  gap: 2px;
  opacity: 0;
  pointer-events: none;
  transition: opacity var(--duration-fast) var(--ease);
}

.side-row:hover .row-count {
  opacity: 0;
}

.side-row:focus-within .row-count {
  opacity: 0;
}

.side-row:hover .row-actions {
  opacity: 1;
  pointer-events: auto;
}

.side-row:focus-within .row-actions {
  opacity: 1;
  pointer-events: auto;
}

.row-action {
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  border-radius: var(--radius-xs);
  color: var(--text-tertiary);
}

.row-action:hover {
  background: var(--bg-active);
  color: var(--text-primary);
}
</style>
