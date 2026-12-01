<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  LuArrowLeft,
  LuArrowUpDown,
  LuClock,
  LuFolder,
  LuInbox,
  LuLogOut,
  LuMenu,
  LuMoon,
  LuPuzzle,
  LuRss,
  LuSettings,
  LuStar,
  LuSun,
  LuX,
} from 'vue-icons-plus/lu'
import { MdBadge, MdIconButton } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useRssStore } from '@/stores/rss'
import { useThemeStore } from '@/stores/theme'
import { loadServerFonts } from '@/theme/customFonts'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const rss = useRssStore()
const theme = useThemeStore()

const drawerOpen = ref(false)
const isContentScrolled = ref(false)

function onMainScrollCapture(ev: Event): void {
  const el = ev.target as HTMLElement | null
  if (!el || typeof el.scrollTop !== 'number') return
  isContentScrolled.value = el.scrollTop > 4
}

function onGlobalKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape' && drawerOpen.value) {
    drawerOpen.value = false
  }
}

onMounted(() => {
  void rss.loadCategoriesAndFeeds()
  void loadServerFonts()
  window.addEventListener('keydown', onGlobalKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onGlobalKeydown)
})

watch(
  () => route.fullPath,
  () => {
    drawerOpen.value = false
    isContentScrolled.value = false
  },
)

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

const mobileBottomItems = computed(() => [
  readingNavItems.value[0]!,
  manageNavItems.value[0]!,
  manageNavItems.value[4]!,
])

const SETTINGS_SECTION_LABEL_KEYS: Record<string, string> = {
  appearance: 'settings.tabAppearance',
  protocols: 'settings.tabProtocols',
  users: 'settings.tabUsers',
  overview: 'settings.tabOverview',
}

const activeSettingsSubpage = computed(() => {
  if (route.name !== 'settings') return null
  const raw = typeof route.query.section === 'string' ? route.query.section : ''
  const key = SETTINGS_SECTION_LABEL_KEYS[raw]
  if (!key) return null
  if (raw === 'users' && !auth.isAdmin) return null
  return { section: raw, label: t(key) }
})

const activeMobileTitle = computed(() => {
  if (activeSettingsSubpage.value) return activeSettingsSubpage.value.label
  const all = [...readingNavItems.value, ...manageNavItems.value]
  return all.find((x) => x.name === route.name)?.label || 'XRSS'
})

function backFromSettingsSubpage(): void {
  const nextQuery = { ...route.query }
  delete nextQuery.section
  void router.replace({ query: nextQuery })
}

function toggleQuickTheme(): void {
  theme.setMode(theme.isDark ? 'light' : 'dark')
}

async function handleLogout(): Promise<void> {
  drawerOpen.value = false
  await auth.logout()
  await router.replace({ name: 'login' })
}
</script>

