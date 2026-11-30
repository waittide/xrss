<script setup lang="ts">
import { LuCircleDot, LuLayers, LuStar } from 'vue-icons-plus/lu'
import { useThemeStore } from '@/stores/theme'
import type { FlowFilter } from '../stores/client'

const theme = useThemeStore()

defineProps<{
  modelValue: FlowFilter
}>()

const emit = defineEmits<{
  'update:modelValue': [value: FlowFilter]
}>()

const items: { id: FlowFilter; label: string; icon: typeof LuStar }[] = [
  { id: 'starred', label: '星标', icon: LuStar },
  { id: 'unread', label: '未读', icon: LuCircleDot },
  { id: 'all', label: '全部', icon: LuLayers },
]
</script>

<template>
  <nav
    class="shrink-0 flex items-center justify-around bg-surface-container border-t border-outline-variant/35 px-3 pt-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] select-none"
    aria-label="Article filter"
  >
    <button
      v-for="item in items"
      :key="item.id"
      type="button"
      :title="item.label"
      :aria-label="item.label"
      class="flex flex-col items-center justify-center gap-1 flex-1 cursor-pointer group"
      :class="[
        modelValue === item.id ? 'text-on-surface' : 'text-on-surface-variant',
        theme.showNavLabels ? 'py-0.5' : 'py-1.5',
      ]"
      @click="emit('update:modelValue', item.id)"
    >
      <span
        class="inline-flex items-center justify-center w-16 h-8 rounded-corner-full transition-colors duration-150"
        :class="
          modelValue === item.id
            ? 'bg-secondary-container text-on-secondary-container'
            : 'group-hover:bg-on-surface/6'
        "
      >
        <component
          :is="item.icon"
          class="size-5"
          :class="item.id === 'starred' && modelValue === 'starred' ? 'fill-current' : ''"
        />
      </span>
      <span
        v-if="theme.showNavLabels"
        class="text-label-medium transition-colors"
        :class="modelValue === item.id ? 'font-semibold text-on-surface' : 'font-normal'"
      >
        {{ item.label }}
      </span>
    </button>
  </nav>
</template>
