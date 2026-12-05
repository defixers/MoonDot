<script setup lang="ts">
withDefaults(
  defineProps<{
    size?: number
  }>(),
  { size: 32 },
)
</script>

<template>
  <div
    class="moon-logo"
    :style="{
      width: `${size}px`,
      height: `${size}px`,
      borderRadius: `${Math.max(8, size * 0.28)}px`,
    }"
    aria-hidden="true"
  >
    <svg :width="size * 0.56" :height="size * 0.56" viewBox="0 0 24 24" fill="none">
      <path
        d="M19.4 14.9A8.4 8.4 0 0 1 9.1 4.6 8.5 8.5 0 1 0 19.4 14.9Z"
        fill="currentColor"
      />
      <circle cx="18.6" cy="6.1" r="1.45" fill="currentColor" />
    </svg>
  </div>
</template>

<style scoped>
.moon-logo {
  display: grid;
  place-items: center;
  flex: none;
  color: var(--accent-contrast);
  background:
    radial-gradient(120% 120% at 18% 8%, rgba(255, 255, 255, 0.34), transparent 55%),
    linear-gradient(145deg, var(--accent-strong), var(--accent));
  box-shadow:
    inset 0 0 0 1px rgba(255, 255, 255, 0.18),
    0 6px 16px color-mix(in srgb, var(--accent) 28%, transparent);
}
</style>
