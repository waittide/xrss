<script setup lang="ts">
import { computed } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCheckCheck, LuCircleDot, LuPlus, LuSettings, LuStar } from 'vue-icons-plus/lu'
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
  <aside class="desktop-rail" aria-label="Primary navigation">
    <m3e-nav-rail mode="compact" class="rail-inner">
      <div class="rail-top-actions">
        <m3e-icon-button
          :title="t('nav.settings')"
          :aria-label="t('nav.settings')"
          :variant="settingsOpen ? 'tonal' : 'standard'"
          @click="emit('toggleSettings')"
        >
          <LuSettings class="rail-icon" />
        </m3e-icon-button>

        <m3e-fab
          v-if="client.activeAccount?.kind !== 'fever'"
          size="small"
          lowered
          variant="primary-container"
          :title="t('feeds.addFeed')"
          :aria-label="t('feeds.addFeed')"
          @click="emit('openSubscribe')"
        >
          <LuPlus class="rail-icon" />
        </m3e-fab>
      </div>

      <m3e-divider class="rail-divider" />

      <m3e-nav-item
        v-for="item in filterItems"
        :key="item.id"
        :title="item.label"
        :aria-label="item.label"
        :selected="!settingsOpen && client.filter === item.id"
        class="rail-nav-item"
        @click="emit('selectFilter', item.id)"
      >
        <span slot="icon" class="icon-wrap">
          <component
            :is="item.icon"
            class="rail-icon"
            :class="{ 'is-filled': item.id === 'starred' && !settingsOpen && client.filter === 'starred' }"
          />
          <m3e-badge v-if="item.badge > 0" size="large" class="rail-badge">
            {{ formatBadge(item.badge) }}
          </m3e-badge>
        </span>
        <template v-if="theme.showNavLabels">{{ item.label }}</template>
      </m3e-nav-item>
    </m3e-nav-rail>
  </aside>
</template>

<style scoped>
.desktop-rail {
  display: none;
  flex-shrink: 0;
  background: var(--md-sys-color-surface-container);
  border-right: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 28%, transparent);
  padding-top: var(--safe-area-top);
  padding-bottom: var(--safe-area-bottom);
  padding-left: var(--safe-area-left);
  user-select: none;
}

@media (min-width: 840px) {
  .desktop-rail {
    display: flex;
    flex-direction: column;
  }
}

.rail-inner {
  height: 100%;
  width: 5rem;
  --m3e-nav-rail-container-color: transparent;
  --m3e-nav-rail-compact-width: 5rem;
  --m3e-nav-rail-inline-padding: 0px;
  --m3e-nav-rail-top-space: 0.5rem;
}

.rail-top-actions {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  padding-top: 0.25rem;
  padding-bottom: 0.5rem;
}

.rail-divider {
  width: 2.5rem;
  align-self: center;
  margin-block: 0.25rem 0.5rem;
}

.rail-icon {
  width: 1.25rem;
  height: 1.25rem;
}

.rail-icon.is-filled {
  fill: currentColor;
}

.icon-wrap {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: center;
}

.rail-badge {
  position: absolute;
  top: -0.45rem;
  right: -0.75rem;
  --m3e-badge-container-color: var(--md-sys-color-primary);
  --m3e-badge-text-color: var(--md-sys-color-on-primary);
}
</style>
