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
      class="snackbar-host"
    >
      <div
        v-for="item in snackbar.items"
        :key="item.id"
        class="snackbar-item md-body-medium"
        :class="item.tone === 'error' ? 'is-error' : 'is-default'"
        @click="snackbar.dismiss(item.id)"
      >
        <span>{{ item.message }}</span>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.snackbar-host {
  position: fixed;
  bottom: calc(4.75rem + var(--safe-area-bottom));
  left: 50%;
  transform: translateX(-50%);
  z-index: var(--z-snackbar);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  width: min(92vw, 420px);
  pointer-events: none;
}

@media (min-width: 840px) {
  .snackbar-host {
    bottom: 1.25rem;
  }
}

.snackbar-item {
  pointer-events: auto;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  border-radius: var(--md-sys-shape-corner-extra-small);
  padding: 0.75rem 1rem;
  box-shadow: var(--md-sys-elevation-3);
  cursor: pointer;
}

.snackbar-item.is-default {
  background: var(--md-sys-color-inverse-surface);
  color: var(--md-sys-color-inverse-on-surface);
}

.snackbar-item.is-error {
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}
</style>
