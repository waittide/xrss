<script setup lang="ts">
import { onBeforeUnmount, onMounted, ref } from 'vue'
import { LuX } from 'vue-icons-plus/lu'
import MdIconButton from './MdIconButton.vue'

const props = withDefaults(
  defineProps<{
    open: boolean
    title?: string
    subtitle?: string
    maxWidthClass?: string
  }>(),
  {
    title: '',
    subtitle: '',
    maxWidthClass: 'sm:max-w-[460px]',
  },
)

const emit = defineEmits<{
  close: []
}>()

const dragY = ref(0)
let startY = 0
let dragging = false

function onKeydown(e: KeyboardEvent): void {
  if (props.open && e.key === 'Escape') {
    emit('close')
  }
}

function onHandleTouchStart(e: TouchEvent): void {
  if (e.touches.length !== 1) return
  startY = e.touches[0]!.clientY
  dragging = true
  dragY.value = 0
}

function onHandleTouchMove(e: TouchEvent): void {
  if (!dragging || e.touches.length !== 1) return
  const dy = e.touches[0]!.clientY - startY
  dragY.value = dy > 0 ? dy : 0
}

function onHandleTouchEnd(): void {
  if (!dragging) return
  dragging = false
  if (dragY.value > 72) {
    dragY.value = 0
    emit('close')
    return
  }
  dragY.value = 0
}

onMounted(() => window.addEventListener('keydown', onKeydown))
onBeforeUnmount(() => window.removeEventListener('keydown', onKeydown))
</script>

<template>
  <Teleport to="body">
    <Transition name="md-sheet">
      <div
        v-if="open"
        class="fixed inset-0 z-55 flex items-end sm:items-center justify-center sm:p-4 bg-scrim/45 backdrop-blur-[2px]"
        @click.self="emit('close')"
      >
        <div
          role="dialog"
          aria-modal="true"
          class="md-sheet-panel w-full bg-surface-container-low text-on-surface rounded-t-corner-xl sm:rounded-corner-xl shadow-elevation-3 flex flex-col max-h-[88dvh] overflow-hidden border-t sm:border border-outline-variant/25"
          :class="maxWidthClass"
          :style="dragY > 0 ? { transform: `translateY(${dragY}px)`, transition: 'none' } : undefined"
        >
          <!-- MD3 Drag Handle (Mobile) -->
          <div
            class="sm:hidden flex items-center justify-center pt-3 pb-1.5 cursor-grab touch-none shrink-0"
            @touchstart.passive="onHandleTouchStart"
            @touchmove.passive="onHandleTouchMove"
            @touchend="onHandleTouchEnd"
          >
            <div class="w-8 h-1 rounded-corner-full bg-on-surface-variant/40" />
          </div>

          <!-- Header -->
          <div
            v-if="title || $slots.header"
            class="flex items-start justify-between gap-3 px-6 pt-3 sm:pt-5 pb-3 shrink-0"
          >
            <slot name="header">
              <div class="min-w-0 flex-1">
                <h2 class="text-title-large font-medium text-on-surface truncate">{{ title }}</h2>
                <p v-if="subtitle" class="text-body-small text-on-surface-variant truncate mt-0.5">
                  {{ subtitle }}
                </p>
              </div>
            </slot>
            <MdIconButton
              size="sm"
              title="关闭"
              class="hidden sm:inline-flex shrink-0 -mr-1.5 -mt-0.5"
              @click="emit('close')"
            >
              <LuX class="size-4.5" />
            </MdIconButton>
          </div>

          <!-- Body -->
          <div
            class="px-6 pb-[max(1.5rem,env(safe-area-inset-bottom))] sm:pb-6 overflow-y-auto flex-1 min-h-0"
          >
            <slot />
          </div>
        </div>
      </div>
    </Transition>
  </Teleport>
</template>

<style scoped>
.md-sheet-enter-active,
.md-sheet-leave-active {
  transition: opacity 200ms cubic-bezier(0.2, 0, 0, 1);
}

.md-sheet-enter-active .md-sheet-panel,
.md-sheet-leave-active .md-sheet-panel {
  transition:
    transform 240ms cubic-bezier(0.2, 0, 0, 1),
    opacity 180ms cubic-bezier(0.2, 0, 0, 1);
}

.md-sheet-enter-from,
.md-sheet-leave-to {
  opacity: 0;
}

.md-sheet-enter-from .md-sheet-panel,
.md-sheet-leave-to .md-sheet-panel {
  transform: translateY(28px);
  opacity: 0.9;
}

@media (min-width: 640px) {
  .md-sheet-enter-from .md-sheet-panel,
  .md-sheet-leave-to .md-sheet-panel {
    transform: scale(0.96) translateY(8px);
    opacity: 0;
  }
}
</style>
