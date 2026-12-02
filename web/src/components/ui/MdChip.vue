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
  <m3e-filter-chip
    :selected="selected"
    :disabled="!clickable"
  >
    <slot />
  </m3e-filter-chip>
</template>
