<script setup lang="ts">
import { computed, onMounted, onUnmounted, ref, type Component } from 'vue'
import {
  FolderOpen,
  Heart,
  ListPlus,
  Pencil,
  Play,
  Trash2,
} from 'lucide-vue-next'
import type { ContextMenuItem } from '../types'

const props = defineProps<{
  items: ContextMenuItem[]
  x: number
  y: number
}>()

const emit = defineEmits<{
  close: []
  select: [action: string]
}>()

const iconMap: Record<string, Component> = {
  play: Play,
  playlist: ListPlus,
  heart: Heart,
  reveal: FolderOpen,
  remove: Trash2,
  rename: Pencil,
}

const menuWidth = 210
const position = ref({ left: props.x, top: props.y })
const menuEl = ref<HTMLElement | null>(null)

const estimatedHeight = computed(
  () => props.items.reduce((height, item) => height + (item.divider ? 9 : 34), 8),
)

function close() {
  emit('close')
}

function choose(item: ContextMenuItem) {
  if (item.disabled) return
  emit('select', item.action)
  emit('close')
}

let timer: number | null = null
let opened = false

function onPointerDown(event: PointerEvent) {
  if (!opened) return
  if (menuEl.value?.contains(event.target as Node)) return
  close()
}

function onKeydown(event: KeyboardEvent) {
  if (event.key === 'Escape') close()
}

function onWindowChange() {
  if (opened) close()
}

onMounted(() => {
  const left = Math.min(props.x, window.innerWidth - menuWidth - 10)
  const top = Math.min(props.y, window.innerHeight - estimatedHeight.value - 10)
  position.value = { left: Math.max(8, left), top: Math.max(8, top) }

  timer = window.setTimeout(() => {
    opened = true
  }, 0)
  window.addEventListener('pointerdown', onPointerDown, true)
  window.addEventListener('keydown', onKeydown)
  window.addEventListener('blur', onWindowChange)
  window.addEventListener('wheel', onWindowChange, { passive: true })
})

onUnmounted(() => {
  if (timer !== null) window.clearTimeout(timer)
  window.removeEventListener('pointerdown', onPointerDown, true)
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('blur', onWindowChange)
  window.removeEventListener('wheel', onWindowChange)
})
</script>

<template>
  <Teleport to="body">
    <Transition name="menu" appear>
      <div
        ref="menuEl"
        class="context-menu"
        role="menu"
        :style="{
          left: `${position.left}px`,
          top: `${position.top}px`,
          width: `${menuWidth}px`,
        }"
        @contextmenu.prevent
      >
        <template v-for="(item, index) in items" :key="`${item.action}-${index}`">
          <div v-if="item.divider" class="menu-divider" role="separator" />
          <button
            v-else
            class="menu-item"
            :class="{ 'is-danger': item.danger }"
            :disabled="item.disabled"
            role="menuitem"
            @click="choose(item)"
          >
            <component
              :is="iconMap[item.icon ?? '']"
              v-if="item.icon && iconMap[item.icon]"
              :size="14"
            />
            <span>{{ item.label }}</span>
          </button>
        </template>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.context-menu {
  position: fixed;
  z-index: 110;
  padding: 4px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: color-mix(in srgb, var(--bg-elevated) 94%, transparent);
  backdrop-filter: blur(18px);
  box-shadow: var(--shadow-md);
  user-select: none;
}

.menu-item {
  display: flex;
  align-items: center;
  gap: 9px;
  width: 100%;
  height: 32px;
  padding: 0 9px;
  border-radius: var(--radius-xs);
  color: var(--text-primary);
  font-size: var(--text-sm);
  text-align: left;
}

.menu-item svg {
  color: var(--text-tertiary);
}

.menu-item:hover:not(:disabled) {
  background: var(--bg-hover);
}

.menu-item:hover:not(:disabled) svg {
  color: var(--text-secondary);
}

.menu-item.is-danger {
  color: var(--danger);
}

.menu-item.is-danger svg {
  color: var(--danger);
}

.menu-item.is-danger:hover:not(:disabled) {
  background: var(--danger-soft);
}

.menu-divider {
  height: 1px;
  margin: 4px 8px;
  background: var(--border);
}

.menu-enter-active,
.menu-leave-active {
  transition:
    opacity 120ms var(--ease),
    transform 120ms var(--ease);
}

.menu-enter-from,
.menu-leave-to {
  opacity: 0;
  transform: scale(0.97);
}
</style>
