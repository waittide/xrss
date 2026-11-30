<script setup lang="ts">
withDefaults(
  defineProps<{
    selected?: boolean
    clickable?: boolean
  }>(),
  {
    selected: false,
    clickable: true,
  },
)
</script>

<template>
  <button
    type="button"
    class="inline-flex h-8 items-center gap-1.5 rounded-corner-sm px-3 text-label-large transition-colors duration-150 shrink-0"
    :class="[
      clickable ? 'cursor-pointer' : 'cursor-default',
      selected
        ? 'bg-secondary-container text-on-secondary-container'
        : 'border border-outline-variant text-on-surface-variant hover:bg-on-surface/6',
    ]"
  >
    <slot />
  </button>
</template>
