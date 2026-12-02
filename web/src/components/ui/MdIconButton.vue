<script setup lang="ts">
export type MdIconButtonVariant = 'standard' | 'filled' | 'tonal' | 'outlined'

withDefaults(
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
</script>

<template>
  <m3e-icon-button
    :variant="variant"
    :toggle="active || undefined"
    :selected="active || undefined"
    :disabled="disabled"
    :title="title"
    :aria-label="ariaLabel || title"
    :class="{ 'is-active-standard': active && variant === 'standard' }"
  >
    <slot />
  </m3e-icon-button>
</template>

<style scoped>
.is-active-standard {
  --m3e-icon-button-icon-color: var(--md-sys-color-primary);
}
</style>
