<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref } from 'vue'
import { ChevronDown, ChevronRight, Clock3, ListMusic, Music2, Trash2, X } from 'lucide-vue-next'
import { revealItemInDir } from '@tauri-apps/plugin-opener'
import ContextMenu from './ContextMenu.vue'
import { formatTime } from '../lib/format'
import { useLibraryStore } from '../stores/library'
import { usePlayerStore } from '../stores/player'
import { useUiStore } from '../stores/ui'
import type { ContextMenuItem, Track } from '../types'

const player = usePlayerStore()
const library = useLibraryStore()
const ui = useUiStore()

const showHistory = ref(false)
const menu = ref<{ x: number; y: number; track: Track } | null>(null)

const current = computed(() => player.current)
const upcoming = computed(() => player.upcomingTracks)
const history = computed(() => player.historyTracks)

const menuItems = computed<ContextMenuItem[]>(() => {
  const track = menu.value?.track
  const favorite = track ? library.isFavorite(track.id) : false
  return [
    { label: '下一首播放', action: 'play-next', icon: 'play' },
    { label: favorite ? '取消收藏' : '收藏', action: 'heart', icon: 'heart' },
    { label: '在文件夹中显示', action: 'reveal', icon: 'reveal' },
    { divider: true, label: '', action: 'divider' },
    { label: '从队列移除', action: 'remove', icon: 'remove', danger: true },
  ]
})

function close() {
  ui.closeQueue()
}

/** Clicking a row switches playback to it; right click opens the queue actions. */
function playAt(index: number) {
  player.jumpTo(index)
}

function openMenu(event: MouseEvent, track: Track) {
  event.preventDefault()
  menu.value = { x: event.clientX, y: event.clientY, track }
}

function onMenuSelect(action: string) {
  const target = menu.value
  menu.value = null
  if (!target) return
  switch (action) {
    case 'play-next':
      player.playNextInQueue(target.track)
      break
    case 'heart':
      library.toggleFavorite(target.track.id)
      break
    case 'reveal':
      void revealItemInDir(target.track.path).catch(() =>
        ui.toast('无法在文件夹中显示', 'error'),
      )
      break
    case 'remove':
      player.removeFromQueue(target.track.id)
      break
  }
}

function playHistory(track: Track) {
  const index = player.queue.findIndex((item) => item.id === track.id)
  if (index >= 0) player.jumpTo(index)
  else void player.playTrack(track)
}

async function clearQueue() {
  const confirmed = await ui.confirm({
    title: '清空播放队列？',
    message: '会停止当前播放，并清空正在播放的曲目。',
    confirmText: '清空',
    danger: true,
  })
  if (!confirmed) return
  await player.clearQueue()
  close()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') close()
}

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
})

