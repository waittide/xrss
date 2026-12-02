<script setup lang="ts">
import { LuLoader2 } from 'vue-icons-plus/lu'

defineProps<{
  pullDistance: number
  progress: number
  ready: boolean
  refreshing: boolean
}>()
</script>

<template>
  <div
    class="pointer-events-none absolute inset-x-0 top-0 z-20 flex justify-center overflow-visible"
    aria-live="polite"
  >
    <div
      v-if="refreshing || pullDistance > 6"
      class="inline-flex h-9 items-center gap-2 rounded-full border border-border bg-popover px-3.5 text-xs font-medium text-foreground shadow-md transition-transform duration-150"
      :style="{
        transform: refreshing
          ? 'translateY(12px) scale(1)'
          : `translateY(${Math.max(4, pullDistance - 24)}px) scale(${0.8 + progress * 0.2})`,
        opacity: refreshing ? 1 : Math.min(1, progress * 1.25),
      }"
    >
      <LuLoader2
        class="size-3.5 text-primary"
        :class="refreshing ? 'animate-spin' : ''"
        :style="!refreshing ? { transform: `rotate(${Math.round(progress * 270)}deg)` } : undefined"
      />
      <span>{{ refreshing ? '正在刷新' : ready ? '松开刷新' : '下拉刷新' }}</span>
    </div>
  </div>
</template>
