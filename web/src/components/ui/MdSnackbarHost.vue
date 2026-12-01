<script setup lang="ts">
import { useSnackbarStore } from '@/stores/snackbar'

const snackbar = useSnackbarStore()
</script>

<template>
  <Teleport to="body">
    <div
      v-if="snackbar.items.length"
      role="status"
      aria-live="polite"
      aria-atomic="true"
      class="fixed bottom-[calc(4.75rem+env(safe-area-inset-bottom))] sm:bottom-5 left-1/2 -translate-x-1/2 z-60 flex flex-col gap-2 w-[min(92vw,420px)] pointer-events-none"
    >
      <div
        v-for="item in snackbar.items"
        :key="item.id"
        class="pointer-events-auto flex items-center justify-between gap-3 rounded-corner-xs px-4 py-3 text-body-medium shadow-elevation-3 cursor-pointer"
        :class="
          item.tone === 'error'
            ? 'bg-error-container text-on-error-container'
            : 'bg-inverse-surface text-inverse-on-surface'
        "
        @click="snackbar.dismiss(item.id)"
      >
        <span>{{ item.message }}</span>
      </div>
    </div>
  </Teleport>
</template>
