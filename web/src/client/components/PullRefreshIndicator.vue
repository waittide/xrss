<script setup lang="ts">
import { LuRefreshCw } from 'vue-icons-plus/lu'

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
      class="flex items-center gap-2 h-10 px-3 rounded-corner-full bg-surface-container-high text-primary shadow-elevation-2 border border-outline-variant/30 transition-transform duration-150"
      :style="{
        transform: refreshing
          ? 'translateY(12px) scale(1)'
          : `translateY(${Math.max(4, pullDistance - 24)}px) scale(${0.75 + progress * 0.25})`,
        opacity: refreshing ? 1 : Math.min(1, progress * 1.25),
      }"
    >
      <LuRefreshCw
        class="size-4.5 transition-transform"
        :class="refreshing ? 'animate-spin' : ''"
        :style="!refreshing ? { transform: `rotate(${Math.round(progress * 270)}deg)` } : undefined"
      />
      <span class="text-label-medium font-medium pr-0.5">
        {{ refreshing ? '正在刷新' : ready ? '松开刷新' : '下拉刷新' }}
      </span>
    </div>
  </div>
</template>
