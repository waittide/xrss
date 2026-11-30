import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { apiRequest, getStoredToken, setStoredToken } from '@/api/http'
import type { UserDto, UserPreferences } from '@/types/api'

interface AuthStatusResponse {
  needs_setup: boolean
  version: string
}

interface AuthSessionResponse {
  token: string
  user: UserDto
}

export const useAuthStore = defineStore('auth', () => {
  const user = ref<UserDto | null>(null)
  const needsSetup = ref(false)
  const initialized = ref(false)
  const serverVersion = ref('')

  const isAuthenticated = computed(() => user.value !== null)
  const isAdmin = computed(() => Boolean(user.value?.is_admin))

  async function bootstrap(): Promise<void> {
    if (initialized.value) return
    const status = await apiRequest<AuthStatusResponse>('/api/v1/auth/status')
    needsSetup.value = status.needs_setup
    serverVersion.value = status.version

    if (!status.needs_setup) {
      try {
        user.value = await apiRequest<UserDto>('/api/v1/auth/me')
      } catch {
        user.value = null
        if (getStoredToken()) {
          setStoredToken(null)
        }
      }
    }
    initialized.value = true
  }

  async function setup(username: string, password: string, displayName?: string): Promise<void> {
    const res = await apiRequest<AuthSessionResponse>('/api/v1/auth/setup', {
      method: 'POST',
      body: { username, password, display_name: displayName || undefined },
    })
    setStoredToken(res.token)
    user.value = res.user
    needsSetup.value = false
    initialized.value = true
  }

  async function login(username: string, password: string): Promise<void> {
    const res = await apiRequest<AuthSessionResponse>('/api/v1/auth/login', {
      method: 'POST',
      body: { username, password },
    })
    setStoredToken(res.token)
    user.value = res.user
    initialized.value = true
  }

  async function logout(): Promise<void> {
    try {
      await apiRequest<void>('/api/v1/auth/logout', { method: 'POST' })
    } catch {
      // ignore network errors on logout
    }
    setStoredToken(null)
    user.value = null
  }

  async function updateMe(patch: {
    display_name?: string
    password?: string
    preferences?: UserPreferences
  }): Promise<UserDto> {
    const updated = await apiRequest<UserDto>('/api/v1/auth/me', {
      method: 'PATCH',
      body: patch,
    })
    user.value = updated
    return updated
  }

  return {
    user,
    needsSetup,
    initialized,
    serverVersion,
    isAuthenticated,
    isAdmin,
    bootstrap,
    setup,
    login,
    logout,
    updateMe,
  }
})
