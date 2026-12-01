<script setup lang="ts">
import { computed } from 'vue'

export type MdButtonVariant = 'filled' | 'elevated' | 'tonal' | 'outlined' | 'text'
export type MdButtonSize = 'sm' | 'md' | 'lg'
export type MdButtonTone = 'primary' | 'danger'

const props = withDefaults(
  defineProps<{
    variant?: MdButtonVariant
    size?: MdButtonSize
    tone?: MdButtonTone
    type?: 'button' | 'submit' | 'reset'
    disabled?: boolean
    loading?: boolean
  }>(),
  {
    variant: 'filled',
    size: 'md',
    tone: 'primary',
    type: 'button',
    disabled: false,
    loading: false,
  },
)

const classes = computed(() => {
  const sizeClass =
    props.size === 'sm'
      ? 'h-8 px-3.5 text-label-medium gap-1.5'
      : props.size === 'lg'
        ? 'h-12 px-6 text-label-large gap-2'
        : 'h-10 px-6 text-label-large gap-2'

  const stateLayer =
    'relative overflow-hidden before:content-[""] before:absolute before:inset-0 before:pointer-events-none before:opacity-0 hover:before:opacity-[0.08] focus-visible:before:opacity-[0.10] active:before:opacity-[0.12] before:transition-opacity before:duration-150'

  const variantClass = (() => {
    if (props.tone === 'danger') {
      if (props.variant === 'filled') {
        return 'bg-error text-on-error before:bg-on-error focus-visible:outline-error'
      }
      if (props.variant === 'elevated') {
        return 'bg-surface-container-low text-error shadow-elevation-1 hover:shadow-elevation-2 before:bg-error focus-visible:outline-error'
      }
      if (props.variant === 'tonal') {
        return 'bg-error-container text-on-error-container before:bg-on-error-container focus-visible:outline-error'
      }
      if (props.variant === 'outlined') {
        return 'border border-error/60 text-error before:bg-error focus-visible:outline-error'
      }
      return 'text-error before:bg-error focus-visible:outline-error'
    }
    if (props.variant === 'filled') {
      return 'bg-primary text-on-primary shadow-elevation-0 hover:shadow-elevation-1 before:bg-on-primary focus-visible:outline-primary'
    }
    if (props.variant === 'elevated') {
      return 'bg-surface-container-low text-primary shadow-elevation-1 hover:shadow-elevation-2 before:bg-primary focus-visible:outline-primary'
    }
    if (props.variant === 'tonal') {
      return 'bg-secondary-container text-on-secondary-container hover:shadow-elevation-1 before:bg-on-secondary-container focus-visible:outline-primary'
    }
    if (props.variant === 'outlined') {
      return 'border border-outline text-primary before:bg-primary focus-visible:outline-primary'
    }
    return 'text-primary before:bg-primary focus-visible:outline-primary'
  })()

  return [
    'inline-flex items-center justify-center rounded-corner-full font-medium select-none transition-all duration-150 ease-standard cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 disabled:opacity-38 disabled:shadow-none disabled:cursor-not-allowed',
    stateLayer,
    sizeClass,
    variantClass,
  ]
})
</script>

<template>
  <button :type="type" :disabled="disabled || loading" :class="classes">
    <span
      v-if="loading"
      class="inline-block size-4 rounded-corner-full border-2 border-current border-t-transparent animate-spin"
    />
    <slot />
  </button>
</template>
