<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCheckCheck, LuCircleDot, LuPlus, LuSettings, LuStar } from 'vue-icons-plus/lu'
import { MdBadge, MdIconButton } from '@/components/ui'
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
</script>

<template>
  <aside
    class="hidden md:flex flex-col items-center w-[calc(5rem+var(--safe-area-left))] shrink-0 bg-surface-container border-r border-outline-variant/25 pt-[calc(0.75rem+var(--safe-area-top))] pb-[calc(0.75rem+var(--safe-area-bottom))] pl-[calc(0.5rem+var(--safe-area-left))] pr-2 gap-1.5 select-none"
    aria-label="Primary navigation"
  >
    <!-- Top Actions: Settings & Add Subscription -->
    <div class="flex flex-col items-center gap-1 w-full pb-2 mb-1 border-b border-outline-variant/40">
      <MdIconButton
        :title="t('nav.settings')"
        :active="Boolean(settingsOpen)"
        @click="emit('toggleSettings')"
      >
        <LuSettings class="size-5" />
      </MdIconButton>
      <MdIconButton
        v-if="client.activeAccount?.kind !== 'fever'"
        :title="t('feeds.addFeed')"
        @click="emit('openSubscribe')"
      >
        <LuPlus class="size-5" />
      </MdIconButton>
    </div>

    <!-- Primary Filters: Starred / Unread / Read -->
    <nav class="flex flex-col items-center gap-2 w-full flex-1">
      <button
        v-for="item in filterItems"
        :key="item.id"
        type="button"
        :title="item.label"
        :aria-label="item.label"
        :aria-current="!settingsOpen && client.filter === item.id ? 'page' : undefined"
        class="flex flex-col items-center justify-center gap-1 w-full cursor-pointer group py-0.5"
        :class="
          !settingsOpen && client.filter === item.id
            ? 'text-on-surface'
            : 'text-on-surface-variant hover:text-on-surface'
        "
        @click="emit('selectFilter', item.id)"
      >
        <span
          class="relative inline-flex items-center justify-center w-14 h-8 rounded-corner-full transition-colors duration-150"
          :class="
            !settingsOpen && client.filter === item.id
              ? 'bg-secondary-container text-on-secondary-container'
              : 'group-hover:bg-on-surface/8'
          "
        >
          <component
            :is="item.icon"
            class="size-5"
            :class="item.id === 'starred' && !settingsOpen && client.filter === 'starred' ? 'fill-current' : ''"
          />
          <MdBadge
            v-if="item.badge > 0"
            :count="item.badge"
            tone="primary"
            class="absolute -top-1 right-0.5"
          />
        </span>
        <span
          v-if="theme.showNavLabels"
          class="text-label-small truncate max-w-full px-0.5"
          :class="!settingsOpen && client.filter === item.id ? 'font-semibold' : 'font-normal'"
        >
          {{ item.label }}
        </span>
      </button>
    </nav>
  </aside>
</template>
