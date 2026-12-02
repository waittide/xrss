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
  LuSearch,
  LuSettings,
  LuStore,
  LuTrash2,
  LuUpload,
  LuX,
} from 'vue-icons-plus/lu'
import { apiRequest } from '@/api/http'
import { MdEmptyState, MdSelect, MdTextField } from '@/components/ui'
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
const pluginFileInputRef = ref<HTMLInputElement | null>(null)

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

const editorOpen = ref(false)
const editingPlugin = ref<UserPluginDto | null>(null)
const editorCode = ref('')
const savingCode = ref(false)

const settingsOpen = ref(false)
const settingsPlugin = ref<UserPluginDto | null>(null)
const settingsDraft = ref<Record<string, unknown>>({})
const savingSettings = ref(false)

const testOpen = ref(false)
const testPlugin = ref<UserPluginDto | null>(null)
const testRoutePath = ref('/')
const testing = ref(false)
const testResult = ref<PluginFeedDataDto | null>(null)
const subscribing = ref(false)
const subscribeCategoryId = ref('')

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

function readChecked(ev: Event): boolean {
  return Boolean((ev.target as { checked?: boolean }).checked)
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

function onMarketSearchInput(ev: Event): void {
  marketSearch.value = (ev.target as HTMLInputElement).value
}
</script>

<template>
  <div :class="props.embedded ? 'plugins-embedded' : 'plugins-page'">
    <div :class="props.embedded ? 'plugins-stack' : 'plugins-container'">
      <!-- Header -->
      <div class="plugins-header">
        <div class="min-w-0">
          <h1 v-if="!props.embedded" class="md-headline-medium page-title">
            {{ t('plugins.title') }}
          </h1>
          <p class="md-body-medium page-sub">{{ t('plugins.subtitle') }}</p>
        </div>
        <m3e-button variant="filled" size="small" @click="openNewPlugin">
          <LuUpload slot="icon" class="icon-sm" />
          {{ t('plugins.addPlugin') }}
        </m3e-button>
      </div>

      <!-- Tabs Bar -->
      <div class="tabs-bar">
        <m3e-chip-set>
          <m3e-filter-chip :selected="activeTab === 'installed'" @click="switchTab('installed')">
            <LuPuzzle slot="icon" class="icon-sm" />
            {{ t('plugins.tabInstalled') }} ({{ plugins.length }})
          </m3e-filter-chip>
          <m3e-filter-chip :selected="activeTab === 'market'" @click="switchTab('market')">
            <LuStore slot="icon" class="icon-sm" />
            {{ t('plugins.tabMarket') }}
          </m3e-filter-chip>
        </m3e-chip-set>

        <m3e-button
          v-if="activeTab === 'installed' && plugins.length"
          variant="tonal"
          size="small"
          @click="toggleAllPluginRoutes"
        >
          {{ allPluginsExpanded ? t('common.collapseAll') : t('common.expandAll') }}
        </m3e-button>
      </div>

      <!-- Installed Plugins Tab -->
      <template v-if="activeTab === 'installed'">
        <MdEmptyState
          v-if="!loading && !plugins.length"
          :title="t('plugins.noPlugins')"
          :description="t('plugins.noPluginsHint')"
        >
          <template #icon><LuPuzzle class="icon-lg" /></template>
          <template #action>
            <div class="empty-actions">
              <m3e-button variant="tonal" @click="switchTab('market')">
                <LuStore slot="icon" class="icon-sm" />
                {{ t('plugins.tabMarket') }}
              </m3e-button>
              <m3e-button variant="filled" @click="openNewPlugin">
                <LuUpload slot="icon" class="icon-sm" />
                {{ t('plugins.addPlugin') }}
              </m3e-button>
            </div>
          </template>
        </MdEmptyState>

        <div v-else class="installed-list">
          <m3e-card v-for="p in plugins" :key="p.id" variant="filled" class="plugin-card">
            <div slot="content" class="card-stack">
              <div class="plugin-top">
                <div class="plugin-head-click" @click="togglePluginRoutes(p.id)">
                  <m3e-icon-button
                    size="small"
                    :title="isPluginExpanded(p.id) ? t('common.collapse') : t('common.expand')"
                    :aria-label="isPluginExpanded(p.id) ? t('common.collapse') : t('common.expand')"
                    @click.stop="togglePluginRoutes(p.id)"
                  >
                    <LuChevronDown v-if="isPluginExpanded(p.id)" class="icon-sm" />
                    <LuChevronRight v-else class="icon-sm" />
                  </m3e-icon-button>

                  <div class="min-w-0 flex-1">
                    <div class="badge-row">
                      <h2 class="md-title-medium plugin-name">{{ p.name }}</h2>
                      <span class="pill pill-mono md-label-small">{{ p.plugin_id }}</span>
                      <span class="pill pill-secondary md-label-small">v{{ p.version }}</span>
                      <span v-if="p.group" class="pill pill-tertiary md-label-small">
                        {{ p.group }}
                      </span>
                      <span class="pill pill-neutral md-label-small">
                        {{ t('plugins.routeCount', { count: p.routes.length }) }}
                      </span>
                    </div>
                    <p v-if="p.description" class="md-body-small plugin-desc">
                      {{ p.description }}
                    </p>
                  </div>
                </div>

                <div class="plugin-actions">
                  <m3e-switch
                    icons="selected"
                    :checked="p.enabled"
                    @change="(e: Event) => handleToggleEnabled(p, readChecked(e))"
                  />
                  <div class="plugin-action-btns">
                    <m3e-icon-button
                      v-if="p.settings_schema.length"
                      size="small"
                      :title="t('plugins.settings')"
                      :aria-label="t('plugins.settings')"
                      @click="openSettings(p)"
                    >
                      <LuSettings class="icon-sm" />
                    </m3e-icon-button>
                    <m3e-icon-button
                      size="small"
                      :title="t('plugins.testRoute')"
                      :aria-label="t('plugins.testRoute')"
                      @click="openTestDialog(p)"
                    >
                      <LuPlay class="icon-sm is-primary" />
                    </m3e-icon-button>
                    <m3e-icon-button
                      size="small"
                      :title="t('plugins.editPlugin')"
                      :aria-label="t('plugins.editPlugin')"
                      @click="openEditPlugin(p)"
                    >
                      <LuCode2 class="icon-sm" />
                    </m3e-icon-button>
                    <m3e-icon-button
                      size="small"
                      :title="t('common.delete')"
                      :aria-label="t('common.delete')"
                      @click="handleDeletePlugin(p)"
                    >
                      <LuTrash2 class="icon-sm is-danger" />
                    </m3e-icon-button>
                  </div>
                </div>
              </div>

              <!-- Routes List -->
              <template v-if="isPluginExpanded(p.id)">
                <m3e-divider />
                <div class="routes-list">
                  <div v-for="r in p.routes" :key="r.path" class="route-row">
                    <div class="min-w-0">
                      <div class="badge-row">
                        <span class="md-label-large route-name">{{ r.name }}</span>
                        <code class="route-path md-label-small">/{{ p.plugin_id }}{{ r.path }}</code>
                      </div>
                      <div v-if="r.description" class="md-body-small route-desc">
                        {{ r.description }}
                      </div>
                    </div>
                    <m3e-button
                      variant="tonal"
                      size="extra-small"
                      class="shrink-btn"
                      @click="openTestDialog(p, r.example || r.path)"
                    >
                      <LuPlay slot="icon" class="icon-xs" />
                      {{ t('plugins.testRoute') }}
                    </m3e-button>
                  </div>
                </div>
              </template>
            </div>
          </m3e-card>
        </div>
      </template>

      <!-- Multi-Market Tab -->
      <template v-else>
        <m3e-card variant="filled" class="plugin-card">
          <div slot="content" class="card-stack">
            <div class="market-head">
              <button
                type="button"
                class="market-toggle-btn md-title-small"
                @click="showMarketsEditor = !showMarketsEditor"
              >
                <LuGlobe class="icon-sm is-primary" />
                <span>{{ t('plugins.marketReposTitle') }} ({{ marketRepos.length }})</span>
                <LuChevronUp v-if="showMarketsEditor" class="icon-sm muted-icon" />
                <LuChevronDown v-else class="icon-sm muted-icon" />
              </button>

              <m3e-button
                variant="tonal"
                size="small"
                :disabled="marketLoading"
                @click="refreshMarketCatalog"
              >
                <LuRefreshCw slot="icon" class="icon-xs" :class="{ 'is-spinning': marketLoading }" />
                {{ t('plugins.refreshMarkets') }}
              </m3e-button>
            </div>

            <template v-if="showMarketsEditor">
              <m3e-divider />
              <div class="markets-editor">
                <div v-if="marketRepos.length" class="repo-list">
                  <div v-for="(repoUrl, idx) in marketRepos" :key="repoUrl" class="repo-row">
                    <span class="repo-url md-body-small">{{ repoUrl }}</span>
                    <m3e-icon-button
                      size="small"
                      :title="t('common.delete')"
                      :aria-label="t('common.delete')"
                      @click="removeMarketUrl(idx)"
                    >
                      <LuTrash2 class="icon-sm is-danger" />
                    </m3e-icon-button>
                  </div>
                </div>

                <div class="add-repo-row">
                  <MdTextField
                    v-model="newMarketInput"
                    :placeholder="t('plugins.marketUrlPlaceholder')"
                    class="flex-1"
                    @keyup.enter="addMarketUrl"
                  />
                  <div class="repo-btns">
                    <m3e-button variant="outlined" size="small" @click="addMarketUrl">
                      <LuPlus slot="icon" class="icon-sm" />
                      {{ t('plugins.addMarket') }}
                    </m3e-button>
                    <m3e-button
                      variant="filled"
                      size="small"
                      :disabled="savingMarkets"
                      @click="saveMarketRepos"
                    >
                      {{ t('plugins.saveMarkets') }}
                    </m3e-button>
                  </div>
                </div>
              </div>
            </template>
          </div>
        </m3e-card>

        <!-- Non-fatal market fetch errors -->
        <div v-if="marketCatalog?.errors.length" class="errors-stack">
          <div v-for="err in marketCatalog.errors" :key="err.market_url" class="error-banner md-body-small">
            <LuAlertTriangle class="icon-sm shrink-0" />
            <div class="min-w-0">
              <div class="mono truncate">{{ err.market_url }}</div>
              <div>{{ err.error }}</div>
            </div>
          </div>
        </div>

        <!-- Market Search & Filter -->
        <div class="market-toolbar">
          <m3e-search-bar
            class="market-search"
            clearable
            clear-label="清除搜索"
            @clear="marketSearch = ''"
          >
            <LuSearch slot="leading" class="icon-sm muted-icon" aria-hidden="true" />
            <input
              slot="input"
              type="search"
              :value="marketSearch"
              :placeholder="t('plugins.searchMarket')"
              :aria-label="t('plugins.searchMarket')"
              @input="onMarketSearchInput"
            />
            <LuX slot="clear-icon" class="icon-sm muted-icon" aria-hidden="true" />
          </m3e-search-bar>

          <m3e-chip-set v-if="(marketCatalog?.markets.length ?? 0) > 1">
            <m3e-filter-chip
              :selected="selectedMarketUrl === 'all'"
              @click="selectedMarketUrl = 'all'"
            >
              {{ t('plugins.allMarkets') }} ({{ marketCatalog?.plugins.length ?? 0 }})
            </m3e-filter-chip>
            <m3e-filter-chip
              v-for="m in marketCatalog?.markets"
              :key="m.url"
              :selected="selectedMarketUrl === m.url"
              @click="selectedMarketUrl = m.url"
            >
              {{ m.name }} ({{ m.plugin_count }})
            </m3e-filter-chip>
          </m3e-chip-set>
        </div>

        <!-- Market Plugin Grid -->
        <MdEmptyState
          v-if="!marketLoading && !filteredMarketPlugins.length"
          :title="t('plugins.noMarketPlugins')"
          :description="t('plugins.noMarketPluginsHint')"
        >
          <template #icon><LuStore class="icon-lg" /></template>
        </MdEmptyState>

        <div v-else class="market-grid">
          <m3e-card
            v-for="entry in filteredMarketPlugins"
            :key="pluginCardKey(entry)"
            variant="filled"
            class="plugin-card"
          >
            <div slot="content" class="market-card-body">
              <div>
                <div class="badge-row">
                  <h3 class="md-title-medium plugin-name">{{ entry.name }}</h3>
                  <span class="pill pill-mono md-label-small">v{{ entry.version }}</span>
                  <span v-if="entry.group" class="pill pill-secondary md-label-small">
                    {{ entry.group }}
                  </span>
                </div>
                <p v-if="entry.description" class="md-body-small plugin-desc">
                  {{ entry.description }}
                </p>
                <div v-if="entry.routes?.length" class="route-tags">
                  <code v-for="r in entry.routes" :key="r.path" class="route-tag md-label-small">
                    {{ r.path }}
                  </code>
                </div>
              </div>

              <div class="market-card-footer">
                <span class="md-label-small market-source">
                  {{ entry.market_name }} · {{ entry.path }}
                </span>
                <m3e-button
                  size="small"
                  :variant="installedMap.has(entry.id) ? 'tonal' : 'filled'"
                  :disabled="installingKey === pluginCardKey(entry)"
                  @click="installMarketPlugin(entry)"
                >
                  <LuCheck
                    v-if="installedMap.get(entry.id)?.sha256 === entry.sha256"
                    slot="icon"
                    class="icon-xs"
                  />
                  <LuDownload v-else slot="icon" class="icon-xs" />
                  {{
                    installedMap.get(entry.id)?.sha256 === entry.sha256
                      ? t('plugins.installed')
                      : installedMap.has(entry.id)
                        ? t('plugins.update')
                        : t('plugins.install')
                  }}
                </m3e-button>
              </div>
            </div>
          </m3e-card>
        </div>
      </template>
    </div>

    <!-- Import / Edit JS Source Dialog -->
    <m3e-dialog
      class="editor-dialog"
      dismissible
      :open="editorOpen"
      @closed="editorOpen = false"
    >
      <span slot="header">{{ editingPlugin ? t('plugins.editPlugin') : t('plugins.addPlugin') }}</span>
      <div class="dialog-stack">
        <div class="file-row">
          <m3e-button variant="outlined" size="small" @click="pluginFileInputRef?.click()">
            <LuUpload slot="icon" class="icon-sm" />
            {{ t('plugins.uploadFile') }}
          </m3e-button>
          <input
            ref="pluginFileInputRef"
            type="file"
            accept=".js,.mjs"
            class="hidden-file"
            @change="onPluginFileSelected"
          />
        </div>

        <MdTextField
          v-model="editorCode"
          :label="t('plugins.codeLabel')"
          multiline
          :rows="14"
          placeholder="export default definePlugin({ id: '...', name: '...', routes: [...] })"
        />
      </div>
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="editorOpen = false">{{ t('common.cancel') }}</m3e-button>
        <m3e-button
          variant="filled"
          :disabled="savingCode || !editorCode.trim()"
          @click="handleSaveCode"
        >
          {{ t('common.save') }}
        </m3e-button>
      </div>
    </m3e-dialog>

    <!-- Plugin Settings Dialog -->
    <m3e-dialog
      class="std-dialog"
      dismissible
      :open="settingsOpen"
      @closed="settingsOpen = false"
    >
      <span slot="header">{{ t('plugins.settings') }} · {{ settingsPlugin?.name || '' }}</span>
      <div v-if="settingsPlugin" class="dialog-stack">
        <template v-for="field in settingsPlugin.settings_schema" :key="field.key">
          <label v-if="field.type === 'switch'" class="switch-row">
            <span class="switch-text">
              <span class="md-body-large switch-title">{{ field.label }}</span>
              <span v-if="field.description" class="md-body-small switch-desc">
                {{ field.description }}
              </span>
            </span>
            <m3e-switch
              icons="selected"
              :checked="Boolean(settingsDraft[field.key])"
              @change="(e: Event) => (settingsDraft[field.key] = readChecked(e))"
            />
          </label>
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
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="settingsOpen = false">{{ t('common.cancel') }}</m3e-button>
        <m3e-button variant="filled" :disabled="savingSettings" @click="handleSaveSettings">
          {{ t('common.save') }}
        </m3e-button>
      </div>
    </m3e-dialog>

    <!-- Test Route & Subscribe Dialog -->
    <m3e-dialog
      class="test-dialog"
      dismissible
      :open="testOpen"
      @closed="testOpen = false"
    >
      <span slot="header">{{ t('plugins.testRoute') }} · {{ testPlugin?.name || '' }}</span>
      <div v-if="testPlugin" class="dialog-stack">
        <div class="test-input-row">
          <MdTextField
            v-model="testRoutePath"
            :label="t('plugins.routePath')"
            placeholder="/path/to/route"
            class="flex-1"
          />
          <m3e-button variant="filled" :disabled="testing" class="shrink-btn" @click="runRouteTest">
            <LuPlay slot="icon" class="icon-sm" />
            {{ testing ? t('common.loading') : t('plugins.runTest') }}
          </m3e-button>
        </div>

        <div class="subscribe-bar">
          <MdSelect
            v-if="categoryOptions.length"
            v-model="subscribeCategoryId"
            :label="t('feeds.category')"
            :options="categoryOptions"
            class="cat-select"
          />
          <div class="subscribe-actions">
            <m3e-button variant="outlined" size="small" @click="copyFeedUrl">
              <LuCopy slot="icon" class="icon-xs" />
              {{ t('plugins.copyFeedUrl') }}
            </m3e-button>
            <m3e-button
              variant="filled"
              size="small"
              :disabled="subscribing"
              @click="handleSubscribeRoute"
            >
              <LuRss slot="icon" class="icon-xs" />
              {{ t('plugins.subscribeNative') }}
            </m3e-button>
          </div>
        </div>

        <div v-if="testResult" class="test-result-box">
          <div class="md-title-small result-title">
            {{ testResult.title }} ({{ testResult.items.length }})
          </div>
          <p v-if="testResult.description" class="md-body-small result-desc">
            {{ testResult.description }}
          </p>
          <div class="result-items">
            <a
              v-for="(item, idx) in testResult.items.slice(0, 15)"
              :key="item.guid || item.link || idx"
              :href="item.link || undefined"
              target="_blank"
              rel="noopener noreferrer"
              class="result-item"
            >
              <div class="md-body-medium result-item-title">{{ item.title }}</div>
              <div class="md-label-small result-item-meta">
                {{ item.author ? `${item.author} · ` : '' }}{{ item.link }}
              </div>
            </a>
          </div>
        </div>
      </div>
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="testOpen = false">{{ t('common.close') }}</m3e-button>
      </div>
    </m3e-dialog>
  </div>
</template>

<style scoped>
.plugins-page {
  flex: 1;
  overflow-y: auto;
  padding: 1rem;
}

@media (min-width: 600px) {
  .plugins-page {
    padding: 1.5rem;
  }
}

@media (min-width: 1200px) {
  .plugins-page {
    padding: 2rem;
  }
}

.plugins-embedded {
  width: 100%;
}

.plugins-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.plugins-container {
  width: 100%;
  max-width: 64rem;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.plugins-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.page-title {
  display: none;
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
}

@media (min-width: 600px) {
  .page-title {
    display: block;
  }
}

.page-sub {
  color: var(--md-sys-color-on-surface-variant);
}

.tabs-bar {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.empty-actions {
  display: flex;
  flex-wrap: wrap;
  justify-content: center;
  gap: 0.5rem;
}

.installed-list {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.plugin-card {
  width: 100%;
  --m3e-filled-card-container-color: var(--md-sys-color-surface-container-low);
}

.card-stack {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  padding: 0.375rem;
}

.plugin-top {
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

@media (min-width: 600px) {
  .plugin-top {
    flex-direction: row;
    align-items: flex-start;
    justify-content: space-between;
    gap: 0.75rem;
  }
}

.plugin-head-click {
  display: flex;
  align-items: flex-start;
  gap: 0.375rem;
  min-width: 0;
  flex: 1;
  cursor: pointer;
}

.badge-row {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.45rem;
}

.plugin-name {
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
}

.plugin-desc {
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 0.25rem;
}

.pill {
  padding: 0.125rem 0.5rem;
  border-radius: var(--md-sys-shape-corner-full);
}

.pill-mono {
  background: var(--md-sys-color-surface-container-highest);
  color: var(--md-sys-color-on-surface-variant);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
}

.pill-secondary {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.pill-tertiary {
  background: var(--md-sys-color-tertiary-container);
  color: var(--md-sys-color-on-tertiary-container);
}

.pill-neutral {
  background: var(--md-sys-color-surface-container-highest);
  color: var(--md-sys-color-on-surface-variant);
}

.plugin-actions {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  flex-shrink: 0;
  padding-top: 0.5rem;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 28%, transparent);
}

.plugin-action-btns {
  display: flex;
  align-items: center;
  gap: 0.125rem;
}

@media (min-width: 600px) {
  .plugin-actions {
    justify-content: flex-end;
    padding-top: 0;
    border-top: none;
  }
}

.routes-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.route-row {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container);
}

@media (min-width: 600px) {
  .route-row {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
  }
}

.route-name { color: var(--md-sys-color-on-surface); }
.route-path { color: var(--md-sys-color-primary); font-family: ui-monospace, monospace; }
.route-desc { color: var(--md-sys-color-on-surface-variant); margin-top: 0.125rem; }

.market-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.market-toggle-btn {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  border: none;
  background: transparent;
  padding: 0;
  color: var(--md-sys-color-on-surface);
  cursor: pointer;
}

.market-toggle-btn:hover {
  color: var(--md-sys-color-primary);
}

.markets-editor {
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.repo-list {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
}

.repo-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.375rem 0.5rem 0.375rem 0.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container);
}

.repo-url {
  font-family: ui-monospace, monospace;
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}

.add-repo-row {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

@media (min-width: 600px) {
  .add-repo-row {
    flex-direction: row;
    align-items: center;
  }
}

.repo-btns {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  flex-shrink: 0;
}

.errors-stack {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.error-banner {
  display: flex;
  align-items: flex-start;
  gap: 0.625rem;
  padding: 0.75rem 1rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-error-container);
  color: var(--md-sys-color-on-error-container);
}

.market-toolbar {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

@media (min-width: 600px) {
  .market-toolbar {
    flex-direction: row;
    align-items: center;
  }
}

.market-search {
  flex: 1;
  min-width: 0;
  --m3e-search-bar-container-height: 2.75rem;
}

.market-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.875rem;
}

@media (min-width: 840px) {
  .market-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.market-card-body {
  display: flex;
  flex-direction: column;
  justify-content: space-between;
  gap: 0.75rem;
  height: 100%;
  padding: 0.375rem;
}

.route-tags {
  display: flex;
  flex-wrap: wrap;
  gap: 0.375rem;
  margin-top: 0.5rem;
}

.route-tag {
  padding: 0.125rem 0.5rem;
  border-radius: var(--md-sys-shape-corner-small);
  background: var(--md-sys-color-surface-container);
  color: var(--md-sys-color-primary);
  font-family: ui-monospace, monospace;
}

.market-card-footer {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding-top: 0.5rem;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 40%, transparent);
}

.market-source {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.editor-dialog {
  --m3e-dialog-max-width: min(48rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(22rem, calc(100vw - 2rem));
}

.test-dialog {
  --m3e-dialog-max-width: min(42rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(22rem, calc(100vw - 2rem));
}

.std-dialog {
  --m3e-dialog-max-width: min(34rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(21rem, calc(100vw - 2rem));
}

.dialog-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.file-row {
  display: flex;
  align-items: center;
}

.hidden-file { display: none; }

.switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  cursor: pointer;
}

.switch-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.switch-title { color: var(--md-sys-color-on-surface); }
.switch-desc { color: var(--md-sys-color-on-surface-variant); }

.test-input-row {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

@media (min-width: 600px) {
  .test-input-row {
    flex-direction: row;
    align-items: center;
  }
}

.subscribe-bar {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 0.75rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container);
}

@media (min-width: 600px) {
  .subscribe-bar {
    flex-direction: row;
    align-items: center;
  }
}

.cat-select {
  width: 100%;
}

@media (min-width: 600px) {
  .cat-select {
    width: 12rem;
  }
}

.subscribe-actions {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
  flex: 1;
}

.test-result-box {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 0.875rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 40%, transparent);
  max-height: 20rem;
  overflow-y: auto;
}

.result-title { color: var(--md-sys-color-on-surface); font-weight: 500; }
.result-desc { color: var(--md-sys-color-on-surface-variant); }

.result-items {
  display: flex;
  flex-direction: column;
  gap: 0.375rem;
  margin-top: 0.25rem;
}

.result-item {
  display: block;
  padding: 0.5rem 0.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container);
  text-decoration: none;
  transition: background-color 120ms ease;
}

.result-item:hover {
  background: var(--md-sys-color-surface-container-high);
}

.result-item-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.result-item-meta {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
}

.min-w-0 { min-width: 0; }
.flex-1 { flex: 1; min-width: 0; }
.shrink-0 { flex-shrink: 0; }
.shrink-btn { flex-shrink: 0; align-self: flex-start; }
@media (min-width: 600px) { .shrink-btn { align-self: center; } }
.mono { font-family: ui-monospace, monospace; }
.truncate { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.is-primary { color: var(--md-sys-color-primary); }
.is-danger { color: var(--md-sys-color-error); }
.muted-icon { color: var(--md-sys-color-on-surface-variant); }
.is-spinning { animation: xrss-spin 0.8s linear infinite; }
@keyframes xrss-spin { to { transform: rotate(360deg); } }
.icon-xs { width: 0.875rem; height: 0.875rem; }
.icon-sm { width: 1rem; height: 1rem; }
.icon-lg { width: 1.5rem; height: 1.5rem; }
</style>
