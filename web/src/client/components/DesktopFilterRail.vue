<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCheckCheck, LuCircleDot, LuPlus, LuSettings, LuStar } from 'vue-icons-plus/lu'
import { Button, Separator } from '@/components/ui'
import { useThemeStore } from '@/stores/theme'
import { useClientStore, type FlowFilter } from '../stores/client'

defineProps<{
  settingsOpen?: boolean
}>()

const emit = defineEmits<{
  selectFilter: [filter: FlowFilter]
  openSubscribe: []
  toggleSettings: []
}>()

const { t } = useI18n()
const client = useClientStore()
const theme = useThemeStore()

const filterItems = computed(() => [
  {
    id: 'starred' as const,
    label: t('nav.starred'),
    icon: LuStar,
    badge: 0,
  },
  {
    id: 'unread' as const,
    label: t('nav.unread'),
    icon: LuCircleDot,
    badge: client.sidebar.total_unread,
  },
  {
    id: 'read' as const,
    label: t('nav.history'),
    icon: LuCheckCheck,
    badge: 0,
  },
])

function formatBadge(count: number): string {
  return count > 99 ? '99+' : String(count)
}
</script>

<template>
  <aside
    class="hidden md:flex w-[4.25rem] shrink-0 flex-col items-center border-r border-sidebar-border bg-sidebar pt-[calc(0.75rem+var(--safe-area-top))] pb-[calc(0.75rem+var(--safe-area-bottom))] pl-[var(--safe-area-left)] select-none"
    aria-label="Primary navigation"
  >
    <div class="flex flex-col items-center gap-2">
      <Button
        :variant="settingsOpen ? 'secondary' : 'ghost'"
        size="icon"
        :title="t('nav.settings')"
        :aria-label="t('nav.settings')"
        @click="emit('toggleSettings')"
      >
        <LuSettings class="size-[1.15rem]" />
      </Button>

      <Button
        v-if="client.activeAccount?.kind !== 'fever'"
        variant="default"
        size="icon"
        class="rounded-lg shadow-xs"
        :title="t('feeds.addFeed')"
        :aria-label="t('feeds.addFeed')"
        @click="emit('openSubscribe')"
      >
        <LuPlus class="size-[1.15rem]" />
      </Button>
    </div>

    <Separator class="my-3 w-8" />

    <nav class="flex w-full flex-col items-center gap-1 px-1.5">
      <button
        v-for="item in filterItems"
        :key="item.id"
        type="button"
        :title="item.label"
        :aria-label="item.label"
        :aria-current="!settingsOpen && client.filter === item.id ? 'page' : undefined"
        class="relative flex w-full flex-col items-center justify-center gap-1 rounded-lg py-2 transition-colors cursor-pointer"
        :class="
          !settingsOpen && client.filter === item.id
            ? 'bg-sidebar-accent text-primary font-medium'
            : 'text-muted-foreground hover:bg-sidebar-accent/70 hover:text-foreground'
        "
        @click="emit('selectFilter', item.id)"
      >
        <span class="relative inline-flex items-center justify-center">
          <component
            :is="item.icon"
            class="size-[1.15rem]"
            :class="item.id === 'starred' && !settingsOpen && client.filter === 'starred' ? 'fill-current' : ''"
          />
          <span
            v-if="item.badge > 0"
            class="absolute -right-3 -top-2 flex h-4 min-w-4 items-center justify-center rounded-full bg-primary px-1 text-[10px] font-semibold leading-none text-primary-foreground"
          >
            {{ formatBadge(item.badge) }}
          </span>
        </span>
        <span v-if="theme.showNavLabels" class="text-[11px] leading-none">
          {{ item.label }}
        </span>
      </button>
    </nav>
  </aside>
</template>
