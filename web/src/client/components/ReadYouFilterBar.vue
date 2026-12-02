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
  <footer class="filter-bar-wrap" aria-label="Article filter">
    <m3e-nav-bar mode="compact" class="filter-nav-bar">
      <m3e-nav-item
        v-for="item in items"
        :key="item.id"
        :title="item.label"
        :aria-label="item.label"
        :selected="modelValue === item.id"
        @click="emit('update:modelValue', item.id)"
      >
        <component
          :is="item.icon"
          slot="icon"
          class="bar-icon"
          :class="{ 'is-filled': item.id === 'starred' && modelValue === 'starred' }"
        />
        <template v-if="theme.showNavLabels">{{ item.label }}</template>
      </m3e-nav-item>
    </m3e-nav-bar>
  </footer>
</template>

<style scoped>
.filter-bar-wrap {
  flex-shrink: 0;
  background: var(--md-sys-color-surface-container);
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 35%, transparent);
  padding-bottom: var(--safe-area-bottom);
  user-select: none;
}

.filter-nav-bar {
  width: 100%;
  --m3e-nav-bar-container-color: transparent;
}

.bar-icon {
  width: 1.25rem;
  height: 1.25rem;
}

.bar-icon.is-filled {
  fill: currentColor;
}
</style>
