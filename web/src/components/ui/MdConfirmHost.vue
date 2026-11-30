<script setup lang="ts">
import { useI18n } from 'vue-i18n'
import { useConfirmStore } from '@/stores/confirm'
import MdButton from './MdButton.vue'
import MdDialog from './MdDialog.vue'

const { t } = useI18n()
const confirm = useConfirmStore()
</script>

<template>
  <MdDialog
    :open="confirm.open"
    :title="confirm.options.title"
    max-width="max-w-md"
    @close="confirm.finish(false)"
  >
    <p class="text-body-medium text-on-surface-variant whitespace-pre-line">
      {{ confirm.options.message }}
    </p>
    <template #actions>
      <MdButton variant="text" @click="confirm.finish(false)">
        {{ confirm.options.cancelText || t('common.cancel') }}
      </MdButton>
      <MdButton
        variant="filled"
        :tone="confirm.options.danger ? 'danger' : 'primary'"
        @click="confirm.finish(true)"
      >
        {{ confirm.options.confirmText || t('common.confirm') }}
      </MdButton>
    </template>
  </MdDialog>
</template>
