<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  LuAlertTriangle,
  LuCheck,
  LuChevronDown,
  LuChevronRight,
  LuChevronUp,
  LuCode2,
  LuCopy,
  LuDownload,
  LuGlobe,
  LuPlay,
  LuPlus,
  LuPuzzle,
  LuRefreshCw,
  LuRss,
  LuSettings,
  LuStore,
  LuTrash2,
  LuUpload,
} from 'vue-icons-plus/lu'
import { apiRequest } from '@/api/http'
import {
  MdButton,
  MdCard,
  MdChip,
  MdDialog,
  MdEmptyState,
  MdIconButton,
  MdSearchBar,
  MdSelect,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useClientStore } from '@/client/stores/client'
import { useConfirmStore } from '@/stores/confirm'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'
import type {
  MarketCatalogDto,
  MarketPluginEntryDto,
  PluginFeedDataDto,
  PluginListResponseDto,
  PluginMarketsResponseDto,
  UserPluginDto,
} from '@/types/api'

const props = withDefaults(
  defineProps<{
    embedded?: boolean
  }>(),
  { embedded: false },
)

const { t } = useI18n()
const client = useClientStore()
const rss = useRssStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const activeTab = ref<'installed' | 'market'>('installed')
const loading = ref(false)
const plugins = ref<UserPluginDto[]>([])
const expandedPlugins = ref<Record<number, boolean>>({})

const allPluginsExpanded = computed(
  () => plugins.value.length > 0 && plugins.value.every((p) => Boolean(expandedPlugins.value[p.id])),
)

function isPluginExpanded(id: number): boolean {
  return Boolean(expandedPlugins.value[id])
}

function togglePluginRoutes(id: number): void {
  expandedPlugins.value[id] = !expandedPlugins.value[id]
}

function toggleAllPluginRoutes(): void {
  const next = !allPluginsExpanded.value
  const map: Record<number, boolean> = {}
  for (const p of plugins.value) map[p.id] = next
  expandedPlugins.value = map
}

// Editor dialog state
const editorOpen = ref(false)
const editingPlugin = ref<UserPluginDto | null>(null)
const editorCode = ref('')
const savingCode = ref(false)

// Settings dialog state
const settingsOpen = ref(false)
const settingsPlugin = ref<UserPluginDto | null>(null)
const settingsDraft = ref<Record<string, unknown>>({})
const savingSettings = ref(false)

// Test & Subscribe dialog state
const testOpen = ref(false)
const testPlugin = ref<UserPluginDto | null>(null)
const testRoutePath = ref('/')
const testing = ref(false)
const testResult = ref<PluginFeedDataDto | null>(null)
const subscribing = ref(false)
const subscribeCategoryId = ref('')

// Multi-market state
const marketRepos = ref<string[]>([])
const newMarketInput = ref('')
const showMarketsEditor = ref(false)
const savingMarkets = ref(false)
const marketLoading = ref(false)
const marketCatalog = ref<MarketCatalogDto | null>(null)
const selectedMarketUrl = ref<string>('all')
const marketSearch = ref('')
const installingKey = ref<string | null>(null)

const installedMap = computed(() => {
  const m = new Map<string, UserPluginDto>()
  for (const p of plugins.value) m.set(p.plugin_id, p)
  return m
})

const categoryOptions = computed(() =>
  rss.categories.map((c) => ({
    value: String(c.id),
    label: c.title,
  })),
)

const filteredMarketPlugins = computed<MarketPluginEntryDto[]>(() => {
  const list = marketCatalog.value?.plugins ?? []
  const q = marketSearch.value.trim().toLowerCase()
  return list.filter((p) => {
    if (selectedMarketUrl.value !== 'all' && p.market_url !== selectedMarketUrl.value) {
      return false
    }
    if (!q) return true
    return (
      p.name.toLowerCase().includes(q) ||
      p.id.toLowerCase().includes(q) ||
      p.group.toLowerCase().includes(q) ||
      p.market_name.toLowerCase().includes(q) ||
      p.description.toLowerCase().includes(q)
    )
  })
})

