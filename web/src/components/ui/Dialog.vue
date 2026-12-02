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
    description?: string
    contentClass?: string
  }>(),
  {
    title: '',
    description: '',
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
      <DialogOverlay
        class="fixed inset-0 z-[80] bg-black/50 backdrop-blur-[1px] transition-opacity"
      />
      <DialogContent
        :class="
          cn(
            'fixed left-1/2 top-1/2 z-[85] flex max-h-[calc(100dvh-2rem)] w-[calc(100vw-2rem)] max-w-lg -translate-x-1/2 -translate-y-1/2 flex-col rounded-xl border border-border bg-background text-foreground shadow-lg outline-none',
            props.contentClass,
          )
        "
      >
        <div
          v-if="title || $slots.header"
          class="flex items-start justify-between gap-3 border-b border-border px-5 py-4 shrink-0"
        >
          <div class="min-w-0 flex-1">
            <DialogTitle class="text-base font-semibold leading-snug tracking-tight">
              <slot name="header">{{ title }}</slot>
            </DialogTitle>
            <DialogDescription
              v-if="description"
              class="mt-1 text-xs text-muted-foreground"
            >
              {{ description }}
            </DialogDescription>
          </div>
          <DialogClose
            aria-label="关闭"
            class="inline-flex size-7 shrink-0 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring cursor-pointer"
          >
            <LuX class="size-4" />
          </DialogClose>
        </div>
        <DialogTitle v-else class="sr-only">Dialog</DialogTitle>
        <DialogDescription v-if="!description" class="sr-only">Dialog content</DialogDescription>

        <div class="flex-1 overflow-y-auto px-5 py-4 min-h-0">
          <slot />
        </div>

        <div
          v-if="$slots.footer"
          class="flex items-center justify-end gap-2 border-t border-border px-5 py-3.5 shrink-0"
        >
          <slot name="footer" />
        </div>
      </DialogContent>
    </DialogPortal>
  </DialogRoot>
</template>
