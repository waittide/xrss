<script setup lang="ts">
import { LuAlertCircle, LuCheckCircle2, LuInfo, LuX } from 'vue-icons-plus/lu'
import { useSnackbarStore } from '@/stores/snackbar'

const snackbar = useSnackbarStore()
</script>

<template>
  <div
    class="pointer-events-none fixed inset-x-0 bottom-[calc(1rem+var(--safe-area-bottom))] z-[160] flex flex-col items-center gap-2 px-4 sm:items-end"
    aria-live="polite"
  >
    <TransitionGroup name="toast">
      <div
        v-for="item in snackbar.items"
        :key="item.id"
        role="status"
        class="pointer-events-auto flex w-full max-w-sm items-center gap-2.5 rounded-lg border px-3.5 py-2.5 text-sm shadow-lg"
        :class="
          item.tone === 'error'
            ? 'border-destructive/40 bg-destructive text-destructive-foreground'
            : 'border-border bg-popover text-popover-foreground'
        "
      >
        <LuAlertCircle v-if="item.tone === 'error'" class="size-4 shrink-0" />
        <LuCheckCircle2 v-else-if="item.tone === 'success'" class="size-4 shrink-0 text-primary" />
        <LuInfo v-else class="size-4 shrink-0 text-muted-foreground" />
        <span class="flex-1 min-w-0 break-words leading-snug">{{ item.message }}</span>
        <button
          type="button"
          aria-label="关闭通知"
          class="inline-flex size-6 shrink-0 items-center justify-center rounded-sm opacity-70 transition-opacity hover:opacity-100 cursor-pointer"
          @click="snackbar.dismiss(item.id)"
        >
          <LuX class="size-3.5" />
        </button>
      </div>
    </TransitionGroup>
  </div>
</template>

<style scoped>
.toast-enter-active,
.toast-leave-active {
  transition: opacity 160ms ease, transform 160ms ease;
}
.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(8px);
}
</style>
