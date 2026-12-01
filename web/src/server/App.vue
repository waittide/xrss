<script setup lang="ts">
import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { useThemeStore } from '@/stores/theme'
import { MdConfirmHost, MdSnackbarHost } from '@/components/ui'

const { t, locale } = useI18n()
const route = useRoute()
const theme = useThemeStore()

const ROUTE_TITLE_KEYS: Record<string, string> = {
  unread: 'nav.unread',
  starred: 'nav.starred',
  history: 'nav.history',
  feeds: 'nav.feeds',
  categories: 'nav.categories',
  plugins: 'nav.plugins',
  opml: 'nav.opml',
  settings: 'nav.settings',
  login: 'nav.login',
  setup: 'nav.setup',
}

watch(
  [() => route.name, () => theme.showTitleSuffix, locale],
  () => {
    if (typeof document === 'undefined') return
    const appName = t('app.name')
    if (!theme.showTitleSuffix) {
      document.title = appName
      return
    }
    const key = typeof route.name === 'string' ? ROUTE_TITLE_KEYS[route.name] : undefined
    document.title = key ? `${appName} - ${t(key)}` : appName
  },
  { immediate: true },
)
</script>

<template>
  <RouterView />
  <MdSnackbarHost />
  <MdConfirmHost />
</template>
