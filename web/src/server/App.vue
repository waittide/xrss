<script setup lang="ts">
import { watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute } from 'vue-router'
import { useClientStore } from '@/client/stores/client'
import { MdConfirmHost, MdSnackbarHost } from '@/components/ui'
import { useThemeStore } from '@/stores/theme'

const { t, locale } = useI18n()
const route = useRoute()
const theme = useThemeStore()
const client = useClientStore()

watch(
  [() => route.name, () => client.filter, () => theme.showTitleSuffix, locale],
  () => {
    if (typeof document === 'undefined') return
    const appName = t('app.name')
    if (!theme.showTitleSuffix) {
      document.title = appName
      return
    }
    let key: string | undefined
    if (route.name === 'home') {
      key =
        client.filter === 'unread'
          ? 'nav.unread'
          : client.filter === 'starred'
            ? 'nav.starred'
            : client.filter === 'read'
              ? 'nav.history'
              : 'nav.all'
    } else if (route.name === 'settings') {
      key = 'nav.settings'
    } else if (route.name === 'login') {
      key = 'nav.login'
    } else if (route.name === 'setup') {
      key = 'nav.setup'
    }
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
