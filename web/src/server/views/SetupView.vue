<script setup lang="ts">
import { ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { MdTextField } from '@/components/ui'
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
  <div class="auth-stage">
    <m3e-card variant="elevated" class="auth-card">
      <div slot="content" class="card-body">
        <div class="brand-header">
          <img :src="theme.appIconSrc" alt="XRSS" class="brand-icon" />
          <h1 class="md-headline-small brand-title">{{ t('auth.setupTitle') }}</h1>
          <p class="md-body-medium brand-sub">{{ t('auth.setupSubtitle') }}</p>
        </div>

        <form class="auth-form" @submit.prevent="onSubmit">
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
          <m3e-button
            type="submit"
            variant="filled"
            size="small"
            :disabled="submitting"
            class="submit-btn"
          >
            {{ submitting ? t('common.loading') : t('auth.setupSubmit') }}
          </m3e-button>
        </form>
      </div>
    </m3e-card>
  </div>
</template>

<style scoped>
.auth-stage {
  min-height: 100dvh;
  display: flex;
  align-items: center;
  justify-content: center;
  background: var(--md-sys-color-surface);
  padding: 1rem;
}

.auth-card {
  width: 100%;
  max-width: 28rem;
}

.card-body {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  padding: 0.75rem;
}

.brand-header {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
  gap: 0.5rem;
}

.brand-icon {
  width: 3.5rem;
  height: 3.5rem;
  border-radius: var(--md-sys-shape-corner-large);
  box-shadow: var(--md-sys-elevation-1);
}

.brand-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
}

.brand-sub {
  color: var(--md-sys-color-on-surface-variant);
}

.auth-form {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.submit-btn {
  width: 100%;
  margin-top: 0.5rem;
  --m3e-button-small-container-height: 2.75rem;
}
</style>
