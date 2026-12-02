<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useConfirmStore } from '@/stores/confirm'

const { t } = useI18n()
const confirm = useConfirmStore()

function onClosed(): void {
  if (confirm.open) {
    confirm.finish(false)
  }
}
</script>

<template>
  <m3e-dialog
    class="confirm-dialog"
    alert
    :open="confirm.open"
    @closed="onClosed"
  >
    <span slot="header">{{ confirm.options.title }}</span>
    <p class="confirm-message md-body-medium">
      {{ confirm.options.message }}
    </p>
    <div slot="actions" class="confirm-actions">
      <m3e-button variant="text" @click="confirm.finish(false)">
        {{ confirm.options.cancelText || t('common.cancel') }}
      </m3e-button>
      <m3e-button
        variant="filled"
        :class="{ 'is-danger': confirm.options.danger }"
        @click="confirm.finish(true)"
      >
        {{ confirm.options.confirmText || t('common.confirm') }}
      </m3e-button>
    </div>
  </m3e-dialog>
</template>

<style scoped>
.confirm-dialog {
  --m3e-dialog-max-width: min(28rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(20rem, calc(100vw - 2rem));
}

.confirm-message {
  color: var(--md-sys-color-on-surface-variant);
  white-space: pre-line;
}

.confirm-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
}

.is-danger {
  --m3e-filled-button-container-color: var(--md-sys-color-error);
  --m3e-filled-button-label-text-color: var(--md-sys-color-on-error);
}
</style>
