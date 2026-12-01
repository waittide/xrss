<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    variant?: 'elevated' | 'filled' | 'outlined'
    padding?: 'none' | 'sm' | 'md' | 'lg'
    shape?: 'md' | 'lg' | 'lg-increased' | 'xl'
  }>(),
  {
    variant: 'filled',
    padding: 'md',
    shape: 'md',
  },
)

const classes = computed(() => {
  const surface =
    props.variant === 'elevated'
      ? 'bg-surface-container-low shadow-elevation-1'
      : props.variant === 'outlined'
        ? 'bg-surface border border-outline-variant'
        : 'bg-surface-container-highest'
  const pad =
    props.padding === 'none'
      ? ''
      : props.padding === 'sm'
        ? 'p-3'
        : props.padding === 'lg'
          ? 'p-6'
          : 'p-4'
  const radius =
    props.shape === 'xl'
      ? 'rounded-corner-xl'
      : props.shape === 'lg-increased'
        ? 'rounded-corner-lg-increased'
        : props.shape === 'lg'
          ? 'rounded-corner-lg'
          : 'rounded-corner-md'
  return [radius, 'transition-colors duration-150', surface, pad]
})
</script>

<template>
  <div :class="classes">
    <slot />
  </div>
</template>
