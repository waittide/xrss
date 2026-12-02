<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Card, Field } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useThemeStore } from '@/stores/theme'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const theme = useThemeStore()

const username = ref('')
const password = ref('')
const submitting = ref(false)
const errorMsg = ref('')

async function onSubmit(): Promise<void> {
  errorMsg.value = ''
  submitting.value = true
  try {
    await auth.login(username.value, password.value)
    const redirect = typeof route.query.redirect === 'string' ? route.query.redirect : '/'
    await router.replace(redirect)
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err)
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="flex min-h-dvh items-center justify-center bg-background p-4">
    <Card class="w-full max-w-sm p-6 sm:p-7">
      <div class="flex flex-col items-center text-center gap-2 mb-6">
        <img
          :src="theme.appIconSrc"
          alt="XRSS"
          class="size-12 rounded-xl border border-border shadow-xs"
        />
        <h1 class="text-xl font-semibold tracking-tight text-foreground mt-1">
          {{ t('auth.loginTitle') }}
        </h1>
        <p class="text-xs text-muted-foreground">{{ t('auth.loginSubtitle') }}</p>
      </div>

      <form class="flex flex-col gap-4" @submit.prevent="onSubmit">
        <Field
          v-model="username"
          :label="t('auth.username')"
          autocomplete="username"
        />
        <Field
          v-model="password"
          type="password"
          :label="t('auth.password')"
          autocomplete="current-password"
          :error="errorMsg"
        />
        <Button type="submit" class="w-full mt-1" :disabled="submitting">
          {{ submitting ? t('common.loading') : t('auth.loginSubmit') }}
        </Button>
      </form>
    </Card>
  </div>
</template>
