<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { Button, Card, Field } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useSnackbarStore } from '@/stores/snackbar'
import { useThemeStore } from '@/stores/theme'

const { t } = useI18n()
const router = useRouter()
const auth = useAuthStore()
const snackbar = useSnackbarStore()
const theme = useThemeStore()

const username = ref('admin')
const displayName = ref('Administrator')
const password = ref('')
const confirmPassword = ref('')
const submitting = ref(false)
const errorMsg = ref('')

async function onSubmit(): Promise<void> {
  errorMsg.value = ''
  if (password.value.length < 6) {
    errorMsg.value = t('auth.passwordTooShort')
    return
  }
  if (password.value !== confirmPassword.value) {
    errorMsg.value = t('auth.passwordMismatch')
    return
  }
  submitting.value = true
  try {
    await auth.setup(username.value, password.value, displayName.value)
    await router.replace({ name: 'home' })
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    errorMsg.value = msg
    snackbar.show(msg, 'error')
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
          {{ t('auth.setupTitle') }}
        </h1>
        <p class="text-xs text-muted-foreground">{{ t('auth.setupSubtitle') }}</p>
      </div>

      <form class="flex flex-col gap-3.5" @submit.prevent="onSubmit">
        <Field
          v-model="username"
          :label="t('auth.username')"
          autocomplete="username"
        />
        <Field v-model="displayName" :label="t('auth.displayName')" />
        <Field
          v-model="password"
          type="password"
          :label="t('auth.password')"
          autocomplete="new-password"
        />
        <Field
          v-model="confirmPassword"
          type="password"
          :label="t('auth.confirmPassword')"
          autocomplete="new-password"
          :error="errorMsg"
        />
        <Button type="submit" class="w-full mt-1" :disabled="submitting">
          {{ submitting ? t('common.loading') : t('auth.setupSubmit') }}
        </Button>
      </form>
    </Card>
  </div>
</template>
