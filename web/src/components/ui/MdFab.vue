<script setup lang="ts">
import { computed } from 'vue'

export type MdFabVariant = 'primary' | 'surface' | 'secondary' | 'tertiary'
export type MdFabSize = 'sm' | 'md' | 'lg'

const props = withDefaults(
  defineProps<{
    variant?: MdFabVariant
    size?: MdFabSize
    extended?: boolean
    title?: string
    ariaLabel?: string
    disabled?: boolean
  }>(),
  {
    variant: 'primary',
    size: 'md',
    extended: false,
    disabled: false,
  },
)

const classes = computed(() => {
  const color =
    props.variant === 'surface'
      ? 'bg-surface-container-high text-primary before:bg-primary'
      : props.variant === 'secondary'
        ? 'bg-secondary-container text-on-secondary-container before:bg-on-secondary-container'
        : props.variant === 'tertiary'
          ? 'bg-tertiary-container text-on-tertiary-container before:bg-on-tertiary-container'
          : 'bg-primary-container text-on-primary-container before:bg-on-primary-container'

  const sizing = props.extended
    ? 'h-14 px-4 gap-3 rounded-corner-lg text-label-large font-medium'
    : props.size === 'sm'
      ? 'size-10 rounded-corner-md'
      : props.size === 'lg'
        ? 'size-24 rounded-corner-xl'
        : 'size-14 rounded-corner-lg'

  return [
    'relative overflow-hidden inline-flex items-center justify-center shadow-elevation-3 hover:shadow-elevation-4 active:scale-95 transition-all duration-150 ease-standard cursor-pointer select-none focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary disabled:opacity-38 disabled:cursor-not-allowed',
    'before:content-[""] before:absolute before:inset-0 before:pointer-events-none before:opacity-0 hover:before:opacity-[0.08] active:before:opacity-[0.12] before:transition-opacity',
    color,
    sizing,
  ]
})
</script>

<template>
  <button
    type="button"
    :title="title"
    :aria-label="ariaLabel || title"
    :disabled="disabled"
    :class="classes"
  >
    <slot />
  </button>
</template>
