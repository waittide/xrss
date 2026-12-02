<script setup lang="ts">
import {
  DialogClose,
  DialogContent,
  DialogDescription,
  DialogOverlay,
  DialogPortal,
  DialogRoot,
  DialogTitle,
} from 'reka-ui'
import { LuX } from 'vue-icons-plus/lu'
import { cn } from '@/lib/utils'

const props = withDefaults(
  defineProps<{
    open: boolean
    title?: string
    subtitle?: string
    contentClass?: string
  }>(),
  {
    title: '',
    subtitle: '',
    contentClass: '',
  },
)

const emit = defineEmits<{
  close: []
}>()

function onOpenChange(next: boolean): void {
  if (!next) emit('close')
}
</script>

<template>
  <DialogRoot :open="open" @update:open="onOpenChange">
    <DialogPortal>
      <DialogOverlay class="fixed inset-0 z-[60] bg-black/50 backdrop-blur-[1px]" />
      <DialogContent
        :class="
          cn(
            'fixed inset-x-0 bottom-0 z-[65] mx-auto flex max-h-[85dvh] w-full max-w-lg flex-col rounded-t-2xl border-t border-x border-border bg-background text-foreground shadow-xl outline-none pb-[var(--safe-area-bottom)]',
            props.contentClass,
          )
        "
      >
        <div class="mx-auto mt-2.5 mb-1 h-1 w-10 rounded-full bg-muted-foreground/30 shrink-0" />

        <div
          v-if="title || $slots.header"
          class="flex items-start justify-between gap-3 border-b border-border px-5 py-3 shrink-0"
        >
          <div class="min-w-0 flex-1">
            <DialogTitle class="text-base font-semibold leading-snug truncate">
              <slot name="header">{{ title }}</slot>
            </DialogTitle>
            <DialogDescription v-if="subtitle" class="mt-0.5 text-xs text-muted-foreground truncate">
              {{ subtitle }}
            </DialogDescription>
          </div>
          <DialogClose
            aria-label="关闭"
            class="inline-flex size-7 shrink-0 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
          >
            <LuX class="size-4" />
          </DialogClose>
        </div>
        <DialogTitle v-else class="sr-only">Sheet</DialogTitle>
        <DialogDescription v-if="!subtitle" class="sr-only">Sheet content</DialogDescription>

        <div class="flex-1 overflow-y-auto px-5 py-4 min-h-0">
          <slot />
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