<template>
  <div class="h-dvh overflow-hidden flex flex-col sm:flex-row bg-surface text-on-surface">
    <!-- MD3 Navigation Rail (Medium) & Navigation Drawer (Expanded) -->
    <aside
      class="hidden sm:flex flex-col items-center w-22 lg:w-60 shrink-0 bg-surface-container border-r border-outline-variant/40 py-4 px-2 lg:px-3 gap-2 select-none"
    >
      <RouterLink
        to="/unread"
        class="flex items-center gap-3 px-2 lg:px-3 py-2 mb-2 w-full justify-center lg:justify-start"
      >
        <img
          :src="theme.appIconSrc"
          alt="XRSS"
          class="size-10 rounded-corner-md shadow-elevation-1 shrink-0"
        />
        <div class="hidden lg:flex flex-col min-w-0">
          <span class="text-title-medium font-semibold text-on-surface leading-tight">XRSS</span>
          <span class="text-label-small text-on-surface-variant truncate">
            {{ auth.user?.display_name || auth.user?.username }}
          </span>
        </div>
      </RouterLink>

      <nav class="flex flex-col gap-1 w-full flex-1 overflow-y-auto">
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

      <div
        class="flex flex-col lg:flex-row items-center justify-between gap-2 w-full px-1 pt-2 border-t border-outline-variant/40"
      >
        <MdIconButton :title="t('settings.themeMode')" @click="toggleQuickTheme">
          <LuSun v-if="theme.isDark" class="size-5" />
          <LuMoon v-else class="size-5" />
        </MdIconButton>
        <MdIconButton :title="t('nav.logout')" @click="handleLogout">
          <LuLogOut class="size-5" />
        </MdIconButton>
      </div>
    </aside>

    <!-- Compact Mobile Top App Bar (MD3 unified surface, elevates on scroll) -->
    <header
      class="flex sm:hidden items-center justify-between px-2.5 pt-[env(safe-area-inset-top)] min-h-14 shrink-0 select-none transition-colors duration-150"
      :class="isContentScrolled ? 'bg-surface-container' : 'bg-surface'"
    >
      <div class="flex items-center gap-1 min-w-0">
        <MdIconButton
          v-if="activeSettingsSubpage"
          :title="t('common.back')"
          @click="backFromSettingsSubpage"
        >
          <LuArrowLeft class="size-5" />
        </MdIconButton>
        <MdIconButton v-else :title="t('nav.menu')" @click="drawerOpen = true">
          <LuMenu class="size-5" />
        </MdIconButton>
        <span class="text-title-large font-medium truncate ml-1">
          {{ activeMobileTitle }}
        </span>
      </div>
      <div class="flex items-center gap-0.5 shrink-0">
        <MdIconButton :title="t('settings.themeMode')" @click="toggleQuickTheme">
          <LuSun v-if="theme.isDark" class="size-5" />
          <LuMoon v-else class="size-5" />
        </MdIconButton>
      </div>
    </header>

    <!-- Main View Content -->
    <main
      class="flex-1 min-w-0 min-h-0 flex flex-col overflow-hidden"
      @scroll.capture="onMainScrollCapture"
    >
      <RouterView />
    </main>

    <!-- MD3 Bottom Navigation Bar (Compact Mobile, non-overlapping with safe-area support) -->
    <nav
      class="shrink-0 flex sm:hidden items-center justify-around bg-surface-container border-t border-outline-variant/40 px-1 pt-1.5 pb-[max(0.375rem,env(safe-area-inset-bottom))] select-none"
    >
      <RouterLink
        v-for="item in mobileBottomItems"
        :key="item.name"
        :to="item.to"
        :title="item.label"
        :aria-label="item.label"
        class="relative flex flex-col items-center justify-center gap-0.5 flex-1 min-w-0"
        :class="[
          route.name === item.name ? 'text-on-surface' : 'text-on-surface-variant',
          theme.showNavLabels ? 'py-0.5' : 'py-1.5',
        ]"
      >
        <span
          class="relative px-4 py-1 rounded-corner-full transition-colors"
          :class="
            route.name === item.name ? 'bg-secondary-container text-on-secondary-container' : ''
          "
        >
          <component :is="item.icon" class="size-5" />
          <MdBadge
            v-if="item.badge > 0"
            :count="item.badge"
            class="absolute -top-0.5 right-1.5"
          />
        </span>
        <span v-if="theme.showNavLabels" class="text-label-small truncate max-w-full px-0.5">{{ item.label }}</span>
      </RouterLink>

    </nav>

    <!-- MD3 Mobile Modal Navigation Drawer -->
    <Teleport to="body">
      <div
        v-if="drawerOpen"
        class="fixed inset-0 z-50 flex sm:hidden bg-scrim/50 backdrop-blur-[2px]"
        @click.self="drawerOpen = false"
      >
        <aside
          class="w-[min(82vw,300px)] h-full bg-surface-container-low text-on-surface shadow-elevation-3 rounded-r-corner-xl flex flex-col px-3 pt-[max(1rem,env(safe-area-inset-top))] pb-[max(1rem,env(safe-area-inset-bottom))] select-none"
        >
          <div class="flex items-center justify-between gap-2 px-2 pb-3 mb-2 border-b border-outline-variant/40">
            <div class="flex items-center gap-3 min-w-0">
              <img
                :src="theme.appIconSrc"
                alt="XRSS"
                class="size-9 rounded-corner-md shadow-elevation-1 shrink-0"
              />
              <div class="flex flex-col min-w-0">
                <span class="text-title-medium font-semibold leading-tight">XRSS</span>
                <span class="text-label-small text-on-surface-variant truncate">
                  {{ auth.user?.display_name || auth.user?.username }}
                </span>
              </div>
            </div>
            <MdIconButton :title="t('common.close')" @click="drawerOpen = false">
              <LuX class="size-5" />
            </MdIconButton>
          </div>

          <nav class="flex flex-col gap-1 flex-1 overflow-y-auto">
            <RouterLink
              v-for="item in readingNavItems"
              :key="item.name"
              :to="item.to"
              class="flex items-center gap-3 px-4 h-12 rounded-corner-full transition-colors"
              :class="
                route.name === item.name
                  ? 'bg-secondary-container text-on-secondary-container font-medium'
                  : 'text-on-surface-variant hover:bg-on-surface/6'
              "
            >
              <component :is="item.icon" class="size-5 shrink-0" />
              <span class="text-label-large truncate">{{ item.label }}</span>
              <span
                v-if="item.badge > 0"
                class="ml-auto min-w-6 h-5 px-1.5 inline-flex items-center justify-center rounded-corner-full bg-primary text-on-primary text-label-small"
              >
                {{ item.badge > 999 ? '999+' : item.badge }}
              </span>
            </RouterLink>

            <div class="my-2 mx-2 border-t border-outline-variant/60" role="separator" />

            <RouterLink
              v-for="item in manageNavItems"
              :key="item.name"
              :to="item.to"
              class="flex items-center gap-3 px-4 h-12 rounded-corner-full transition-colors"
              :class="
                route.name === item.name
                  ? 'bg-secondary-container text-on-secondary-container font-medium'
                  : 'text-on-surface-variant hover:bg-on-surface/6'
              "
            >
              <component :is="item.icon" class="size-5 shrink-0" />
              <span class="text-label-large truncate">{{ item.label }}</span>
            </RouterLink>
          </nav>

          <div class="flex items-center justify-between gap-2 pt-3 mt-2 border-t border-outline-variant/40 px-1">
            <MdIconButton :title="t('settings.themeMode')" @click="toggleQuickTheme">
              <LuSun v-if="theme.isDark" class="size-5" />
              <LuMoon v-else class="size-5" />
            </MdIconButton>
            <button
              type="button"
              class="inline-flex items-center gap-2 h-10 px-4 rounded-corner-full text-label-large text-error hover:bg-error/10 transition-colors cursor-pointer"
              @click="handleLogout"
            >
              <LuLogOut class="size-4.5" />
              <span>{{ t('nav.logout') }}</span>
            </button>
          </div>
        </aside>
      </div>
    </Teleport>
  </div>
</template>