function pluginCardKey(entry: MarketPluginEntryDto): string {
  return `${entry.market_url}::${entry.id}::${entry.download_url}`
}

async function loadPlugins(): Promise<void> {
  loading.value = true
  try {
    const res = await apiRequest<PluginListResponseDto>('/api/v1/plugins')
    plugins.value = res.plugins
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    loading.value = false
  }
}

async function loadMarketReposAndCatalog(): Promise<void> {
  marketLoading.value = true
  try {
    const [reposRes, catalogRes] = await Promise.all([
      apiRequest<PluginMarketsResponseDto>('/api/v1/plugins/markets'),
      apiRequest<MarketCatalogDto>('/api/v1/plugins/market'),
    ])
    marketRepos.value = [...reposRes.repos]
    marketCatalog.value = catalogRes
    if (
      selectedMarketUrl.value !== 'all' &&
      !catalogRes.markets.some((m) => m.url === selectedMarketUrl.value)
    ) {
      selectedMarketUrl.value = 'all'
    }
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    marketLoading.value = false
  }
}

async function refreshMarketCatalog(): Promise<void> {
  marketLoading.value = true
  try {
    marketCatalog.value = await apiRequest<MarketCatalogDto>('/api/v1/plugins/market')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    marketLoading.value = false
  }
}

function addMarketUrl(): void {
  const raw = newMarketInput.value.trim()
  if (!raw) return
  if (!marketRepos.value.includes(raw)) {
    marketRepos.value.push(raw)
  }
  newMarketInput.value = ''
}

function removeMarketUrl(idx: number): void {
  marketRepos.value.splice(idx, 1)
}

async function saveMarketRepos(): Promise<void> {
  if (newMarketInput.value.trim()) {
    addMarketUrl()
  }
  savingMarkets.value = true
  try {
    const res = await apiRequest<PluginMarketsResponseDto>('/api/v1/plugins/markets', {
      method: 'PUT',
      body: { repos: marketRepos.value },
    })
    marketRepos.value = [...res.repos]
    snackbar.show(t('common.saved'))
    await refreshMarketCatalog()
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingMarkets.value = false
  }
}

onMounted(async () => {
  await Promise.all([loadPlugins(), rss.loadCategoriesAndFeeds()])
  if (!subscribeCategoryId.value && rss.categories.length) {
    subscribeCategoryId.value = String(rss.categories[0]!.id)
  }
})

function openNewPlugin(): void {
  editingPlugin.value = null
  editorCode.value = ''
  editorOpen.value = true
}

function openEditPlugin(p: UserPluginDto): void {
  editingPlugin.value = p
  editorCode.value = p.code
  editorOpen.value = true
}

async function onPluginFileSelected(e: Event): Promise<void> {
  const input = e.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  editorCode.value = await file.text()
  input.value = ''
}

async function handleSaveCode(): Promise<void> {
  if (!editorCode.value.trim()) return
  savingCode.value = true
  try {
    await apiRequest<UserPluginDto>('/api/v1/plugins', {
      method: 'POST',
      body: { code: editorCode.value },
    })
    editorOpen.value = false
    await loadPlugins()
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingCode.value = false
  }
}

