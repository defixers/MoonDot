<script setup lang="ts">
import { computed, ref } from 'vue'
import { Check, ListMusic, Plus } from 'lucide-vue-next'
import BaseModal from './BaseModal.vue'
import { usePlaylistsStore } from '../stores/playlists'
import { useUiStore } from '../stores/ui'
import type { Track } from '../types'

const props = defineProps<{
  tracks: Track[]
}>()

const emit = defineEmits<{
  close: []
}>()

const playlists = usePlaylistsStore()
const ui = useUiStore()
const newName = ref('')
const creating = ref(false)

const countLabel = computed(() => `${props.tracks.length} 首歌曲`)

function allIncluded(id: string): boolean {
  const playlist = playlists.get(id)
  if (!playlist) return false
  const existing = new Set(playlist.trackIds)
  return props.tracks.length > 0 && props.tracks.every((track) => existing.has(track.id))
}

function addTo(id: string) {
  const playlist = playlists.get(id)
  if (!playlist) return
  const added = playlists.addTracks(id, props.tracks.map((track) => track.id))
  if (added === 0) {
    ui.toast(`这些歌曲已在「${playlist.name}」中`, 'info')
  } else {
    ui.toast(`已添加 ${added} 首到「${playlist.name}」`, 'success')
  }
  emit('close')
}

function createAndAdd() {
  const name = newName.value.trim()
  if (!name || creating.value) return
  creating.value = true
  const id = playlists.create(name)
  if (!id) {
    creating.value = false
    return
  }
  const added = playlists.addTracks(id, props.tracks.map((track) => track.id))
  ui.toast(`已创建「${name}」并添加 ${added} 首`, 'success')
  emit('close')
}
</script>

<template>
  <BaseModal title="添加到播放列表" :subtitle="countLabel" :width="440" @close="emit('close')">
    <div class="playlist-picker">
      <div v-if="playlists.playlists.length === 0" class="picker-empty">
        <ListMusic :size="20" />
        <p>暂无播放列表。</p>
      </div>

      <button
        v-for="entry in playlists.flatList"
        :key="entry.playlist.id"
        class="picker-row"
        :style="{ paddingLeft: `${9 + entry.depth * 16}px` }"
        @click="addTo(entry.playlist.id)"
      >
        <span class="picker-icon">
          <ListMusic :size="15" />
        </span>
        <span class="picker-name">{{ entry.playlist.name }}</span>
        <span class="picker-count">{{ playlists.trackIdsDeep(entry.playlist.id).length }} 首</span>
        <Check v-if="allIncluded(entry.playlist.id)" :size="14" class="picker-check" />
      </button>

      <form class="picker-create" @submit.prevent="createAndAdd">
        <span class="picker-icon">
          <Plus :size="15" />
        </span>
        <input
          v-model="newName"
          type="text"
          maxlength="48"
          placeholder="新建播放列表…"
          spellcheck="false"
          autocomplete="off"
          autofocus
        />
        <button class="btn btn-sm btn-soft" :disabled="!newName.trim()" type="submit">
          新建并添加
        </button>
      </form>
    </div>
  </BaseModal>
</template>

<style scoped>
.playlist-picker {
  display: flex;
  flex-direction: column;
  gap: 4px;
  max-height: 320px;
  overflow: auto;
}

.picker-empty {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 8px;
  padding: 24px 12px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
  text-align: center;
}

.picker-row {
  display: flex;
  align-items: center;
  gap: 10px;
  height: 42px;
  padding: 0 9px;
  border-radius: var(--radius-sm);
  color: var(--text-primary);
  text-align: left;
}

.picker-row:hover {
  background: var(--bg-hover);
}

.picker-icon {
  display: grid;
  place-items: center;
  width: 28px;
  height: 28px;
  border-radius: var(--radius-xs);
  background: var(--bg-hover);
  color: var(--text-tertiary);
  flex: none;
}

.picker-name {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  white-space: nowrap;
  text-overflow: ellipsis;
  font-size: var(--text-sm);
  font-weight: 500;
}

.picker-count {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  flex: none;
}

.picker-check {
  color: var(--accent);
}

.picker-create {
  display: flex;
  align-items: center;
  gap: 10px;
  margin-top: 6px;
  padding: 10px 9px 2px;
  border-top: 1px solid var(--border);
}

.picker-create input {
  flex: 1;
  min-width: 0;
  font-size: var(--text-sm);
  color: var(--text-primary);
}

.picker-create input::placeholder {
  color: var(--text-tertiary);
}
</style>
