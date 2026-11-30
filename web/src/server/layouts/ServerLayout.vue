<script setup lang="ts">
import { computed, onMounted } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  LuArrowUpDown,
  LuClock,
  LuFolder,
  LuInbox,
  LuLogOut,
  LuMoon,
  LuPuzzle,
  LuRss,
  LuSettings,
  LuStar,
  LuSun,
} from 'vue-icons-plus/lu'
import { MdIconButton } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useRssStore } from '@/stores/rss'
import { useThemeStore } from '@/stores/theme'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const rss = useRssStore()
const theme = useThemeStore()

onMounted(() => {
  void rss.loadCategoriesAndFeeds()
})

const readingNavItems = computed(() => [
  { name: 'unread', to: '/unread', label: t('nav.unread'), icon: LuInbox, badge: rss.totalUnread },
  { name: 'starred', to: '/starred', label: t('nav.starred'), icon: LuStar, badge: 0 },
  { name: 'history', to: '/history', label: t('nav.history'), icon: LuClock, badge: 0 },
])

const manageNavItems = computed(() => [
  { name: 'feeds', to: '/feeds', label: t('nav.feeds'), icon: LuRss, badge: 0 },
  { name: 'categories', to: '/categories', label: t('nav.categories'), icon: LuFolder, badge: 0 },
  { name: 'plugins', to: '/plugins', label: t('nav.plugins'), icon: LuPuzzle, badge: 0 },
  { name: 'opml', to: '/opml', label: t('nav.opml'), icon: LuArrowUpDown, badge: 0 },
  { name: 'settings', to: '/settings', label: t('nav.settings'), icon: LuSettings, badge: 0 },
])

const navItems = computed(() => [...readingNavItems.value, ...manageNavItems.value])

const mobileNavItems = computed(() => navItems.value.slice(0, 5))

function toggleQuickTheme(): void {
  theme.setMode(theme.isDark ? 'light' : 'dark')
}

async function handleLogout(): Promise<void> {
  await auth.logout()
  await router.replace({ name: 'login' })
}
</script>

<template>
  <div class="min-h-dvh flex flex-col sm:flex-row bg-surface text-on-surface">
    <!-- MD3 Navigation Rail (Medium & Expanded) -->
    <aside
      class="hidden sm:flex flex-col items-center w-22 lg:w-60 shrink-0 bg-surface-container border-r border-outline-variant/40 py-4 px-2 lg:px-3 gap-2 select-none"
    >
      <RouterLink
        to="/unread"
        class="flex items-center gap-3 px-2 lg:px-3 py-2 mb-2 w-full justify-center lg:justify-start"
      >
        <div
          class="size-10 rounded-corner-lg bg-primary text-on-primary flex items-center justify-center shadow-elevation-1 shrink-0"
        >
          <LuRss class="size-5" />
        </div>
        <div class="hidden lg:flex flex-col min-w-0">
          <span class="text-title-medium font-semibold text-on-surface leading-tight">XRSS</span>
          <span class="text-label-small text-on-surface-variant truncate">
            {{ auth.user?.display_name || auth.user?.username }}
          </span>
        </div>
      </RouterLink>

      <nav class="flex flex-col gap-1 w-full flex-1">
        <RouterLink
          v-for="item in readingNavItems"
          :key="item.name"
          :to="item.to"
          class="group flex flex-col lg:flex-row items-center gap-1 lg:gap-3 px-2 lg:px-4 py-2 lg:h-12 rounded-corner-full transition-colors duration-150"
          :class="
            route.name === item.name
              ? 'bg-secondary-container text-on-secondary-container font-medium'
              : 'text-on-surface-variant hover:bg-on-surface/6'
          "
        >
          <component :is="item.icon" class="size-5 shrink-0" />
          <span class="text-label-small lg:text-label-large truncate">{{ item.label }}</span>
          <span
            v-if="item.badge > 0"
            class="hidden lg:inline-flex ml-auto min-w-6 h-5 px-1.5 items-center justify-center rounded-corner-full bg-primary text-on-primary text-label-small"
          >
            {{ item.badge > 999 ? '999+' : item.badge }}
          </span>
        </RouterLink>

        <div class="my-2 mx-2 border-t border-outline-variant/60" role="separator" />

        <RouterLink
          v-for="item in manageNavItems"
          :key="item.name"
          :to="item.to"
          class="group flex flex-col lg:flex-row items-center gap-1 lg:gap-3 px-2 lg:px-4 py-2 lg:h-12 rounded-corner-full transition-colors duration-150"
          :class="
            route.name === item.name
              ? 'bg-secondary-container text-on-secondary-container font-medium'
              : 'text-on-surface-variant hover:bg-on-surface/6'
          "
        >
          <component :is="item.icon" class="size-5 shrink-0" />
          <span class="text-label-small lg:text-label-large truncate">{{ item.label }}</span>
        </RouterLink>
      </nav>

      <div class="flex flex-col lg:flex-row items-center justify-between gap-2 w-full px-1 pt-2 border-t border-outline-variant/40">
        <MdIconButton :title="t('settings.themeMode')" @click="toggleQuickTheme">
          <LuSun v-if="theme.isDark" class="size-5" />
          <LuMoon v-else class="size-5" />
        </MdIconButton>
        <MdIconButton :title="t('nav.logout')" @click="handleLogout">
          <LuLogOut class="size-5" />
        </MdIconButton>
      </div>
    </aside>

    <!-- Compact Top App Bar -->
    <header
      class="flex sm:hidden items-center justify-between h-14 px-4 bg-surface-container border-b border-outline-variant/40 shrink-0"
    >
      <div class="flex items-center gap-2.5">
        <div class="size-8 rounded-corner-md bg-primary text-on-primary flex items-center justify-center">
          <LuRss class="size-4" />
        </div>
        <span class="text-title-medium font-semibold">XRSS</span>
      </div>
      <div class="flex items-center gap-1">
        <MdIconButton :title="t('settings.themeMode')" @click="toggleQuickTheme">
          <LuSun v-if="theme.isDark" class="size-5" />
          <LuMoon v-else class="size-5" />
        </MdIconButton>
        <MdIconButton :title="t('nav.settings')" @click="router.push('/settings')">
          <LuSettings class="size-5" />
        </MdIconButton>
      </div>
    </header>

    <!-- Main View Content -->
    <main class="flex-1 min-w-0 flex flex-col overflow-hidden pb-16 sm:pb-0">
      <RouterView />
    </main>

    <!-- MD3 Bottom Navigation Bar (Compact) -->
    <nav
      class="fixed bottom-0 inset-x-0 z-30 flex sm:hidden items-center justify-around h-16 bg-surface-container border-t border-outline-variant/40 px-1"
    >
      <RouterLink
        v-for="item in mobileNavItems"
        :key="item.name"
        :to="item.to"
        class="flex flex-col items-center justify-center gap-0.5 flex-1 py-1"
        :class="route.name === item.name ? 'text-on-surface' : 'text-on-surface-variant'"
      >
        <span
          class="px-4 py-1 rounded-corner-full transition-colors"
          :class="route.name === item.name ? 'bg-secondary-container text-on-secondary-container' : ''"
        >
          <component :is="item.icon" class="size-5" />
        </span>
        <span class="text-label-small">{{ item.label }}</span>
      </RouterLink>
    </nav>
  </div>
</template>
