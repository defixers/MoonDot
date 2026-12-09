<script setup lang="ts">
import { CheckCheck, Heart, ListPlus, Pencil, Trash2, X } from 'lucide-vue-next'

defineProps<{
  count: number
  allSelected: boolean
  allFavorite: boolean
  /** Show “remove from current playlist” when the list is a playlist view. */
  removable: boolean
}>()

const emit = defineEmits<{
  clear: []
  selectAll: []
  edit: []
  playlist: []
  toggleFavorite: []
  remove: []
}>()
</script>

<template>
  <Transition name="selection-bar">
    <div class="selection-bar" role="region" aria-label="批量操作">
      <div class="selection-info">
        <span class="selection-count">已选 {{ count }} 首</span>
        <button v-if="!allSelected" class="bar-link" @click="emit('selectAll')">
          <CheckCheck :size="13" />
          全选
        </button>
        <button class="bar-icon" title="取消选择" @click="emit('clear')">
          <X :size="14" />
        </button>
      </div>

      <div class="selection-actions">
        <button class="btn btn-soft btn-sm" @click="emit('edit')">
          <Pencil :size="14" />
          批量编辑
        </button>
        <button class="btn btn-ghost btn-sm" @click="emit('playlist')">
          <ListPlus :size="14" />
          加入歌单
        </button>
        <button class="btn btn-ghost btn-sm" @click="emit('toggleFavorite')">
          <Heart :size="14" :fill="allFavorite ? 'currentColor' : 'none'" />
          {{ allFavorite ? '取消收藏' : '收藏' }}
        </button>
        <button
          v-if="removable"
          class="btn btn-ghost btn-sm bar-remove"
          @click="emit('remove')"
        >
          <Trash2 :size="14" />
          从当前歌单移除
        </button>
      </div>
    </div>
  </Transition>
</template>

<style scoped>
.selection-bar {
  flex: none;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 14px;
  flex-wrap: wrap;
  margin: 6px 0 10px;
  padding: 7px 9px 7px 14px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: color-mix(in srgb, var(--bg-elevated) 94%, transparent);
  box-shadow: var(--shadow-md);
}

.selection-info {
  display: flex;
  align-items: center;
  gap: 10px;
  min-width: 0;
}

.selection-count {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 500;
  font-variant-numeric: tabular-nums;
}

.bar-link {
  display: flex;
  align-items: center;
  gap: 5px;
  color: var(--accent-strong);
  font-size: var(--text-xs);
  font-weight: 500;
}

.bar-link:hover {
  color: var(--accent);
}

.bar-icon {
  display: grid;
  place-items: center;
  width: 26px;
  height: 26px;
  border-radius: 50%;
  color: var(--text-tertiary);
}

.bar-icon:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.selection-actions {
  display: flex;
  align-items: center;
  gap: 6px;
  flex-wrap: wrap;
}

.bar-remove {
  color: var(--danger);
}

.bar-remove:hover {
  background: var(--danger-soft);
  color: var(--danger);
}

.selection-bar-enter-active,
.selection-bar-leave-active {
  transition:
    opacity var(--duration-base) var(--ease),
    transform var(--duration-base) var(--ease);
}

.selection-bar-enter-from,
.selection-bar-leave-to {
  opacity: 0;
  transform: translateY(8px);
}
</style>
