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

const m3eSize = computed(() =>
  props.size === 'sm' ? 'small' : props.size === 'lg' ? 'large' : 'medium',
)
</script>

<template>
  <m3e-button
    :variant="variant"
    :size="m3eSize"
    :type="type"
    :disabled="disabled || loading"
    :class="{ 'is-danger': tone === 'danger' }"
  >
    <span v-if="loading" class="spinner" aria-hidden="true" />
    <span class="btn-content"><slot /></span>
  </m3e-button>
</template>

<style scoped>
.btn-content {
  display: inline-flex;
  align-items: center;
  gap: 0.4rem;
}

.spinner {
  display: inline-block;
  width: 0.9rem;
  height: 0.9rem;
  border-radius: 9999px;
  border: 2px solid currentColor;
  border-top-color: transparent;
  margin-right: 0.35rem;
  animation: md-spin 0.7s linear infinite;
}

@keyframes md-spin {
  to {
    transform: rotate(360deg);
  }
}

.is-danger {
  --m3e-filled-button-container-color: var(--md-sys-color-error);
  --m3e-filled-button-label-text-color: var(--md-sys-color-on-error);
  --m3e-tonal-button-container-color: var(--md-sys-color-error-container);
  --m3e-tonal-button-label-text-color: var(--md-sys-color-on-error-container);
  --m3e-outlined-button-label-text-color: var(--md-sys-color-error);
  --m3e-outlined-button-outline-color: var(--md-sys-color-error);
  --m3e-text-button-label-text-color: var(--md-sys-color-error);
}
</style>
