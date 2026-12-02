<script setup lang="ts">
import {
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogOverlay,
  AlertDialogPortal,
  AlertDialogRoot,
  AlertDialogTitle,
} from 'reka-ui'
import { useConfirmStore } from '@/stores/confirm'
import Button from './Button.vue'

const confirm = useConfirmStore()

function onOpenChange(next: boolean): void {
  if (!next) confirm.finish(false)
}
</script>

<template>
  <AlertDialogRoot :open="confirm.open" @update:open="onOpenChange">
    <AlertDialogPortal>
      <AlertDialogOverlay class="fixed inset-0 z-[140] bg-black/50 backdrop-blur-[1px]" />
      <AlertDialogContent
        class="fixed left-1/2 top-1/2 z-[145] w-[calc(100vw-2rem)] max-w-md -translate-x-1/2 -translate-y-1/2 rounded-xl border border-border bg-background p-5 text-foreground shadow-lg outline-none"
      >
        <AlertDialogTitle class="text-base font-semibold leading-snug">
          {{ confirm.options.title }}
        </AlertDialogTitle>
        <AlertDialogDescription
          class="mt-2 text-sm text-muted-foreground leading-relaxed whitespace-pre-line"
        >
          {{ confirm.options.message }}
        </AlertDialogDescription>

        <div class="mt-5 flex items-center justify-end gap-2">
          <Button variant="outline" size="sm" @click="confirm.finish(false)">
            {{ confirm.options.cancelText || '取消' }}
          </Button>
          <Button
            :variant="confirm.options.danger ? 'destructive' : 'default'"
            size="sm"
            @click="confirm.finish(true)"
          >
            {{ confirm.options.confirmText || '确定' }}
          </Button>
        </div>
      </AlertDialogContent>
    </AlertDialogPortal>
  </AlertDialogRoot>
</template>
