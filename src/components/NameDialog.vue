<script setup lang="ts">
import { nextTick, onMounted, ref } from 'vue'
import BaseModal from './BaseModal.vue'

const props = withDefaults(
  defineProps<{
    title: string
    value?: string
    placeholder?: string
    confirmText?: string
  }>(),
  { value: '', placeholder: '输入名称', confirmText: '确定' },
)

const emit = defineEmits<{
  close: []
  confirm: [name: string]
}>()

const name = ref(props.value)
const input = ref<HTMLInputElement | null>(null)

function submit() {
  const trimmed = name.value.trim()
  if (!trimmed) return
  emit('confirm', trimmed)
}

onMounted(async () => {
  await nextTick()
  input.value?.focus()
  input.value?.select()
})
</script>

<template>
  <BaseModal :title="title" :width="400" @close="emit('close')">
    <form @submit.prevent="submit">
      <input
        ref="input"
        v-model="name"
        class="name-input"
        type="text"
        maxlength="48"
        :placeholder="placeholder"
        spellcheck="false"
        autocomplete="off"
      />
    </form>

    <template #footer>
      <button class="btn btn-ghost" @click="emit('close')">取消</button>
      <button class="btn btn-primary" :disabled="!name.trim()" @click="submit">
        {{ confirmText }}
      </button>
    </template>
  </BaseModal>
</template>

<style scoped>
.name-input {
  width: 100%;
  height: 40px;
  padding: 0 13px;
  border: 1px solid var(--border);
  border-radius: var(--radius-sm);
  background: var(--bg-input);
  color: var(--text-primary);
  font-size: var(--text-md);
  transition:
    border-color var(--duration-fast) var(--ease),
    background var(--duration-fast) var(--ease);
}

.name-input:focus {
  border-color: color-mix(in srgb, var(--accent) 55%, transparent);
  background: var(--bg-elevated);
  outline: none;
}

.name-input::placeholder {
  color: var(--text-tertiary);
}
</style>
