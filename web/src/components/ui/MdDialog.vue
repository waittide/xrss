<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title?: string
    maxWidth?: string
  }>(),
  {
    maxWidth: 'max-w-lg',
  },
)

const emit = defineEmits<{
  close: []
}>()

const maxWidthValue = computed(() => {
  if (props.maxWidth === 'max-w-md') return '28rem'
  if (props.maxWidth === 'max-w-xl') return '36rem'
  if (props.maxWidth === 'max-w-2xl') return '42rem'
  if (props.maxWidth === 'max-w-3xl') return '48rem'
  return '34rem'
})

function onClosed(): void {
  if (props.open) {
    emit('close')
  }
}
</script>

<template>
  <m3e-dialog
    class="xrss-dialog"
    dismissible
    :open="open"
    :style="{ '--m3e-dialog-max-width': maxWidthValue }"
    @closed="onClosed"
  >
    <span v-if="title" slot="header">{{ title }}</span>
    <slot />
    <div v-if="$slots.actions" slot="actions" class="dialog-actions">
      <slot name="actions" />
    </div>
  </m3e-dialog>
</template>

<style scoped>
.xrss-dialog {
  --m3e-dialog-min-width: min(21rem, calc(100vw - 2rem));
  --m3e-dialog-max-height: calc(90dvh - var(--safe-area-top) - var(--safe-area-bottom));
}

.dialog-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
}
</style>
