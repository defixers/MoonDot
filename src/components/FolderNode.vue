<script setup lang="ts">
import { computed, ref } from 'vue'
import { ChevronRight, Ellipsis, Shuffle } from 'lucide-vue-next'
import { useLibraryStore } from '../stores/library'

defineOptions({ name: 'FolderNode' })

const props = defineProps<{
  folder: string
  label: string
  depth: number
  activeId: string | null
}>()

const emit = defineEmits<{
  open: [folder: string, label: string]
  shuffle: [folder: string]
  context: [folder: string, event: MouseEvent]
}>()

const library = useLibraryStore()
const expanded = ref(false)
const children = computed(() => library.folderChildren(props.folder))
const count = computed(() => library.folderTrackCountDeep(props.folder))
const hasChildren = computed(() => children.value.length > 0)
</script>

<template>
  <div class="folder-node">
    <div
      class="side-row"
      :class="{ 'is-active': activeId === folder }"
      :style="{ paddingLeft: `${8 + depth * 12}px` }"
      role="button"
      tabindex="0"
      :title="folder"
      @click="emit('open', folder, label)"
      @keydown.enter="emit('open', folder, label)"
      @contextmenu.prevent="emit('context', folder, $event)"
    >
      <button
        v-if="hasChildren"
        class="tree-toggle"
        :class="{ 'is-open': expanded }"
        :title="expanded ? '收起' : '展开'"
        @click.stop="expanded = !expanded"
      >
        <ChevronRight :size="12" />
      </button>
      <span v-else class="tree-spacer" />

      <span class="row-label">{{ label }}</span>

      <span class="row-tail">
        <span class="row-count">{{ count }}</span>
        <span class="row-actions">
          <button
            class="row-action"
            title="随机播放此文件夹（含子文件夹）"
            @click.stop="emit('shuffle', folder)"
          >
            <Shuffle :size="13" />
          </button>
          <button class="row-action" title="更多" @click.stop="emit('context', folder, $event)">
            <Ellipsis :size="14" />
          </button>
        </span>
      </span>
    </div>

    <template v-if="expanded">
      <FolderNode
        v-for="child in children"
        :key="child"
        :folder="child"
        :label="library.folderName(child)"
        :depth="depth + 1"
        :active-id="activeId"
        @open="(f, l) => emit('open', f, l)"
        @shuffle="emit('shuffle', $event)"
        @context="(f, event) => emit('context', f, event)"
      />
    </template>
  </div>
</template>

<style scoped>
.folder-node {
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
