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

const m3eVariant = computed(() => {
  if (props.variant === 'surface') return 'surface'
  if (props.variant === 'secondary') return 'secondary-container'
  if (props.variant === 'tertiary') return 'tertiary-container'
  return 'primary-container'
})

const m3eSize = computed(() =>
  props.size === 'sm' ? 'small' : props.size === 'lg' ? 'large' : 'medium',
)
</script>

<template>
  <m3e-fab
    :variant="m3eVariant"
    :size="m3eSize"
    :extended="extended"
    :disabled="disabled"
    :title="title"
    :aria-label="ariaLabel || title"
  >
    <slot />
  </m3e-fab>
</template>
