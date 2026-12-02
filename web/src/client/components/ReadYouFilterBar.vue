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
  <footer
    class="shrink-0 border-t border-border bg-background/95 backdrop-blur-sm pb-[var(--safe-area-bottom)] select-none"
    aria-label="Article filter"
  >
    <nav class="grid grid-cols-3 h-14 px-2">
      <button
        v-for="item in items"
        :key="item.id"
        type="button"
        :title="item.label"
        :aria-label="item.label"
        :aria-current="modelValue === item.id ? 'page' : undefined"
        class="flex flex-col items-center justify-center gap-0.5 rounded-md transition-colors cursor-pointer"
        :class="
          modelValue === item.id
            ? 'text-primary'
            : 'text-muted-foreground hover:text-foreground'
        "
        @click="emit('update:modelValue', item.id)"
      >
        <span
          class="flex h-7 w-12 items-center justify-center rounded-full transition-colors"
          :class="modelValue === item.id ? 'bg-primary/12' : ''"
        >
          <component
            :is="item.icon"
            class="size-[1.15rem]"
            :class="item.id === 'starred' && modelValue === 'starred' ? 'fill-current' : ''"
          />
        </span>
        <span v-if="theme.showNavLabels" class="text-[11px] font-medium leading-none">
          {{ item.label }}
        </span>
      </button>
    </nav>
  </footer>
</template>