onUnmounted(() => {
  window.removeEventListener('keydown', onKeydown)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="queue" appear>
      <div class="queue-layer" @click.self="close">
        <aside class="queue-panel" role="dialog" aria-label="播放队列">
          <header class="queue-head">
            <div class="queue-title">
              <ListMusic :size="16" />
              <h2>播放队列</h2>
              <span class="queue-count">{{ player.queue.length }} 首</span>
            </div>
            <div class="queue-tools">
              <button
                class="icon-btn"
                title="清空队列"
                :disabled="player.queue.length === 0"
                @click="clearQueue"
              >
                <Trash2 :size="15" />
              </button>
              <button class="icon-btn" title="关闭" @click="close">
                <X :size="15" />
              </button>
            </div>
          </header>

          <div class="queue-body scroll-area">
            <section v-if="current" class="queue-section">
              <span class="queue-label">正在播放</span>
              <div
                class="queue-row is-current"
                role="button"
                tabindex="0"
                @dblclick="player.toggle()"
                @keydown.enter="player.toggle()"
                @keydown.space.prevent="player.toggle()"
              >
                <span class="row-main">
                  <Music2 :size="14" class="row-icon" />
                  <span class="row-copy">
                    <span class="row-title text-ellipsis">{{ player.titleFor(current) }}</span>
                    <span class="row-sub text-ellipsis">
                      {{ current.artist || '未知艺术家' }}
                    </span>
                  </span>
                </span>
                <span class="row-time">{{ formatTime(current.duration) }}</span>
              </div>
            </section>

            <section class="queue-section">
              <span class="queue-label">
                待播{{ upcoming.length > 0 ? ` · ${upcoming.length} 首` : '' }}
              </span>
              <div v-if="upcoming.length === 0" class="queue-empty">
                <p>还没有待播放的曲目。</p>
                <p class="queue-empty-hint">从曲库双击歌曲或播放全部来填满队列。</p>
              </div>
              <div
                v-for="(track, offset) in upcoming"
                :key="`${track.id}-${offset}`"
                class="queue-row"
                role="button"
                tabindex="0"
                :title="`${track.title} · ${track.artist || '未知艺术家'}`"
                @click="playAt(player.index + 1 + offset)"
                @keydown.enter="playAt(player.index + 1 + offset)"
                @keydown.space.prevent="playAt(player.index + 1 + offset)"
                @contextmenu="openMenu($event, track)"
              >
                <span class="row-index">{{ player.index + 2 + offset }}</span>
                <span class="row-copy">
                  <span class="row-title text-ellipsis">{{ player.titleFor(track) }}</span>
                  <span class="row-sub text-ellipsis">{{ track.artist || '未知艺术家' }}</span>
                </span>
                <span class="row-time">{{ formatTime(track.duration) }}</span>
              </div>
            </section>

            <section v-if="history.length > 0" class="queue-section history-section">
              <button class="history-toggle" @click="showHistory = !showHistory">
                <ChevronDown v-if="showHistory" :size="14" />
                <ChevronRight v-else :size="14" />
                <Clock3 :size="13" />
                <span>播放历史</span>
                <span class="history-count">{{ history.length }}</span>
              </button>
              <template v-if="showHistory">
                <div
                  v-for="track in history"
                  :key="track.id"
                  class="queue-row history-row"
                  role="button"
                  tabindex="0"
                  :title="`${track.title} · ${track.artist || '未知艺术家'}`"
                  @click="playHistory(track)"
                  @keydown.enter="playHistory(track)"
                  @keydown.space.prevent="playHistory(track)"
                >
                  <span class="row-index">
                    <Clock3 :size="12" />
                  </span>
                  <span class="row-copy">
                    <span class="row-title text-ellipsis">{{ player.titleFor(track) }}</span>
                    <span class="row-sub text-ellipsis">{{ track.artist || '未知艺术家' }}</span>
                  </span>
                  <span class="row-time">{{ formatTime(track.duration) }}</span>
                </div>
              </template>
            </section>

            <div v-if="!current" class="queue-empty is-empty-queue">
              <ListMusic :size="26" />
              <p>队列是空的。</p>
              <p class="queue-empty-hint">在曲库里双击歌曲，或使用「播放全部」开始。</p>
            </div>
          </div>
        </aside>
      </div>
    </Transition>
  </Teleport>

  <ContextMenu
    v-if="menu"
    :items="menuItems"
    :x="menu.x"
    :y="menu.y"
    @close="menu = null"
    @select="onMenuSelect"
  />
</template>

<style scoped>
.queue-layer {
  position: fixed;
  inset: 0 0 var(--player-height) 0;
  z-index: 90;
  background: color-mix(in srgb, var(--bg-app) 34%, transparent);
}

.queue-panel {
  position: absolute;
  top: 0;
  right: 0;
  bottom: 0;
  display: flex;
  flex-direction: column;
  width: min(384px, 92vw);
  border-left: 1px solid var(--border);
  background: var(--bg-elevated);
  box-shadow: var(--shadow-md);
}

.queue-head {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 12px;
  padding: 14px 12px 12px 16px;
  border-bottom: 1px solid var(--border);
}

.queue-title {
  display: flex;
  align-items: baseline;
  gap: 8px;
  min-width: 0;
  color: var(--text-secondary);
}

.queue-title h2 {
  color: var(--text-primary);
  font-family: var(--font-display);
  font-size: var(--text-md);
  font-weight: 650;
}

.queue-count {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.queue-tools {
  display: flex;
  align-items: center;
  gap: 2px;
  flex: none;
}

.queue-body {
  flex: 1;
  min-height: 0;
  overflow: auto;
  padding: 8px 8px 18px;
}

.queue-section + .queue-section {
  margin-top: 10px;
}

.queue-label {
  display: block;
  padding: 6px 8px 4px;
  color: var(--text-tertiary);
  font-size: 10px;
  font-weight: 600;
  letter-spacing: 0.1em;
}

.queue-row {
  display: flex;
  align-items: center;
  gap: 9px;
  height: var(--row-height);
  min-height: 36px;
  padding: 0 8px;
  border-radius: var(--radius-sm);
  cursor: pointer;
  user-select: none;
}

.queue-row:hover {
  background: var(--bg-hover);
}

.queue-row.is-current {
  background: var(--accent-softer);
}

.queue-row.is-current .row-title {
  color: var(--accent-strong);
}

.row-main {
  display: flex;
  align-items: center;
  gap: 9px;
  min-width: 0;
  flex: 1;
}

.row-icon {
  color: var(--accent);
  flex: none;
}

.row-index {
  display: grid;
  place-items: center;
  width: 18px;
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  flex: none;
}

.row-copy {
  display: flex;
  flex-direction: column;
  gap: 1px;
  min-width: 0;
  flex: 1;
}

.row-title {
  color: var(--text-primary);
  font-size: var(--text-sm);
  font-weight: 500;
}

.row-sub {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.row-time {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  font-variant-numeric: tabular-nums;
  flex: none;
}

.queue-empty {
  padding: 22px 16px;
  color: var(--text-tertiary);
  font-size: var(--text-sm);
  line-height: 1.7;
}

.queue-empty.is-empty-queue {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 6px;
  padding-top: 70px;
  text-align: center;
}

.queue-empty-hint {
  color: var(--text-tertiary);
  font-size: var(--text-xs);
}

.history-toggle {
  display: flex;
  align-items: center;
  gap: 6px;
  width: 100%;
  padding: 7px 8px;
  border-radius: var(--radius-sm);
  color: var(--text-tertiary);
  font-size: var(--text-xs);
  text-align: left;
}

.history-toggle:hover {
  background: var(--bg-hover);
  color: var(--text-secondary);
}

.history-count {
  margin-left: auto;
  font-variant-numeric: tabular-nums;
}

.history-row {
  opacity: 0.82;
}

.queue-enter-active,
.queue-leave-active {
  transition: opacity 160ms var(--ease);
}

.queue-enter-active .queue-panel,
.queue-leave-active .queue-panel {
  transition: transform 200ms var(--ease);
}

.queue-enter-from,
.queue-leave-to {
  opacity: 0;
}

.queue-enter-from .queue-panel,
.queue-leave-to .queue-panel {
  transform: translateX(24px);
}

@media (prefers-reduced-motion: reduce) {
  .queue-enter-active,
  .queue-leave-active,
  .queue-enter-active .queue-panel,
  .queue-leave-active .queue-panel {
    transition: none;
  }
}
</style>
