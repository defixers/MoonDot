<script setup lang="ts">
import { Check, CircleAlert, Sparkles, X } from 'lucide-vue-next'
import { useUiStore } from '../stores/ui'

const ui = useUiStore()
</script>

<template>
  <Teleport to="body">
    <div class="toast-stack" aria-live="polite">
      <TransitionGroup name="toast">
        <div
          v-for="toast in ui.toasts"
          :key="toast.id"
          class="toast"
          :class="`is-${toast.kind}`"
        >
          <span class="toast-icon">
            <Check v-if="toast.kind === 'success'" :size="14" />
            <CircleAlert v-else-if="toast.kind === 'error'" :size="14" />
            <Sparkles v-else :size="14" />
          </span>
          <span class="toast-message">{{ toast.message }}</span>
          <button class="toast-close" title="关闭" @click="ui.dismissToast(toast.id)">
            <X :size="12" />
          </button>
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped>
.toast-stack {
  position: fixed;
  top: calc(var(--titlebar-height) + 10px);
  right: 18px;
  z-index: 120;
  display: flex;
  flex-direction: column;
  align-items: flex-end;
  gap: 8px;
  pointer-events: none;
}

.toast {
  display: flex;
  align-items: center;
  gap: 9px;
  max-width: 380px;
  padding: 9px 10px 9px 12px;
  border: 1px solid var(--border);
  border-radius: var(--radius-md);
  background: var(--bg-elevated);
  color: var(--text-primary);
  box-shadow: var(--shadow-md);
  font-size: var(--text-sm);
  pointer-events: auto;
}

.toast-icon {
  display: grid;
  place-items: center;
  width: 22px;
  height: 22px;
  border-radius: 50%;
  background: var(--bg-hover);
  color: var(--text-secondary);
  flex: none;
}

.is-success .toast-icon {
  background: var(--accent-soft);
  color: var(--accent-strong);
}

.is-error .toast-icon {
  background: var(--danger-soft);
  color: var(--danger);
}

.toast-message {
  line-height: 1.45;
}

.toast-close {
  display: grid;
  place-items: center;
  width: 20px;
  height: 20px;
  margin-left: 2px;
  border-radius: 50%;
  color: var(--text-tertiary);
  flex: none;
}

.toast-close:hover {
  background: var(--bg-hover);
  color: var(--text-primary);
}

.toast-enter-active,
.toast-leave-active {
  transition:
    opacity var(--duration-base) var(--ease),
    transform var(--duration-base) var(--ease);
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(-6px) scale(0.98);
}
</style>
