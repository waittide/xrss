<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCopy, LuKey, LuPlus, LuTrash2, LuUsers } from 'vue-icons-plus/lu'
import { apiRequest } from '@/api/http'
import AppearancePanel from '@/components/AppearancePanel.vue'
import {
  MdButton,
  MdCard,
  MdChip,
  MdDialog,
  MdEmptyState,
  MdIconButton,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import type { ApiKeyDto, SystemOverviewDto, UserDto } from '@/types/api'

const { t } = useI18n()
const auth = useAuthStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

type SettingsTab = 'appearance' | 'api_keys' | 'protocols' | 'users' | 'overview'
const activeTab = ref<SettingsTab>('appearance')

const apiKeys = ref<ApiKeyDto[]>([])
const newKeyDesc = ref('')
const creatingKey = ref(false)

const users = ref<UserDto[]>([])
const createUserOpen = ref(false)
const userForm = ref({ username: '', display_name: '', password: '', is_admin: false })
const savingUser = ref(false)

const overview = ref<SystemOverviewDto | null>(null)

const origin = computed(() => (typeof window !== 'undefined' ? window.location.origin : ''))

async function loadData(): Promise<void> {
  const tasks: Promise<void>[] = [
    apiRequest<ApiKeyDto[]>('/api/v1/api-keys').then((res) => {
      apiKeys.value = res
    }),
    apiRequest<SystemOverviewDto>('/api/v1/system/overview').then((res) => {
      overview.value = res
    }),
  ]
  if (auth.isAdmin) {
    tasks.push(
      apiRequest<UserDto[]>('/api/v1/users').then((res) => {
        users.value = res
      }),
    )
  }
  await Promise.allSettled(tasks)
}

onMounted(() => {
  void loadData()
})

async function handleCreateApiKey(): Promise<void> {
  if (!newKeyDesc.value.trim()) return
  creatingKey.value = true
  try {
    const key = await apiRequest<ApiKeyDto>('/api/v1/api-keys', {
      method: 'POST',
      body: { description: newKeyDesc.value.trim() },
    })
    apiKeys.value.unshift(key)
    newKeyDesc.value = ''
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    creatingKey.value = false
  }
}

async function handleDeleteApiKey(id: number): Promise<void> {
  try {
    await apiRequest(`/api/v1/api-keys/${id}`, { method: 'DELETE' })
    apiKeys.value = apiKeys.value.filter((k) => k.id !== id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleCreateUser(): Promise<void> {
  savingUser.value = true
  try {
    const created = await apiRequest<UserDto>('/api/v1/users', {
      method: 'POST',
      body: userForm.value,
    })
    users.value.push(created)
    createUserOpen.value = false
    userForm.value = { username: '', display_name: '', password: '', is_admin: false }
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingUser.value = false
  }
}

async function handleDeleteUser(u: UserDto): Promise<void> {
  const ok = await confirm.ask({
    title: t('common.delete'),
    message: `Delete user "${u.username}"?`,
    confirmText: t('common.delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await apiRequest(`/api/v1/users/${u.id}`, { method: 'DELETE' })
    users.value = users.value.filter((x) => x.id !== u.id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function copyText(text: string): Promise<void> {
  try {
    await navigator.clipboard.writeText(text)
    snackbar.show(t('settings.copied'))
  } catch {
    snackbar.show(text)
  }
}
</script>

<template>
  <div class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8">
    <div class="w-full max-w-5xl mx-auto flex flex-col gap-5">
      <h1 class="text-headline-medium font-medium text-on-surface">{{ t('settings.title') }}</h1>

      <!-- MD3 Filter Chip Tabs -->
      <div class="flex flex-wrap gap-2">
        <MdChip :selected="activeTab === 'appearance'" @click="activeTab = 'appearance'">
          {{ t('settings.tabAppearance') }}
        </MdChip>
        <MdChip :selected="activeTab === 'api_keys'" @click="activeTab = 'api_keys'">
          {{ t('settings.tabApiKeys') }}
        </MdChip>
        <MdChip :selected="activeTab === 'protocols'" @click="activeTab = 'protocols'">
          {{ t('settings.tabProtocols') }}
        </MdChip>
        <MdChip v-if="auth.isAdmin" :selected="activeTab === 'users'" @click="activeTab = 'users'">
          {{ t('settings.tabUsers') }}
        </MdChip>
        <MdChip :selected="activeTab === 'overview'" @click="activeTab = 'overview'">
          {{ t('settings.tabOverview') }}
        </MdChip>
      </div>

      <!-- Appearance Tab -->
      <AppearancePanel v-if="activeTab === 'appearance'" />

      <!-- API Keys Tab -->
      <div v-else-if="activeTab === 'api_keys'" class="flex flex-col gap-4">
        <MdCard variant="filled" padding="lg" class="flex flex-col gap-4">
          <p class="text-body-medium text-on-surface-variant">{{ t('settings.apiKeyDesc') }}</p>
          <div class="flex flex-col sm:flex-row sm:items-end gap-2">
            <MdTextField
              v-model="newKeyDesc"
              :label="t('settings.apiKeyLabel')"
              placeholder="ReadYou / Reeder / CLI"
              class="flex-1"
            />
            <MdButton :loading="creatingKey" class="shrink-0 h-11 self-end sm:self-auto" @click="handleCreateApiKey">
              <LuPlus class="size-4" />
              <span>{{ t('settings.createApiKey') }}</span>
            </MdButton>
          </div>
        </MdCard>

        <MdEmptyState v-if="!apiKeys.length" :title="t('settings.noApiKeys')">
          <template #icon><LuKey class="size-6" /></template>
        </MdEmptyState>

        <div v-else class="flex flex-col gap-2.5">
          <MdCard
            v-for="key in apiKeys"
            :key="key.id"
            variant="filled"
            padding="md"
            class="flex flex-col sm:flex-row sm:items-center justify-between gap-3"
          >
            <div class="min-w-0">
              <div class="text-title-small text-on-surface">{{ key.description }}</div>
              <code class="text-body-small text-primary break-all">{{ key.token }}</code>
            </div>
            <div class="flex items-center gap-1 shrink-0">
              <MdIconButton :title="t('settings.copy')" @click="copyText(key.token)">
                <LuCopy class="size-4" />
              </MdIconButton>
              <MdIconButton :title="t('common.delete')" @click="handleDeleteApiKey(key.id)">
                <LuTrash2 class="size-4 text-error" />
              </MdIconButton>
            </div>
          </MdCard>
        </div>
      </div>

      <!-- Open Protocols Tab -->
      <div v-else-if="activeTab === 'protocols'" class="flex flex-col gap-4">
        <p class="text-body-medium text-on-surface-variant">{{ t('settings.protocolsDesc') }}</p>

        <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
          <div class="flex items-center justify-between">
            <div>
              <h3 class="text-title-medium text-on-surface">Miniflux REST API v1</h3>
              <p class="text-body-small text-on-surface-variant">
                X-Auth-Token / HTTP Basic Auth · 兼容 ReadYou, Reeder, NetNewsWire, FeedMe
              </p>
            </div>
            <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
              Active
            </span>
          </div>
          <div class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-highest">
            <code class="text-body-small text-on-surface break-all">{{ origin }}/v1</code>
            <MdIconButton :title="t('settings.copy')" @click="copyText(`${origin}/v1`)">
              <LuCopy class="size-4" />
            </MdIconButton>
          </div>
        </MdCard>

        <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
          <div class="flex items-center justify-between">
            <div>
              <h3 class="text-title-medium text-on-surface">Fever API</h3>
              <p class="text-body-small text-on-surface-variant">
                MD5(username:password) · 兼容 ReadYou, Reeder, Unread, NetNewsWire
              </p>
            </div>
            <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
              Active
            </span>
          </div>
          <div class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-highest">
            <code class="text-body-small text-on-surface break-all">{{ origin }}/fever/</code>
            <MdIconButton :title="t('settings.copy')" @click="copyText(`${origin}/fever/`)">
              <LuCopy class="size-4" />
            </MdIconButton>
          </div>
          <div
            v-if="overview?.protocols.fever.api_key"
            class="flex items-center justify-between gap-2 px-3.5 py-2 rounded-corner-md bg-surface-container"
          >
            <span class="text-label-small text-on-surface-variant shrink-0">Fever API Key:</span>
            <code class="text-body-small text-primary break-all flex-1">{{ overview.protocols.fever.api_key }}</code>
            <MdIconButton
              :title="t('settings.copy')"
              @click="copyText(overview.protocols.fever.api_key!)"
            >
              <LuCopy class="size-4" />
            </MdIconButton>
          </div>
        </MdCard>

        <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
          <div class="flex items-center justify-between">
            <div>
              <h3 class="text-title-medium text-on-surface">Google Reader API</h3>
              <p class="text-body-small text-on-surface-variant">
                ClientLogin / GoogleLogin · 兼容 ReadYou (FreshRSS / GReader), Reeder, FeedMe
              </p>
            </div>
            <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
              Active
            </span>
          </div>
          <div class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-highest">
            <code class="text-body-small text-on-surface break-all">{{ origin }}/reader/api/0</code>
            <MdIconButton :title="t('settings.copy')" @click="copyText(`${origin}/reader/api/0`)">
              <LuCopy class="size-4" />
            </MdIconButton>
          </div>
        </MdCard>
      </div>

      <!-- Users Tab (Admin) -->
      <div v-else-if="activeTab === 'users' && auth.isAdmin" class="flex flex-col gap-4">
        <div class="flex items-center justify-between">
          <h2 class="text-title-large text-on-surface">{{ t('settings.usersTitle') }}</h2>
          <MdButton @click="createUserOpen = true">
            <LuPlus class="size-4" />
            <span>{{ t('settings.createUser') }}</span>
          </MdButton>
        </div>

        <div class="flex flex-col gap-2.5">
          <MdCard
            v-for="u in users"
            :key="u.id"
            variant="filled"
            padding="md"
            class="flex items-center justify-between gap-3"
          >
            <div class="flex items-center gap-3 min-w-0">
              <div class="size-10 rounded-corner-full bg-primary-container text-on-primary-container flex items-center justify-center shrink-0">
                <LuUsers class="size-5" />
              </div>
              <div class="min-w-0">
                <div class="text-title-small text-on-surface truncate">
                  {{ u.display_name }} <span class="text-on-surface-variant">(@{{ u.username }})</span>
                </div>
                <div class="flex items-center gap-2 text-label-small text-on-surface-variant">
                  <span>{{ u.is_admin ? t('settings.roleAdmin') : t('settings.roleUser') }}</span>
                  <span>· {{ u.is_active ? t('settings.statusActive') : t('settings.statusDisabled') }}</span>
                </div>
              </div>
            </div>
            <MdIconButton
              :disabled="u.id === auth.user?.id"
              :title="t('common.delete')"
              @click="handleDeleteUser(u)"
            >
              <LuTrash2 class="size-4 text-error" />
            </MdIconButton>
          </MdCard>
        </div>
      </div>

      <!-- System Overview Tab -->
      <div v-else-if="activeTab === 'overview' && overview" class="grid grid-cols-2 sm:grid-cols-3 gap-3.5">
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.version') }}</div>
          <div class="text-headline-small text-on-surface mt-1">v{{ overview.version }}</div>
        </MdCard>
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.pollingInterval') }}</div>
          <div class="text-headline-small text-on-surface mt-1">{{ Math.round(overview.polling_interval_secs / 60) }}m</div>
        </MdCard>
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.totalFeeds') }}</div>
          <div class="text-headline-small text-on-surface mt-1">{{ overview.feeds_count }}</div>
        </MdCard>
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.erroredFeeds') }}</div>
          <div class="text-headline-small mt-1" :class="overview.errored_feeds_count > 0 ? 'text-error' : 'text-on-surface'">
            {{ overview.errored_feeds_count }}
          </div>
        </MdCard>
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.unreadEntries') }}</div>
          <div class="text-headline-small text-primary mt-1">{{ overview.unread_entries_count }}</div>
        </MdCard>
        <MdCard variant="filled" padding="lg">
          <div class="text-label-medium text-on-surface-variant">{{ t('settings.readEntries') }}</div>
          <div class="text-headline-small text-on-surface mt-1">{{ overview.read_entries_count }}</div>
        </MdCard>
      </div>
    </div>

    <!-- Create User Dialog -->
    <MdDialog :open="createUserOpen" :title="t('settings.createUser')" @close="createUserOpen = false">
      <div class="flex flex-col gap-3.5">
        <MdTextField v-model="userForm.username" :label="t('auth.username')" />
        <MdTextField v-model="userForm.display_name" :label="t('auth.displayName')" />
        <MdTextField v-model="userForm.password" type="password" :label="t('auth.password')" />
        <MdSwitch v-model="userForm.is_admin" :label="t('settings.roleAdmin')" />
      </div>
      <template #actions>
        <MdButton variant="text" @click="createUserOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="savingUser" @click="handleCreateUser">{{ t('common.save') }}</MdButton>
      </template>
    </MdDialog>
  </div>
</template>
