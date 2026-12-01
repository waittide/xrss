<script setup lang="ts">
import { onBeforeUnmount, onMounted, useId } from 'vue'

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

const titleId = useId()

function onKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape' && props.open) {
    e.preventDefault()
    e.stopImmediatePropagation()
    emit('close')
  }
}

onMounted(() => window.addEventListener('keydown', onKeydown, true))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown, true))
</script>

<template>
  <Teleport to="body">
    <div
      v-if="open"
      class="fixed inset-0 z-60 flex items-center justify-center p-3 sm:p-4 pt-[max(0.75rem,env(safe-area-inset-top))] pb-[max(0.75rem,env(safe-area-inset-bottom))] bg-scrim/50 backdrop-blur-[2px]"
      @click.self="emit('close')"
    >
      <div
        role="dialog"
        aria-modal="true"
        :aria-labelledby="title ? titleId : undefined"
        class="w-full rounded-corner-xl bg-surface-container-high text-on-surface shadow-elevation-3 p-4 sm:p-6 max-h-[90dvh] flex flex-col gap-4"
        :class="maxWidth"
      >
        <h2
          v-if="title"
          :id="titleId"
          class="text-headline-small text-on-surface font-normal"
        >
          {{ title }}
        </h2>
        <div class="overflow-y-auto flex-1 pr-0.5">
          <slot />
        </div>
        <div v-if="$slots.actions" class="flex items-center justify-end gap-2 pt-2">
          <slot name="actions" />
        </div>
      </div>
    </div>
  </Teleport>
</template>
