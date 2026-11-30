<script setup lang="ts">
import { computed } from 'vue'

export type MdButtonVariant = 'filled' | 'tonal' | 'outlined' | 'text'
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
        : 'h-10 px-5 text-label-large gap-2'

  const variantClass = (() => {
    if (props.tone === 'danger') {
      if (props.variant === 'filled') {
        return 'bg-error text-on-error hover:brightness-105'
      }
      if (props.variant === 'tonal') {
        return 'bg-error-container text-on-error-container hover:brightness-95'
      }
      if (props.variant === 'outlined') {
        return 'border border-error/50 text-error hover:bg-error/10'
      }
      return 'text-error hover:bg-error/10'
    }
    if (props.variant === 'filled') {
      return 'bg-primary text-on-primary shadow-elevation-1 hover:brightness-105'
    }
    if (props.variant === 'tonal') {
      return 'bg-secondary-container text-on-secondary-container hover:brightness-95'
    }
    if (props.variant === 'outlined') {
      return 'border border-outline text-primary hover:bg-primary/8'
    }
    return 'text-primary hover:bg-primary/8'
  })()

  return [
    'inline-flex items-center justify-center rounded-corner-full font-medium select-none transition-all duration-150 ease-standard cursor-pointer disabled:opacity-45 disabled:cursor-not-allowed',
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