async function handleToggleEnabled(p: UserPluginDto, enabled: boolean): Promise<void> {
  try {
    const updated = await apiRequest<UserPluginDto>(`/api/v1/plugins/${p.id}`, {
      method: 'PATCH',
      body: { enabled },
    })
    plugins.value = plugins.value.map((x) => (x.id === updated.id ? updated : x))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleDeletePlugin(p: UserPluginDto): Promise<void> {
  const ok = await confirm.ask({
    title: t('common.delete'),
    message: t('plugins.confirmDelete', { name: p.name }),
    confirmText: t('common.delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await apiRequest(`/api/v1/plugins/${p.id}`, { method: 'DELETE' })
    plugins.value = plugins.value.filter((x) => x.id !== p.id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

function openSettings(p: UserPluginDto): void {
  settingsPlugin.value = p
  const draft: Record<string, unknown> = {}
  for (const field of p.settings_schema) {
    draft[field.key] =
      p.settings_values[field.key] !== undefined ? p.settings_values[field.key] : field.default
  }
  settingsDraft.value = draft
  settingsOpen.value = true
}

async function handleSaveSettings(): Promise<void> {
  if (!settingsPlugin.value) return
  savingSettings.value = true
  try {
    const updated = await apiRequest<UserPluginDto>(`/api/v1/plugins/${settingsPlugin.value.id}`, {
      method: 'PATCH',
      body: { settings_values: settingsDraft.value },
    })
    plugins.value = plugins.value.map((x) => (x.id === updated.id ? updated : x))
    settingsOpen.value = false
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingSettings.value = false
  }
}

function normalizeExamplePath(pluginId: string, exampleOrPath: string): string {
  const trimmed = exampleOrPath.trim()
  if (!trimmed) return '/'
  const prefix = `/${pluginId}`
  if (trimmed.startsWith(`${prefix}/`)) return trimmed.slice(prefix.length)
  if (trimmed === prefix) return '/'
  return trimmed.startsWith('/') ? trimmed : `/${trimmed}`
}

function openTestDialog(p: UserPluginDto, presetPath?: string): void {
  testPlugin.value = p
  const first = p.routes[0]
  const raw = presetPath || first?.example || first?.path || '/'
  testRoutePath.value = normalizeExamplePath(p.plugin_id, raw)
  testResult.value = null
  if (!subscribeCategoryId.value && rss.categories.length) {
    subscribeCategoryId.value = String(rss.categories[0]!.id)
  }
  testOpen.value = true
}

async function runRouteTest(): Promise<void> {
  if (!testPlugin.value) return
  testing.value = true
  testResult.value = null
  try {
    const path = testRoutePath.value.startsWith('/')
      ? testRoutePath.value
      : `/${testRoutePath.value}`
    const data = await apiRequest<PluginFeedDataDto>(
      `/api/v1/plugins/${testPlugin.value.id}/test`,
      {
        method: 'POST',
        body: { route_path: path },
      },
    )
    testResult.value = data
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    testing.value = false
  }
}

function buildNativeFeedUrl(): string {
  if (!testPlugin.value) return ''
  const cleanPath = testRoutePath.value.replace(/^\/+/, '')
  return `xrss-plugin://${testPlugin.value.plugin_id}/${cleanPath}`
}

function buildExternalFeedUrl(): string {
  if (!testPlugin.value) return ''
  const cleanPath = testRoutePath.value.replace(/^\/+/, '')
  return `${window.location.origin}/hub/${testPlugin.value.plugin_id}/${cleanPath}`
}

async function handleSubscribeRoute(): Promise<void> {
  if (!testPlugin.value) return
  subscribing.value = true
  try {
    await rss.createFeed({
      feed_url: buildNativeFeedUrl(),
      category_id: subscribeCategoryId.value ? Number(subscribeCategoryId.value) : undefined,
    })
    void client.invalidateAccountCache()
    snackbar.show(t('plugins.subscribed'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    subscribing.value = false
  }
}

async function copyFeedUrl(): Promise<void> {
  const url = buildExternalFeedUrl()
  try {
    await navigator.clipboard.writeText(url)
    snackbar.show(t('settings.copied'))
  } catch {
    snackbar.show(url)
  }
}

async function installMarketPlugin(entry: MarketPluginEntryDto): Promise<void> {
  const key = pluginCardKey(entry)
  installingKey.value = key
  try {
    await apiRequest<UserPluginDto>('/api/v1/plugins/market/install', {
      method: 'POST',
      body: {
        download_url: entry.download_url,
        sha256: entry.sha256 || undefined,
      },
    })
    await loadPlugins()
    snackbar.show(`${entry.name} ${t('plugins.installed')}`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    installingKey.value = null
  }
}

function switchTab(next: 'installed' | 'market'): void {
  activeTab.value = next
  if (next === 'market' && !marketCatalog.value && !marketLoading.value) {
    void loadMarketReposAndCatalog()
  }
}
</script>

<template>
  <div :class="props.embedded ? '' : 'flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8'">
    <div :class="props.embedded ? 'flex flex-col gap-4' : 'w-full max-w-5xl mx-auto flex flex-col gap-5'">
      <!-- Header -->
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="min-w-0">
          <h1
            v-if="!props.embedded"
            class="hidden sm:block text-headline-medium font-medium text-on-surface"
          >
            {{ t('plugins.title') }}
          </h1>
          <p class="text-body-medium text-on-surface-variant" :class="props.embedded ? '' : 'sm:mt-1'">
            {{ t('plugins.subtitle') }}
          </p>
        </div>
        <MdButton @click="openNewPlugin">
          <LuUpload class="size-4" />
          <span>{{ t('plugins.addPlugin') }}</span>
        </MdButton>
      </div>

      <!-- Tabs -->
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="flex flex-wrap gap-2">
          <MdChip :selected="activeTab === 'installed'" @click="switchTab('installed')">
            <LuPuzzle class="size-4" />
            <span>{{ t('plugins.tabInstalled') }} ({{ plugins.length }})</span>
          </MdChip>
          <MdChip :selected="activeTab === 'market'" @click="switchTab('market')">
            <LuStore class="size-4" />
            <span>{{ t('plugins.tabMarket') }}</span>
          </MdChip>
        </div>

        <MdButton
          v-if="activeTab === 'installed' && plugins.length"
          size="sm"
          variant="tonal"
          @click="toggleAllPluginRoutes"
        >
          <span>{{ allPluginsExpanded ? t('common.collapseAll') : t('common.expandAll') }}</span>
        </MdButton>
      </div>

      <!-- Installed Tab -->
      <template v-if="activeTab === 'installed'">
        <MdEmptyState
          v-if="!loading && !plugins.length"
          :title="t('plugins.noPlugins')"
          :description="t('plugins.noPluginsHint')"
        >
          <template #icon><LuPuzzle class="size-6" /></template>
          <div class="flex flex-wrap justify-center gap-2">
            <MdButton variant="tonal" @click="switchTab('market')">
              <LuStore class="size-4" />
              <span>{{ t('plugins.tabMarket') }}</span>
            </MdButton>
            <MdButton @click="openNewPlugin">
              <LuUpload class="size-4" />
              <span>{{ t('plugins.addPlugin') }}</span>
            </MdButton>
          </div>
        </MdEmptyState>

        <div v-else class="flex flex-col gap-3.5">
          <MdCard
            v-for="p in plugins"
            :key="p.id"
            variant="filled"
            padding="md"
            class="flex flex-col gap-3"
          >
            <div class="flex flex-wrap items-start justify-between gap-3">
              <div
                class="flex items-start gap-2 min-w-0 flex-1 cursor-pointer"
                @click="togglePluginRoutes(p.id)"
              >
                <MdIconButton
                  class="-mt-0.5 shrink-0"
                  :title="isPluginExpanded(p.id) ? t('common.collapse') : t('common.expand')"
                  @click.stop="togglePluginRoutes(p.id)"
                >
                  <LuChevronDown v-if="isPluginExpanded(p.id)" class="size-4.5" />
                  <LuChevronRight v-else class="size-4.5" />
                </MdIconButton>

                <div class="min-w-0 flex-1">
                  <div class="flex flex-wrap items-center gap-2">
                    <h2 class="text-title-medium font-medium text-on-surface">{{ p.name }}</h2>
                    <span
                      class="px-2 py-0.5 rounded-corner-full bg-surface-container-highest text-label-small font-mono text-on-surface-variant"
                    >
                      {{ p.plugin_id }}
                    </span>
                    <span
                      class="px-2 py-0.5 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-small"
                    >
                      v{{ p.version }}
                    </span>
                    <span
                      v-if="p.group"
                      class="px-2 py-0.5 rounded-corner-full bg-tertiary-container text-on-tertiary-container text-label-small"
                    >
                      {{ p.group }}
                    </span>
                    <span
                      class="px-2 py-0.5 rounded-corner-full bg-surface-container-highest text-label-small text-on-surface-variant"
                    >
                      {{ t('plugins.routeCount', { count: p.routes.length }) }}
                    </span>
                  </div>
                  <p v-if="p.description" class="text-body-small text-on-surface-variant mt-1">
                    {{ p.description }}
                  </p>
                </div>
              </div>

              <div class="flex items-center gap-1 shrink-0">
                <MdSwitch
                  :model-value="p.enabled"
                  @update:model-value="(val) => handleToggleEnabled(p, val)"
                />
                <MdIconButton
                  v-if="p.settings_schema.length"
                  :title="t('plugins.settings')"
                  @click="openSettings(p)"
                >
                  <LuSettings class="size-4" />
                </MdIconButton>
                <MdIconButton :title="t('plugins.testRoute')" @click="openTestDialog(p)">
                  <LuPlay class="size-4 text-primary" />
                </MdIconButton>
                <MdIconButton :title="t('plugins.editPlugin')" @click="openEditPlugin(p)">
                  <LuCode2 class="size-4" />
                </MdIconButton>
                <MdIconButton :title="t('common.delete')" @click="handleDeletePlugin(p)">
                  <LuTrash2 class="size-4 text-error" />
                </MdIconButton>
              </div>
            </div>

            <!-- Routes list -->
            <div
              v-if="isPluginExpanded(p.id)"
              class="border-t border-outline-variant/40 pt-2.5 flex flex-col gap-2"
            >
              <div
                v-for="r in p.routes"
                :key="r.path"
                class="flex flex-col sm:flex-row sm:items-center justify-between gap-2 px-3 py-2 rounded-corner-md bg-surface-container-low/80"
              >
                <div class="min-w-0">
                  <div class="flex flex-wrap items-center gap-2">
                    <span class="text-label-large text-on-surface">{{ r.name }}</span>
                    <code class="text-label-small text-primary font-mono">
                      /{{ p.plugin_id }}{{ r.path }}
                    </code>
                  </div>
                  <div v-if="r.description" class="text-body-small text-on-surface-variant mt-0.5">
                    {{ r.description }}
                  </div>
                </div>
                <MdButton
                  size="sm"
                  variant="tonal"
                  class="shrink-0"
                  @click="openTestDialog(p, r.example || r.path)"
                >
                  <LuPlay class="size-3.5" />
                  <span>{{ t('plugins.testRoute') }}</span>
                </MdButton>
              </div>
            </div>
          </MdCard>
        </div>
      </template>

      <!-- Multi-Market Tab -->
      <template v-else>
        <!-- Market Subscriptions Manager -->
        <MdCard variant="filled" padding="md" class="flex flex-col gap-3">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <button
              type="button"
              class="inline-flex items-center gap-2 text-title-small font-medium text-on-surface hover:text-primary transition-colors cursor-pointer"
              @click="showMarketsEditor = !showMarketsEditor"
            >
              <LuGlobe class="size-4 text-primary" />
              <span>{{ t('plugins.marketReposTitle') }} ({{ marketRepos.length }})</span>
              <LuChevronUp v-if="showMarketsEditor" class="size-4 text-on-surface-variant" />
              <LuChevronDown v-else class="size-4 text-on-surface-variant" />
            </button>

            <MdButton
              size="sm"
              variant="tonal"
              :loading="marketLoading"
              @click="refreshMarketCatalog"
            >
              <LuRefreshCw class="size-3.5" />
              <span>{{ t('plugins.refreshMarkets') }}</span>
            </MdButton>
          </div>

          <div
            v-if="showMarketsEditor"
            class="flex flex-col gap-2.5 pt-2.5 border-t border-outline-variant/40"
          >
            <div v-if="marketRepos.length" class="flex flex-col gap-1.5">
              <div
                v-for="(repoUrl, idx) in marketRepos"
                :key="repoUrl"
                class="flex items-center justify-between gap-2 px-3 py-1.5 rounded-corner-md bg-surface-container-low"
              >
                <span class="text-body-small font-mono text-on-surface truncate flex-1">
                  {{ repoUrl }}
                </span>
                <MdIconButton :title="t('common.delete')" @click="removeMarketUrl(idx)">
                  <LuTrash2 class="size-4 text-error" />
                </MdIconButton>
              </div>
            </div>

            <div class="flex flex-col sm:flex-row sm:items-end gap-2">
              <MdTextField
                v-model="newMarketInput"
                :placeholder="t('plugins.marketUrlPlaceholder')"
                class="flex-1"
                @keyup.enter="addMarketUrl"
              />
              <div class="flex items-center gap-2 shrink-0">
                <MdButton variant="outlined" class="h-11" @click="addMarketUrl">
                  <LuPlus class="size-4" />
                  <span>{{ t('plugins.addMarket') }}</span>
                </MdButton>
                <MdButton :loading="savingMarkets" class="h-11" @click="saveMarketRepos">
                  <span>{{ t('plugins.saveMarkets') }}</span>
                </MdButton>
              </div>
            </div>
          </div>
        </MdCard>

        <!-- Market Fetch Errors (non-fatal) -->
        <div v-if="marketCatalog?.errors.length" class="flex flex-col gap-2">
          <div
            v-for="err in marketCatalog.errors"
            :key="err.market_url"
            class="flex items-start gap-2.5 px-4 py-3 rounded-corner-lg bg-error-container text-on-error-container text-body-small"
          >
            <LuAlertTriangle class="size-4 shrink-0 mt-0.5" />
            <div class="min-w-0">
              <div class="font-mono truncate">{{ err.market_url }}</div>
              <div>{{ err.error }}</div>
            </div>
          </div>
        </div>

        <!-- Search & Market Filter Chips -->
        <div class="flex flex-col sm:flex-row sm:items-center gap-3">
          <MdSearchBar
            v-model="marketSearch"
            class="flex-1 min-w-0"
            :placeholder="t('plugins.searchMarket')"
          />

          <div v-if="(marketCatalog?.markets.length ?? 0) > 1" class="flex flex-wrap gap-1.5">
            <MdChip
              :selected="selectedMarketUrl === 'all'"
              @click="selectedMarketUrl = 'all'"
            >
              {{ t('plugins.allMarkets') }} ({{ marketCatalog?.plugins.length ?? 0 }})
            </MdChip>
            <MdChip
              v-for="m in marketCatalog?.markets"
              :key="m.url"
              :selected="selectedMarketUrl === m.url"
              @click="selectedMarketUrl = m.url"
            >
              {{ m.name }} ({{ m.plugin_count }})
            </MdChip>
          </div>
        </div>

        <!-- Market Plugin Grid -->
        <MdEmptyState
          v-if="!marketLoading && !filteredMarketPlugins.length"
          :title="t('plugins.noMarketPlugins')"
          :description="t('plugins.noMarketPluginsHint')"
        >
          <template #icon><LuStore class="size-6" /></template>
        </MdEmptyState>

        <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
          <MdCard
            v-for="entry in filteredMarketPlugins"
            :key="pluginCardKey(entry)"
            variant="filled"
            padding="md"
            class="flex flex-col justify-between gap-3"
          >
            <div>
              <div class="flex flex-wrap items-center gap-2">
                <h3 class="text-title-medium text-on-surface font-medium">{{ entry.name }}</h3>
                <span
                  class="px-2 py-0.5 rounded-corner-full bg-surface-container-highest text-label-small font-mono text-on-surface-variant"
                >
                  v{{ entry.version }}
                </span>
                <span
                  v-if="entry.group"
                  class="px-2 py-0.5 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-small"
                >
                  {{ entry.group }}
                </span>
              </div>
              <p v-if="entry.description" class="text-body-small text-on-surface-variant mt-1.5">
                {{ entry.description }}
              </p>
              <div v-if="entry.routes?.length" class="flex flex-wrap gap-1.5 mt-2">
                <code
                  v-for="r in entry.routes"
                  :key="r.path"
                  class="px-2 py-0.5 rounded-corner-sm bg-surface-container-low text-label-small text-primary font-mono"
                >
                  {{ r.path }}
                </code>
              </div>
            </div>

            <div class="flex items-center justify-between gap-2 pt-2 border-t border-outline-variant/40">
              <span class="text-label-small text-on-surface-variant truncate">
                {{ entry.market_name }} · {{ entry.path }}
              </span>
              <MdButton
                size="sm"
                :variant="installedMap.has(entry.id) ? 'tonal' : 'filled'"
                :loading="installingKey === pluginCardKey(entry)"
                @click="installMarketPlugin(entry)"
              >
                <LuCheck
                  v-if="installedMap.get(entry.id)?.sha256 === entry.sha256"
                  class="size-3.5"
                />
                <LuDownload v-else class="size-3.5" />
                <span>
                  {{
                    installedMap.get(entry.id)?.sha256 === entry.sha256
                      ? t('plugins.installed')
                      : installedMap.has(entry.id)
                        ? t('plugins.update')
                        : t('plugins.install')
                  }}
                </span>
              </MdButton>
            </div>
          </MdCard>
        </div>
      </template>
    </div>

    <!-- Import / Edit JS Source Dialog -->
    <MdDialog
      :open="editorOpen"
      :title="editingPlugin ? t('plugins.editPlugin') : t('plugins.addPlugin')"
      max-width="max-w-3xl"
      @close="editorOpen = false"
    >
      <div class="flex flex-col gap-3">
        <label
          class="inline-flex items-center gap-2 h-9 px-3.5 rounded-corner-full border border-outline text-label-large text-primary hover:bg-primary/8 cursor-pointer self-start"
        >
          <LuUpload class="size-4" />
          <span>{{ t('plugins.uploadFile') }}</span>
          <input type="file" accept=".js,.mjs" class="hidden" @change="onPluginFileSelected" />
        </label>

        <MdTextField
          v-model="editorCode"
          :label="t('plugins.codeLabel')"
          multiline
          :rows="14"
          placeholder="export default definePlugin({ id: '...', name: '...', routes: [...] })"
        />
      </div>

      <template #actions>
        <MdButton variant="text" @click="editorOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="savingCode" :disabled="!editorCode.trim()" @click="handleSaveCode">
          {{ t('common.save') }}
        </MdButton>
      </template>
    </MdDialog>

    <!-- Plugin Settings Dialog -->
    <MdDialog
      :open="settingsOpen"
      :title="`${t('plugins.settings')} · ${settingsPlugin?.name || ''}`"
      @close="settingsOpen = false"
    >
      <div v-if="settingsPlugin" class="flex flex-col gap-4">
        <template v-for="field in settingsPlugin.settings_schema" :key="field.key">
          <MdSwitch
            v-if="field.type === 'switch'"
            :model-value="Boolean(settingsDraft[field.key])"
            :label="field.label"
            :description="field.description"
            @update:model-value="(v) => (settingsDraft[field.key] = v)"
          />
          <MdSelect
            v-else-if="field.type === 'select'"
            :model-value="String(settingsDraft[field.key] ?? '')"
            :label="field.label"
            :options="field.options"
            @update:model-value="(v) => (settingsDraft[field.key] = v)"
          />
          <MdTextField
            v-else
            :model-value="String(settingsDraft[field.key] ?? '')"
            :label="field.label"
            :type="field.type === 'password' ? 'password' : 'text'"
            :placeholder="field.description"
            @update:model-value="(v) => (settingsDraft[field.key] = v)"
          />
        </template>
      </div>

      <template #actions>
        <MdButton variant="text" @click="settingsOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="savingSettings" @click="handleSaveSettings">
          {{ t('common.save') }}
        </MdButton>
      </template>
    </MdDialog>

    <!-- Test Route & Subscribe Dialog -->
    <MdDialog
      :open="testOpen"
      :title="`${t('plugins.testRoute')} · ${testPlugin?.name || ''}`"
      max-width="max-w-2xl"
      @close="testOpen = false"
    >
      <div v-if="testPlugin" class="flex flex-col gap-4">
        <div class="flex flex-col sm:flex-row sm:items-end gap-2">
          <MdTextField
            v-model="testRoutePath"
            :label="t('plugins.routePath')"
            placeholder="/path/to/route"
            class="flex-1"
          />
          <MdButton :loading="testing" class="shrink-0 h-11 self-end sm:self-auto" @click="runRouteTest">
            <LuPlay class="size-4" />
            <span>{{ t('plugins.runTest') }}</span>
          </MdButton>
        </div>

        <div class="flex flex-col sm:flex-row sm:items-end gap-2 p-3 rounded-corner-lg bg-surface-container">
          <MdSelect
            v-if="categoryOptions.length"
            v-model="subscribeCategoryId"
            :label="t('feeds.category')"
            :options="categoryOptions"
            class="sm:w-48"
          />
          <div class="flex flex-wrap items-center gap-2 flex-1 justify-end">
            <MdButton variant="outlined" size="sm" @click="copyFeedUrl">
              <LuCopy class="size-3.5" />
              <span>{{ t('plugins.copyFeedUrl') }}</span>
            </MdButton>
            <MdButton size="sm" :loading="subscribing" @click="handleSubscribeRoute">
              <LuRss class="size-3.5" />
              <span>{{ t('plugins.subscribeNative') }}</span>
            </MdButton>
          </div>
        </div>

        <div
          v-if="testResult"
          class="flex flex-col gap-2 p-3.5 rounded-corner-lg bg-surface-container-low border border-outline-variant/40 max-h-80 overflow-y-auto"
        >
          <div class="text-title-small font-medium text-on-surface">
            {{ testResult.title }} ({{ testResult.items.length }})
          </div>
          <p v-if="testResult.description" class="text-body-small text-on-surface-variant">
            {{ testResult.description }}
          </p>
          <div class="flex flex-col gap-1.5 mt-1">
            <a
              v-for="(item, idx) in testResult.items.slice(0, 15)"
              :key="item.guid || item.link || idx"
              :href="item.link || undefined"
              target="_blank"
              rel="noopener noreferrer"
              class="block px-3 py-2 rounded-corner-md bg-surface-container hover:bg-surface-container-high transition-colors"
            >
              <div class="text-body-medium text-on-surface font-medium truncate">
                {{ item.title }}
              </div>
              <div class="text-label-small text-on-surface-variant truncate">
                {{ item.author ? `${item.author} · ` : '' }}{{ item.link }}
              </div>
            </a>
          </div>
        </div>
      </div>

      <template #actions>
        <MdButton variant="text" @click="testOpen = false">{{ t('common.close') }}</MdButton>
      </template>
    </MdDialog>
  </div>
</template>
