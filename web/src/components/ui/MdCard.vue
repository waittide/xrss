<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    variant?: 'elevated' | 'filled' | 'outlined'
    padding?: 'none' | 'sm' | 'md' | 'lg'
  }>(),
  {
    variant: 'filled',
    padding: 'md',
  },
)

const classes = computed(() => {
  const surface =
    props.variant === 'elevated'
      ? 'bg-surface-container-low shadow-elevation-1'
      : props.variant === 'outlined'
        ? 'bg-surface border border-outline-variant'
        : 'bg-surface-container-low'
  const pad =
    props.padding === 'none'
      ? ''
      : props.padding === 'sm'
        ? 'p-3'
        : props.padding === 'lg'
          ? 'p-6'
          : 'p-4'
  return ['rounded-corner-xl transition-colors duration-150', surface, pad]
})
</script>

<template>
  <div :class="classes">
    <slot />
  </div>
</template>
