<script setup lang="ts">
import { computed } from 'vue'

export type MdIconButtonVariant = 'standard' | 'filled' | 'tonal' | 'outlined'

const props = withDefaults(
  defineProps<{
    variant?: MdIconButtonVariant
    active?: boolean
    disabled?: boolean
    title?: string
    ariaLabel?: string
  }>(),
  {
    variant: 'standard',
    active: false,
    disabled: false,
  },
)

const classes = computed(() => {
  const base =
    'inline-flex size-10 items-center justify-center rounded-corner-full transition-colors duration-150 ease-standard cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:opacity-38 disabled:cursor-not-allowed shrink-0'
  if (props.variant === 'filled') {
    return `${base} ${props.active ? 'bg-primary text-on-primary' : 'bg-surface-container-highest text-primary hover:bg-primary/15'}`
  }
  if (props.variant === 'tonal') {
    return `${base} ${props.active ? 'bg-secondary-container text-on-secondary-container' : 'bg-surface-container-high text-on-surface-variant hover:bg-secondary-container/70'}`
  }
  if (props.variant === 'outlined') {
    return `${base} border border-outline-variant ${props.active ? 'bg-inverse-surface text-inverse-on-surface border-transparent' : 'text-on-surface-variant hover:bg-on-surface/8'}`
  }
  return `${base} ${props.active ? 'text-primary bg-primary/12' : 'text-on-surface-variant hover:bg-on-surface/8'}`
})
</script>

<template>
  <button
    type="button"
    :disabled="disabled"
    :title="title"
    :aria-label="ariaLabel || title"
    :class="classes"
  >
    <slot />
  </button>
</template>
