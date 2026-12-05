<script setup lang="ts">
import { computed } from 'vue'
import BaseModal from './BaseModal.vue'
import { useUiStore } from '../stores/ui'

const ui = useUiStore()
const state = computed(() => ui.confirmState)

function resolve(value: boolean) {
  ui.resolveConfirm(value)
}
</script>

<template>
  <BaseModal
    v-if="state"
    :title="state.title"
    :subtitle="state.message"
    :width="400"
    @close="resolve(false)"
  >
    <template #footer>
      <button class="btn btn-ghost" @click="resolve(false)">
        {{ state.cancelText || '取消' }}
      </button>
      <button
        class="btn"
        :class="state.danger ? 'btn-danger' : 'btn-primary'"
        @click="resolve(true)"
      >
        {{ state.confirmText || '确定' }}
      </button>
    </template>
  </BaseModal>
</template>
