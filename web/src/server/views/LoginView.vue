<script setup lang="ts">
import { ref } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { LuRss } from 'vue-icons-plus/lu'
import { MdButton, MdCard, MdTextField } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()

const username = ref('')
const password = ref('')
const submitting = ref(false)
const errorMsg = ref('')

async function onSubmit(): Promise<void> {
  errorMsg.value = ''
  submitting.value = true
  try {
    await auth.login(username.value, password.value)
    const redirect = typeof route.query.redirect === 'string' ? route.query.redirect : '/unread'
    await router.replace(redirect)
  } catch (err) {
    errorMsg.value = err instanceof Error ? err.message : String(err)
  } finally {
    submitting.value = false
  }
}
</script>

<template>
  <div class="min-h-dvh flex items-center justify-center bg-surface p-4">
    <MdCard variant="elevated" padding="lg" class="w-full max-w-md flex flex-col gap-5">
      <div class="flex flex-col items-center text-center gap-2">
        <div
          class="size-14 rounded-corner-xl bg-primary text-on-primary flex items-center justify-center shadow-elevation-1"
        >
          <LuRss class="size-7" />
        </div>
        <h1 class="text-headline-small text-on-surface font-medium">{{ t('auth.loginTitle') }}</h1>
        <p class="text-body-medium text-on-surface-variant">{{ t('auth.loginSubtitle') }}</p>
      </div>

      <form class="flex flex-col gap-3.5" @submit.prevent="onSubmit">
        <MdTextField
          v-model="username"
          :label="t('auth.username')"
          autocomplete="username"
        />
        <MdTextField
          v-model="password"
          type="password"
          :label="t('auth.password')"
          autocomplete="current-password"
          :error="errorMsg"
        />
        <MdButton type="submit" size="lg" :loading="submitting" class="w-full mt-2">
          {{ t('auth.loginSubmit') }}
        </MdButton>
      </form>
    </MdCard>
  </div>
</template>
