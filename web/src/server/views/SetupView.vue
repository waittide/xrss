<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { LuRss } from 'vue-icons-plus/lu'
import { MdButton, MdCard, MdTextField } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useSnackbarStore } from '@/stores/snackbar'

const { t } = useI18n()
const router = useRouter()
const auth = useAuthStore()
const snackbar = useSnackbarStore()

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
    await router.replace({ name: 'unread' })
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
  <div class="min-h-dvh flex items-center justify-center bg-surface p-4">
    <MdCard variant="elevated" padding="lg" class="w-full max-w-md flex flex-col gap-5">
      <div class="flex flex-col items-center text-center gap-2">
        <div
          class="size-14 rounded-corner-xl bg-primary text-on-primary flex items-center justify-center shadow-elevation-1"
        >
          <LuRss class="size-7" />
        </div>
        <h1 class="text-headline-small text-on-surface font-medium">{{ t('auth.setupTitle') }}</h1>
        <p class="text-body-medium text-on-surface-variant">{{ t('auth.setupSubtitle') }}</p>
      </div>

      <form class="flex flex-col gap-3.5" @submit.prevent="onSubmit">
        <MdTextField
          v-model="username"
          :label="t('auth.username')"
          autocomplete="username"
        />
        <MdTextField
          v-model="displayName"
          :label="t('auth.displayName')"
        />
        <MdTextField
          v-model="password"
          type="password"
          :label="t('auth.password')"
          autocomplete="new-password"
        />
        <MdTextField
          v-model="confirmPassword"
          type="password"
          :label="t('auth.confirmPassword')"
          autocomplete="new-password"
          :error="errorMsg"
        />
        <MdButton type="submit" size="lg" :loading="submitting" class="w-full mt-2">
          {{ t('auth.setupSubmit') }}
        </MdButton>
      </form>
    </MdCard>
  </div>
</template>
