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
import { useClientStore } from '@/client/stores/client'
import {
  Badge,
  Button,
  Card,
  Dialog,
  EmptyState,
  Field,
  Select,
  Separator,
  Switch,
} from '@/components/ui'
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
  <div :class="props.embedded ? 'w-full' : 'flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8'">
    <div :class="props.embedded ? 'flex flex-col gap-4' : 'mx-auto flex w-full max-w-5xl flex-col gap-5'">
      <!-- Header -->
      <div class="flex flex-wrap items-start justify-between gap-3">
        <div class="min-w-0">
          <h1 v-if="!props.embedded" class="hidden sm:block text-2xl font-semibold tracking-tight text-foreground">
            {{ t('plugins.title') }}
          </h1>
          <p class="text-sm text-muted-foreground" :class="props.embedded ? '' : 'mt-1'">
            {{ t('plugins.subtitle') }}
          </p>
        </div>
        <Button size="sm" @click="openNewPlugin">
          <LuUpload class="size-3.5" />
          {{ t('plugins.addPlugin') }}
        </Button>
      </div>

      <!-- Tabs Bar -->
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div class="inline-flex items-center rounded-lg border border-border bg-muted p-0.5">
          <button
            type="button"
            class="inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-xs font-medium transition-colors cursor-pointer"
            :class="
              activeTab === 'installed'
                ? 'bg-background text-foreground shadow-xs'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="switchTab('installed')"
          >
            <LuPuzzle class="size-3.5" />
            {{ t('plugins.tabInstalled') }} ({{ plugins.length }})
          </button>
          <button
            type="button"
            class="inline-flex h-8 items-center gap-1.5 rounded-md px-3 text-xs font-medium transition-colors cursor-pointer"
            :class="
              activeTab === 'market'
                ? 'bg-background text-foreground shadow-xs'
                : 'text-muted-foreground hover:text-foreground'
            "
            @click="switchTab('market')"
          >
            <LuStore class="size-3.5" />
            {{ t('plugins.tabMarket') }}
          </button>
        </div>

        <Button
          v-if="activeTab === 'installed' && plugins.length"
          variant="outline"
          size="sm"
          @click="toggleAllPluginRoutes"
        >
          {{ allPluginsExpanded ? t('common.collapseAll') : t('common.expandAll') }}
        </Button>
      </div>

      <!-- Installed Plugins Tab -->
      <template v-if="activeTab === 'installed'">
        <EmptyState
          v-if="!loading && !plugins.length"
          :title="t('plugins.noPlugins')"
          :description="t('plugins.noPluginsHint')"
        >
          <template #icon><LuPuzzle class="size-6" /></template>
          <template #action>
            <div class="flex flex-wrap items-center justify-center gap-2">
              <Button variant="secondary" size="sm" @click="switchTab('market')">
                <LuStore class="size-3.5" />
                {{ t('plugins.tabMarket') }}
              </Button>
              <Button size="sm" @click="openNewPlugin">
                <LuUpload class="size-3.5" />
                {{ t('plugins.addPlugin') }}
              </Button>
            </div>
          </template>
        </EmptyState>

        <div v-else class="flex flex-col gap-3">
          <Card v-for="p in plugins" :key="p.id" class="p-4 flex flex-col gap-3">
            <!-- Top Row: stacked vertically on compact (< 640px), horizontal on sm+ -->
            <div class="plugin-top flex flex-col gap-3 sm:flex-row sm:items-start sm:justify-between">
              <div
                class="flex min-w-0 flex-1 items-start gap-2 cursor-pointer"
                @click="togglePluginRoutes(p.id)"
              >
                <Button
                  variant="ghost"
                  size="icon-xs"
                  class="mt-0.5 shrink-0"
                  :title="isPluginExpanded(p.id) ? t('common.collapse') : t('common.expand')"
                  :aria-label="isPluginExpanded(p.id) ? t('common.collapse') : t('common.expand')"
                  @click.stop="togglePluginRoutes(p.id)"
                >
                  <LuChevronDown v-if="isPluginExpanded(p.id)" class="size-4" />
                  <LuChevronRight v-else class="size-4" />
                </Button>

                <div class="min-w-0 flex-1">
                  <div class="flex flex-wrap items-center gap-1.5">
                    <h2 class="text-sm font-semibold text-foreground">{{ p.name }}</h2>
                    <Badge variant="outline" class="font-mono text-[11px] px-1.5 py-0">
                      {{ p.plugin_id }}
                    </Badge>
                    <Badge variant="secondary" class="text-[11px] px-1.5 py-0">
                      v{{ p.version }}
                    </Badge>
                    <Badge v-if="p.group" variant="secondary" class="text-[11px] px-1.5 py-0">
                      {{ p.group }}
                    </Badge>
                    <Badge variant="outline" class="text-[11px] px-1.5 py-0 text-muted-foreground">
                      {{ t('plugins.routeCount', { count: p.routes.length }) }}
                    </Badge>
                  </div>
                  <p v-if="p.description" class="mt-1 text-xs leading-relaxed text-muted-foreground">
                    {{ p.description }}
                  </p>
                </div>
              </div>

              <!-- Action bar: separated with top border on mobile -->
              <div
                class="plugin-actions flex items-center justify-between gap-2 border-t border-border/60 pt-2.5 sm:justify-end sm:border-t-0 sm:pt-0 shrink-0"
              >
                <Switch
                  :model-value="p.enabled"
                  @update:model-value="(val) => handleToggleEnabled(p, val)"
                />
                <div class="plugin-action-btns flex items-center gap-0.5">
                  <Button
                    v-if="p.settings_schema.length"
                    variant="ghost"
                    size="icon-sm"
                    :title="t('plugins.settings')"
                    :aria-label="t('plugins.settings')"
                    @click="openSettings(p)"
                  >
                    <LuSettings class="size-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    :title="t('plugins.testRoute')"
                    :aria-label="t('plugins.testRoute')"
                    @click="openTestDialog(p)"
                  >
                    <LuPlay class="size-4 text-primary" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    :title="t('plugins.editPlugin')"
                    :aria-label="t('plugins.editPlugin')"
                    @click="openEditPlugin(p)"
                  >
                    <LuCode2 class="size-4" />
                  </Button>
                  <Button
                    variant="ghost"
                    size="icon-sm"
                    :title="t('common.delete')"
                    :aria-label="t('common.delete')"
                    @click="handleDeletePlugin(p)"
                  >
                    <LuTrash2 class="size-4 text-destructive" />
                  </Button>
                </div>
              </div>
            </div>

            <!-- Routes List -->
            <template v-if="isPluginExpanded(p.id)">
              <Separator />
              <div class="flex flex-col gap-2">
                <div
                  v-for="r in p.routes"
                  :key="r.path"
                  class="flex flex-col gap-2 rounded-lg border border-border/70 bg-muted/40 p-3 sm:flex-row sm:items-center sm:justify-between"
                >
                  <div class="min-w-0">
                    <div class="flex flex-wrap items-center gap-1.5">
                      <span class="text-xs font-semibold text-foreground">{{ r.name }}</span>
                      <code class="rounded bg-background px-1.5 py-0.5 font-mono text-[11px] text-primary border border-border/60">
                        /{{ p.plugin_id }}{{ r.path }}
                      </code>
                    </div>
                    <p v-if="r.description" class="mt-1 text-xs text-muted-foreground">
                      {{ r.description }}
                    </p>
                  </div>
                  <Button
                    variant="secondary"
                    size="xs"
                    class="shrink-0 self-start sm:self-center"
                    @click="openTestDialog(p, r.example || r.path)"
                  >
                    <LuPlay class="size-3" />
                    {{ t('plugins.testRoute') }}
                  </Button>
                </div>
              </div>
            </template>
          </Card>
        </div>
      </template>

      <!-- Multi-Market Tab -->
      <template v-else>
        <Card class="p-4 flex flex-col gap-3">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <button
              type="button"
              class="inline-flex items-center gap-2 text-sm font-semibold text-foreground hover:opacity-80 cursor-pointer"
              @click="showMarketsEditor = !showMarketsEditor"
            >
              <LuGlobe class="size-4 text-primary" />
              <span>{{ t('plugins.marketReposTitle') }} ({{ marketRepos.length }})</span>
              <LuChevronUp v-if="showMarketsEditor" class="size-4 text-muted-foreground" />
              <LuChevronDown v-else class="size-4 text-muted-foreground" />
            </button>

            <Button
              variant="secondary"
              size="sm"
              :disabled="marketLoading"
              @click="refreshMarketCatalog"
            >
              <LuRefreshCw class="size-3.5" :class="marketLoading ? 'animate-spin' : ''" />
              {{ t('plugins.refreshMarkets') }}
            </Button>
          </div>

          <template v-if="showMarketsEditor">
            <Separator />
            <div class="flex flex-col gap-3">
              <div v-if="marketRepos.length" class="flex flex-col gap-1.5">
                <div
                  v-for="(repoUrl, idx) in marketRepos"
                  :key="repoUrl"
                  class="flex items-center justify-between gap-2 rounded-md border border-border bg-muted/40 px-3 py-1.5"
                >
                  <span class="min-w-0 flex-1 truncate font-mono text-xs text-foreground">
                    {{ repoUrl }}
                  </span>
                  <Button
                    variant="ghost"
                    size="icon-xs"
                    :title="t('common.delete')"
                    :aria-label="t('common.delete')"
                    @click="removeMarketUrl(idx)"
                  >
                    <LuTrash2 class="size-3.5 text-destructive" />
                  </Button>
                </div>
              </div>

              <div class="flex flex-col gap-2 sm:flex-row sm:items-end">
                <Field
                  v-model="newMarketInput"
                  :placeholder="t('plugins.marketUrlPlaceholder')"
                  class="flex-1"
                  @keyup.enter="addMarketUrl"
                />
                <div class="flex items-center gap-2 shrink-0">
                  <Button variant="outline" size="sm" class="h-9" @click="addMarketUrl">
                    <LuPlus class="size-3.5" />
                    {{ t('plugins.addMarket') }}
                  </Button>
                  <Button
                    size="sm"
                    class="h-9"
                    :disabled="savingMarkets"
                    @click="saveMarketRepos"
                  >
                    {{ t('plugins.saveMarkets') }}
                  </Button>
                </div>
              </div>
            </div>
          </template>
        </Card>

        <!-- Non-fatal market fetch errors -->
        <div v-if="marketCatalog?.errors.length" class="flex flex-col gap-2">
          <div
            v-for="err in marketCatalog.errors"
            :key="err.market_url"
            class="flex items-start gap-2.5 rounded-lg border border-destructive/40 bg-destructive/10 px-3.5 py-2.5 text-xs text-destructive"
          >
            <LuAlertTriangle class="size-4 shrink-0 mt-0.5" />
            <div class="min-w-0">
              <div class="font-mono truncate font-medium">{{ err.market_url }}</div>
              <div class="mt-0.5">{{ err.error }}</div>
            </div>
          </div>
        </div>

        <!-- Market Search & Filter -->
        <div class="flex flex-col gap-2.5 sm:flex-row sm:items-center">
          <div class="flex h-9 flex-1 min-w-0 items-center gap-2 rounded-md border border-input bg-background px-2.5 focus-within:ring-2 focus-within:ring-ring">
            <LuSearch class="size-4 text-muted-foreground shrink-0" />
            <input
              v-model="marketSearch"
              type="search"
              :placeholder="t('plugins.searchMarket')"
              :aria-label="t('plugins.searchMarket')"
              class="flex-1 min-w-0 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
            />
            <button
              v-if="marketSearch"
              type="button"
              aria-label="清除搜索"
              class="inline-flex size-5 items-center justify-center rounded-sm text-muted-foreground hover:text-foreground cursor-pointer"
              @click="marketSearch = ''"
            >
              <LuX class="size-3.5" />
            </button>
          </div>

          <div
            v-if="(marketCatalog?.markets.length ?? 0) > 1"
            class="flex flex-wrap items-center gap-1.5"
          >
            <Button
              size="xs"
              :variant="selectedMarketUrl === 'all' ? 'default' : 'outline'"
              @click="selectedMarketUrl = 'all'"
            >
              {{ t('plugins.allMarkets') }} ({{ marketCatalog?.plugins.length ?? 0 }})
            </Button>
            <Button
              v-for="m in marketCatalog?.markets"
              :key="m.url"
              size="xs"
              :variant="selectedMarketUrl === m.url ? 'default' : 'outline'"
              @click="selectedMarketUrl = m.url"
            >
              {{ m.name }} ({{ m.plugin_count }})
            </Button>
          </div>
        </div>

        <!-- Market Plugin Grid -->
        <EmptyState
          v-if="!marketLoading && !filteredMarketPlugins.length"
          :title="t('plugins.noMarketPlugins')"
          :description="t('plugins.noMarketPluginsHint')"
        >
          <template #icon><LuStore class="size-6" /></template>
        </EmptyState>

        <div v-else class="grid grid-cols-1 gap-3 md:grid-cols-2">
          <Card
            v-for="entry in filteredMarketPlugins"
            :key="pluginCardKey(entry)"
            class="flex flex-col justify-between gap-3 p-4"
          >
            <div>
              <div class="flex flex-wrap items-center gap-1.5">
                <h3 class="text-sm font-semibold text-foreground">{{ entry.name }}</h3>
                <Badge variant="outline" class="font-mono text-[11px] px-1.5 py-0">
                  v{{ entry.version }}
                </Badge>
                <Badge v-if="entry.group" variant="secondary" class="text-[11px] px-1.5 py-0">
                  {{ entry.group }}
                </Badge>
              </div>
              <p v-if="entry.description" class="mt-1 text-xs leading-relaxed text-muted-foreground">
                {{ entry.description }}
              </p>
              <div v-if="entry.routes?.length" class="mt-2 flex flex-wrap gap-1.5">
                <code
                  v-for="r in entry.routes"
                  :key="r.path"
                  class="rounded bg-muted px-1.5 py-0.5 font-mono text-[11px] text-primary"
                >
                  {{ r.path }}
                </code>
              </div>
            </div>

            <div class="flex items-center justify-between gap-2 border-t border-border/60 pt-2.5">
              <span class="min-w-0 truncate text-[11px] text-muted-foreground">
                {{ entry.market_name }} · {{ entry.path }}
              </span>
              <Button
                size="xs"
                class="shrink-0"
                :variant="installedMap.has(entry.id) ? 'secondary' : 'default'"
                :disabled="installingKey === pluginCardKey(entry)"
                @click="installMarketPlugin(entry)"
              >
                <LuCheck
                  v-if="installedMap.get(entry.id)?.sha256 === entry.sha256"
                  class="size-3"
                />
                <LuDownload v-else class="size-3" />
                {{
                  installedMap.get(entry.id)?.sha256 === entry.sha256
                    ? t('plugins.installed')
                    : installedMap.has(entry.id)
                      ? t('plugins.update')
                      : t('plugins.install')
                }}
              </Button>
            </div>
          </Card>
        </div>
      </template>
    </div>

    <!-- Import / Edit JS Source Dialog -->
    <Dialog
      :open="editorOpen"
      :title="editingPlugin ? t('plugins.editPlugin') : t('plugins.addPlugin')"
      content-class="max-w-3xl"
      @close="editorOpen = false"
    >
      <div class="flex flex-col gap-3.5">
        <div class="flex items-center">
          <Button variant="outline" size="sm" @click="pluginFileInputRef?.click()">
            <LuUpload class="size-3.5" />
            {{ t('plugins.uploadFile') }}
          </Button>
          <input
            ref="pluginFileInputRef"
            type="file"
            accept=".js,.mjs"
            class="hidden"
            @change="onPluginFileSelected"
          />
        </div>

        <Field
          v-model="editorCode"
          :label="t('plugins.codeLabel')"
          multiline
          :rows="14"
          placeholder="export default definePlugin({ id: '...', name: '...', routes: [...] })"
        />
      </div>
      <template #footer>
        <Button variant="ghost" size="sm" @click="editorOpen = false">
          {{ t('common.cancel') }}
        </Button>
        <Button
          size="sm"
          :disabled="savingCode || !editorCode.trim()"
          @click="handleSaveCode"
        >
          {{ t('common.save') }}
        </Button>
      </template>
    </Dialog>

    <!-- Plugin Settings Dialog -->
    <Dialog
      :open="settingsOpen"
      :title="`${t('plugins.settings')} · ${settingsPlugin?.name || ''}`"
      content-class="max-w-lg"
      @close="settingsOpen = false"
    >
      <div v-if="settingsPlugin" class="flex flex-col gap-4">
        <template v-for="field in settingsPlugin.settings_schema" :key="field.key">
          <div
            v-if="field.type === 'switch'"
            class="flex items-center justify-between gap-4"
          >
            <div class="flex flex-col gap-0.5 min-w-0">
              <span class="text-sm font-medium text-foreground">{{ field.label }}</span>
              <span v-if="field.description" class="text-xs text-muted-foreground">
                {{ field.description }}
              </span>
            </div>
            <Switch
              :model-value="Boolean(settingsDraft[field.key])"
              @update:model-value="(v) => (settingsDraft[field.key] = v)"
            />
          </div>
          <Select
            v-else-if="field.type === 'select'"
            :model-value="String(settingsDraft[field.key] ?? '')"
            :label="field.label"
            :options="field.options"
            @update:model-value="(v) => (settingsDraft[field.key] = v)"
          />
          <Field
            v-else
            :model-value="String(settingsDraft[field.key] ?? '')"
            :label="field.label"
            :type="field.type === 'password' ? 'password' : 'text'"
            :placeholder="field.description"
            @update:model-value="(v) => (settingsDraft[field.key] = v)"
          />
        </template>
      </div>
      <template #footer>
        <Button variant="ghost" size="sm" @click="settingsOpen = false">
          {{ t('common.cancel') }}
        </Button>
        <Button size="sm" :disabled="savingSettings" @click="handleSaveSettings">
          {{ t('common.save') }}
        </Button>
      </template>
    </Dialog>

    <!-- Test Route & Subscribe Dialog -->
    <Dialog
      :open="testOpen"
      :title="`${t('plugins.testRoute')} · ${testPlugin?.name || ''}`"
      content-class="max-w-2xl"
      @close="testOpen = false"
    >
      <div v-if="testPlugin" class="flex flex-col gap-4">
        <div class="flex flex-col gap-2 sm:flex-row sm:items-end">
          <Field
            v-model="testRoutePath"
            :label="t('plugins.routePath')"
            placeholder="/path/to/route"
            class="flex-1"
            @keydown.enter.prevent="runRouteTest"
          />
          <Button size="sm" class="h-9 shrink-0" :disabled="testing" @click="runRouteTest">
            <LuPlay class="size-3.5" />
            {{ testing ? t('common.loading') : t('plugins.runTest') }}
          </Button>
        </div>

        <div class="flex flex-col gap-2.5 rounded-lg border border-border bg-muted/40 p-3 sm:flex-row sm:items-end">
          <Select
            v-if="categoryOptions.length"
            v-model="subscribeCategoryId"
            :label="t('feeds.category')"
            :options="categoryOptions"
            class="w-full sm:w-48"
          />
          <div class="flex flex-wrap items-center justify-end gap-2 flex-1">
            <Button variant="outline" size="sm" @click="copyFeedUrl">
              <LuCopy class="size-3.5" />
              {{ t('plugins.copyFeedUrl') }}
            </Button>
            <Button size="sm" :disabled="subscribing" @click="handleSubscribeRoute">
              <LuRss class="size-3.5" />
              {{ t('plugins.subscribeNative') }}
            </Button>
          </div>
        </div>

        <div
          v-if="testResult"
          class="flex max-h-80 flex-col gap-2 overflow-y-auto rounded-lg border border-border bg-muted/30 p-3.5"
        >
          <div class="text-sm font-semibold text-foreground">
            {{ testResult.title }} ({{ testResult.items.length }})
          </div>
          <p v-if="testResult.description" class="text-xs text-muted-foreground">
            {{ testResult.description }}
          </p>
          <div class="flex flex-col gap-1.5 mt-1">
            <a
              v-for="(item, idx) in testResult.items.slice(0, 15)"
              :key="item.guid || item.link || idx"
              :href="item.link || undefined"
              target="_blank"
              rel="noopener noreferrer"
              class="block rounded-md border border-border/60 bg-background px-3 py-2 transition-colors hover:bg-accent"
            >
              <div class="truncate text-sm font-medium text-foreground">{{ item.title }}</div>
              <div class="mt-0.5 truncate text-[11px] text-muted-foreground">
                {{ item.author ? `${item.author} · ` : '' }}{{ item.link }}
              </div>
            </a>
          </div>
        </div>
      </div>
      <template #footer>
        <Button variant="ghost" size="sm" @click="testOpen = false">
          {{ t('common.close') }}
        </Button>
      </template>
    </Dialog>
  </div>
</template>
