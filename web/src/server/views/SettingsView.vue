<script setup lang="ts">
import { computed, onMounted, ref, watch, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import { useRoute, useRouter } from 'vue-router'
import {
  LuArrowLeft,
  LuArrowUpDown,
  LuChevronRight,
  LuCopy,
  LuInfo,
  LuLink,
  LuLogOut,
  LuPalette,
  LuPencil,
  LuPlus,
  LuPuzzle,
  LuTrash2,
  LuType,
  LuUsers,
} from 'vue-icons-plus/lu'
import { apiRequest } from '@/api/http'
import DesktopFilterRail from '@/client/components/DesktopFilterRail.vue'
import SubscribeModal from '@/client/components/SubscribeModal.vue'
import {
  buildReaderFontOptions,
  resolveReaderFontFamily,
  useClientStore,
  type FlowFilter,
  type ReaderFontFamily,
  type ReaderWidth,
} from '@/client/stores/client'
import { applyBionicReading } from '@/client/utils/reading'
import AppearancePanel from '@/components/AppearancePanel.vue'
import {
  Badge,
  Button,
  Card,
  Dialog,
  Field,
  Select,
  Separator,
  Slider,
  Switch,
} from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { loadServerFonts } from '@/theme/customFonts'
import type { ApiKeyDto, SystemOverviewDto, UserDto } from '@/types/api'
import OpmlView from './OpmlView.vue'
import PluginsView from './PluginsView.vue'

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

type SettingsSection =
  | 'appearance'
  | 'reading'
  | 'plugins'
  | 'opml'
  | 'protocols'
  | 'users'
  | 'overview'

interface SectionDef {
  id: SettingsSection
  labelKey: string
  icon: Component
  adminOnly?: boolean
}

const ALL_SECTIONS: SectionDef[] = [
  { id: 'appearance', labelKey: 'settings.tabAppearance', icon: LuPalette },
  { id: 'reading', labelKey: 'settings.tabReading', icon: LuType },
  { id: 'plugins', labelKey: 'settings.tabPlugins', icon: LuPuzzle },
  { id: 'opml', labelKey: 'settings.tabOpml', icon: LuArrowUpDown },
  { id: 'protocols', labelKey: 'settings.tabProtocols', icon: LuLink },
  { id: 'users', labelKey: 'settings.tabUsers', icon: LuUsers, adminOnly: true },
  { id: 'overview', labelKey: 'settings.tabOverview', icon: LuInfo },
]

const visibleSections = computed(() =>
  ALL_SECTIONS.filter((item) => !item.adminOnly || auth.isAdmin),
)

function parseSectionQuery(raw: unknown): SettingsSection | null {
  if (
    raw === 'appearance' ||
    raw === 'reading' ||
    raw === 'plugins' ||
    raw === 'opml' ||
    raw === 'protocols' ||
    raw === 'overview'
  ) {
    return raw
  }
  if (raw === 'users' && auth.isAdmin) {
    return 'users'
  }
  return null
}

const activeSection = ref<SettingsSection>(
  parseSectionQuery(route.query.section) ?? 'appearance',
)
const mobileShowDetail = ref<boolean>(parseSectionQuery(route.query.section) !== null)
const isScrolled = ref(false)
const subscribeModalOpen = ref(false)

const activeSectionDef = computed(
  () =>
    visibleSections.value.find((s) => s.id === activeSection.value) ??
    visibleSections.value[0]!,
)

watch(
  () => route.query.section,
  (raw) => {
    const parsed = parseSectionQuery(raw)
    isScrolled.value = false
    if (parsed) {
      activeSection.value = parsed
      mobileShowDetail.value = true
    } else {
      mobileShowDetail.value = false
    }
  },
)

function onContentScroll(ev: Event): void {
  const el = ev.target as HTMLElement | null
  if (!el || typeof el.scrollTop !== 'number') return
  isScrolled.value = el.scrollTop > 4
}

function selectSection(section: SettingsSection): void {
  activeSection.value = section
  mobileShowDetail.value = true
  isScrolled.value = false
  if (route.query.section !== section) {
    void router.push({ query: { ...route.query, section } })
  }
}

function handleTopBack(): void {
  const isCompact =
    typeof window !== 'undefined' && window.matchMedia('(max-width: 839.98px)').matches
  if (isCompact && mobileShowDetail.value) {
    mobileShowDetail.value = false
    isScrolled.value = false
    if (route.query.section !== undefined) {
      const nextQuery = { ...route.query }
      delete nextQuery.section
      void router.replace({ query: nextQuery })
    }
    return
  }
  void router.push({ name: 'home' })
}

function handleRailFilter(next: FlowFilter): void {
  client.filter = next
  void router.push({ name: 'home' })
}

const fontOptions = computed(() =>
  buildReaderFontOptions(client.systemFonts, client.readerPrefs.fontFamily),
)

const widthOptions = [
  { value: 'narrow', label: '窄栏' },
  { value: 'normal', label: '标准' },
  { value: 'wide', label: '宽栏' },
]

const previewStyle = computed(() => {
  const p = client.readerPrefs
  return {
    fontFamily: resolveReaderFontFamily(p.fontFamily),
    fontSize: `${p.fontSize}px`,
    lineHeight: String(p.lineHeight),
  }
})

const previewBodyHtml = computed(() => {
  const sample =
    '<p>Clean typography, balanced contrast, and generous spacing make long-form reading effortless. 优良的排版让长文阅读如翻阅纸质杂志般从容。</p>'
  return client.readerPrefs.bionicReading ? applyBionicReading(sample) : sample
})

const apiKeys = ref<ApiKeyDto[]>([])
const createKeyOpen = ref(false)
const newKeyDesc = ref('')
const creatingKey = ref(false)
const editingKey = ref<ApiKeyDto | null>(null)
const editKeyDesc = ref('')
const savingKeyEdit = ref(false)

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
  void loadServerFonts()
  if (!client.sidebar.categories.length) {
    void client.loadSidebar().catch(() => {})
  }
})

function openCreateApiKey(): void {
  newKeyDesc.value = ''
  createKeyOpen.value = true
}

async function handleCreateApiKey(): Promise<void> {
  creatingKey.value = true
  try {
    const key = await apiRequest<ApiKeyDto>('/api/v1/api-keys', {
      method: 'POST',
      body: { description: newKeyDesc.value.trim() },
    })
    apiKeys.value.unshift(key)
    newKeyDesc.value = ''
    createKeyOpen.value = false
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    creatingKey.value = false
  }
}

function openEditApiKey(key: ApiKeyDto): void {
  editingKey.value = key
  editKeyDesc.value = key.description
}

async function handleSaveApiKeyEdit(): Promise<void> {
  if (!editingKey.value) return
  savingKeyEdit.value = true
  try {
    const updated = await apiRequest<ApiKeyDto>(`/api/v1/api-keys/${editingKey.value.id}`, {
      method: 'PATCH',
      body: { description: editKeyDesc.value.trim() },
    })
    apiKeys.value = apiKeys.value.map((k) => (k.id === updated.id ? updated : k))
    editingKey.value = null
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingKeyEdit.value = false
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

async function handleLogout(): Promise<void> {
  await auth.logout()
  await router.replace({ name: 'login' })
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
  <div class="flex h-dvh w-full flex-col overflow-hidden bg-background text-foreground select-text md:flex-row">
    <DesktopFilterRail
      :settings-open="true"
      @select-filter="handleRailFilter"
      @open-subscribe="subscribeModalOpen = true"
      @toggle-settings="router.push({ name: 'home' })"
    />

    <section class="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
      <header
        class="flex md:hidden shrink-0 items-center gap-2 border-b px-2.5 pt-[calc(0.375rem+var(--safe-area-top))] pb-2 select-none transition-colors"
        :class="isScrolled ? 'border-border bg-background/95 backdrop-blur-sm' : 'border-transparent bg-background'"
      >
        <Button
          variant="ghost"
          size="icon-sm"
          :title="t('common.back')"
          :aria-label="t('common.back')"
          @click="handleTopBack"
        >
          <LuArrowLeft class="size-4.5" />
        </Button>
        <span class="truncate text-base font-semibold text-foreground">
          {{ mobileShowDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
        </span>
      </header>

      <div
        class="flex-1 min-h-0 overflow-y-auto px-4 pt-3 pb-[max(2rem,var(--safe-area-bottom))] sm:px-6 md:pt-[calc(1.5rem+var(--safe-area-top))] lg:px-8"
        @scroll.capture="onContentScroll"
      >
        <div class="mx-auto w-full max-w-5xl">
          <div class="grid grid-cols-1 gap-4 md:grid-cols-[200px_minmax(0,1fr)] md:gap-7 lg:grid-cols-[220px_minmax(0,1fr)] lg:gap-8">
            <!-- Left Navigation -->
            <nav
              :aria-label="t('settings.title')"
              class="select-none md:sticky md:top-2 md:self-start"
              :class="mobileShowDetail ? 'hidden md:block' : 'block'"
            >
              <Card class="md:hidden overflow-hidden divide-y divide-border">
                <button
                  v-for="item in visibleSections"
                  :key="`mobile-${item.id}`"
                  type="button"
                  class="flex h-12 w-full items-center gap-3 px-4 text-left text-sm font-medium text-foreground transition-colors hover:bg-accent cursor-pointer"
                  @click="selectSection(item.id)"
                >
                  <component :is="item.icon" class="size-4 text-muted-foreground shrink-0" />
                  <span class="flex-1 truncate">{{ t(item.labelKey) }}</span>
                  <LuChevronRight class="size-4 text-muted-foreground shrink-0" />
                </button>
              </Card>

              <div class="hidden md:flex flex-col gap-1">
                <button
                  v-for="item in visibleSections"
                  :key="item.id"
                  type="button"
                  :aria-current="activeSection === item.id ? 'page' : undefined"
                  class="flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left text-sm transition-colors cursor-pointer"
                  :class="
                    activeSection === item.id
                      ? 'bg-secondary text-foreground font-medium'
                      : 'text-muted-foreground hover:bg-accent hover:text-foreground'
                  "
                  @click="selectSection(item.id)"
                >
                  <component :is="item.icon" class="size-4 shrink-0" />
                  <span class="truncate">{{ t(item.labelKey) }}</span>
                </button>
              </div>
            </nav>

            <!-- Right Detail Pane -->
            <div
              class="min-w-0 flex-col gap-4"
              :class="mobileShowDetail ? 'flex' : 'hidden md:flex'"
            >
              <AppearancePanel v-if="activeSection === 'appearance'" />

              <!-- Reading -->
              <div v-else-if="activeSection === 'reading'" class="flex flex-col gap-4">
                <Card class="p-5 flex flex-col gap-3">
                  <span class="text-xs font-medium text-muted-foreground">实时预览</span>
                  <div :style="previewStyle" class="flex flex-col gap-3 text-foreground">
                    <h3 class="text-[1.2em] font-semibold leading-snug">阅读排版预览</h3>
                    <!-- eslint-disable-next-line vue/no-v-html -->
                    <div class="text-foreground/90" v-html="previewBodyHtml" />
                    <div
                      class="flex h-20 w-full items-end justify-between border border-border bg-muted/70 px-4 py-3 transition-[border-radius]"
                      :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                    >
                      <span class="text-xs font-medium text-foreground">正文图片圆角预览</span>
                      <span class="text-xs text-muted-foreground tabular-nums">
                        {{ client.readerPrefs.imageBorderRadius }}px
                      </span>
                    </div>
                  </div>
                </Card>

                <Card class="p-5 flex flex-col gap-5">
                  <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                    <Select
                      :model-value="client.readerPrefs.fontFamily"
                      label="正文字体"
                      searchable
                      :search-placeholder="t('settings.searchFonts')"
                      :options="fontOptions"
                      @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                    />
                    <Select
                      :model-value="client.readerPrefs.maxWidth"
                      label="栏宽"
                      :options="widthOptions"
                      @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                    />
                  </div>

                  <div class="flex flex-col gap-4">
                    <div class="flex flex-col gap-1.5">
                      <div class="flex items-center justify-between text-xs font-medium">
                        <span class="text-muted-foreground">字号</span>
                        <span class="text-foreground tabular-nums">{{ client.readerPrefs.fontSize }}px</span>
                      </div>
                      <Slider
                        :model-value="client.readerPrefs.fontSize"
                        :min="14"
                        :max="24"
                        :step="1"
                        aria-label="字号"
                        @update:model-value="(v) => (client.readerPrefs.fontSize = v)"
                      />
                    </div>

                    <div class="flex flex-col gap-1.5">
                      <div class="flex items-center justify-between text-xs font-medium">
                        <span class="text-muted-foreground">行高</span>
                        <span class="text-foreground tabular-nums">{{ client.readerPrefs.lineHeight.toFixed(1) }}</span>
                      </div>
                      <Slider
                        :model-value="client.readerPrefs.lineHeight"
                        :min="1.4"
                        :max="2.2"
                        :step="0.1"
                        aria-label="行高"
                        @update:model-value="(v) => (client.readerPrefs.lineHeight = v)"
                      />
                    </div>

                    <div class="flex flex-col gap-1.5">
                      <div class="flex items-center justify-between text-xs font-medium">
                        <span class="text-muted-foreground">图片圆角</span>
                        <span class="text-foreground tabular-nums">{{ client.readerPrefs.imageBorderRadius }}px</span>
                      </div>
                      <Slider
                        :model-value="client.readerPrefs.imageBorderRadius"
                        :min="0"
                        :max="32"
                        :step="2"
                        aria-label="图片圆角"
                        @update:model-value="(v) => (client.readerPrefs.imageBorderRadius = v)"
                      />
                    </div>
                  </div>

                  <Separator />

                  <div class="flex flex-col gap-4">
                    <div class="flex items-center justify-between gap-4">
                      <div class="flex flex-col gap-0.5 min-w-0">
                        <span class="text-sm font-medium text-foreground">仿生阅读</span>
                        <span class="text-xs text-muted-foreground">自动加粗英文词首字母以提升扫读速度</span>
                      </div>
                      <Switch
                        :model-value="client.readerPrefs.bionicReading"
                        @update:model-value="(v) => (client.readerPrefs.bionicReading = v)"
                      />
                    </div>

                    <div class="flex items-center justify-between gap-4">
                      <div class="flex flex-col gap-0.5 min-w-0">
                        <span class="text-sm font-medium text-foreground">文章列表缩略图</span>
                        <span class="text-xs text-muted-foreground">在文章流卡片右侧显示首图预览</span>
                      </div>
                      <Switch
                        :model-value="client.readerPrefs.showThumbnails"
                        @update:model-value="(v) => (client.readerPrefs.showThumbnails = v)"
                      />
                    </div>

                    <div class="flex items-center justify-between gap-4">
                      <div class="flex flex-col gap-0.5 min-w-0">
                        <span class="text-sm font-medium text-foreground">打开文章时自动标记已读</span>
                      </div>
                      <Switch
                        :model-value="client.readerPrefs.markReadOnOpen"
                        @update:model-value="(v) => (client.readerPrefs.markReadOnOpen = v)"
                      />
                    </div>
                  </div>
                </Card>
              </div>

              <!-- Plugins -->
              <PluginsView v-else-if="activeSection === 'plugins'" embedded />

              <!-- OPML -->
              <OpmlView v-else-if="activeSection === 'opml'" embedded />

              <!-- Open Protocols -->
              <div v-else-if="activeSection === 'protocols'" class="flex flex-col gap-4">
                <Card class="p-5 flex flex-col gap-4">
                  <div class="flex items-center justify-between gap-2">
                    <h3 class="text-sm font-semibold text-foreground">XRSS</h3>
                    <Badge variant="secondary">Active</Badge>
                  </div>

                  <div class="flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-1.5 min-w-0">
                    <code :title="origin" class="flex-1 min-w-0 truncate font-mono text-xs text-foreground">
                      {{ origin }}
                    </code>
                    <Button
                      variant="ghost"
                      size="icon-xs"
                      :title="t('settings.copy')"
                      :aria-label="t('settings.copy')"
                      @click="copyText(origin)"
                    >
                      <LuCopy class="size-3.5" />
                    </Button>
                  </div>

                  <Separator />

                  <div class="flex items-center justify-between gap-2">
                    <span class="text-sm font-medium text-foreground">{{ t('settings.tabApiKeys') }}</span>
                    <Button variant="secondary" size="sm" @click="openCreateApiKey">
                      <LuPlus class="size-3.5" />
                      {{ t('settings.createApiKey') }}
                    </Button>
                  </div>

                  <div v-if="apiKeys.length" class="flex flex-col gap-2">
                    <div
                      v-for="key in apiKeys"
                      :key="key.id"
                      class="flex items-center gap-2 rounded-md border border-border bg-muted/40 px-3 py-1.5 min-w-0"
                    >
                      <Badge v-if="key.description.trim()" variant="outline" class="max-w-28 truncate">
                        {{ key.description }}
                      </Badge>
                      <code :title="key.token" class="flex-1 min-w-0 truncate font-mono text-xs text-primary">
                        {{ key.token }}
                      </code>
                      <div class="flex items-center gap-0.5 shrink-0">
                        <Button
                          variant="ghost"
                          size="icon-xs"
                          :title="t('settings.copy')"
                          :aria-label="t('settings.copy')"
                          @click="copyText(key.token)"
                        >
                          <LuCopy class="size-3.5" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon-xs"
                          :title="t('feeds.edit')"
                          :aria-label="t('feeds.edit')"
                          @click="openEditApiKey(key)"
                        >
                          <LuPencil class="size-3.5" />
                        </Button>
                        <Button
                          variant="ghost"
                          size="icon-xs"
                          :title="t('common.delete')"
                          :aria-label="t('common.delete')"
                          @click="handleDeleteApiKey(key.id)"
                        >
                          <LuTrash2 class="size-3.5 text-destructive" />
                        </Button>
                      </div>
                    </div>
                  </div>
                  <p v-else class="text-xs text-muted-foreground">{{ t('settings.noApiKeys') }}</p>
                </Card>

                <Card class="p-5 flex flex-col gap-3">
                  <div class="flex items-center justify-between gap-2">
                    <h3 class="text-sm font-semibold text-foreground">Fever API</h3>
                    <Badge variant="secondary">Active</Badge>
                  </div>
                  <div class="flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-1.5 min-w-0">
                    <code :title="`${origin}/fever/`" class="flex-1 min-w-0 truncate font-mono text-xs text-foreground">
                      {{ origin }}/fever/
                    </code>
                    <Button
                      variant="ghost"
                      size="icon-xs"
                      :title="t('settings.copy')"
                      :aria-label="t('settings.copy')"
                      @click="copyText(`${origin}/fever/`)"
                    >
                      <LuCopy class="size-3.5" />
                    </Button>
                  </div>
                  <div
                    v-if="overview?.protocols.fever.api_key"
                    class="flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-1.5 min-w-0"
                  >
                    <code
                      :title="overview.protocols.fever.api_key"
                      class="flex-1 min-w-0 truncate font-mono text-xs text-primary"
                    >
                      {{ overview.protocols.fever.api_key }}
                    </code>
                    <Button
                      variant="ghost"
                      size="icon-xs"
                      :title="t('settings.copy')"
                      :aria-label="t('settings.copy')"
                      @click="copyText(overview.protocols.fever.api_key!)"
                    >
                      <LuCopy class="size-3.5" />
                    </Button>
                  </div>
                </Card>

                <Card class="p-5 flex flex-col gap-3">
                  <div class="flex items-center justify-between gap-2">
                    <h3 class="text-sm font-semibold text-foreground">Google Reader API</h3>
                    <Badge variant="secondary">Active</Badge>
                  </div>
                  <div class="flex items-center gap-2 rounded-md border border-border bg-muted/50 px-3 py-1.5 min-w-0">
                    <code :title="origin" class="flex-1 min-w-0 truncate font-mono text-xs text-foreground">
                      {{ origin }}
                    </code>
                    <Button
                      variant="ghost"
                      size="icon-xs"
                      :title="t('settings.copy')"
                      :aria-label="t('settings.copy')"
                      @click="copyText(origin)"
                    >
                      <LuCopy class="size-3.5" />
                    </Button>
                  </div>
                </Card>
              </div>

              <!-- Users (Admin) -->
              <div v-else-if="activeSection === 'users' && auth.isAdmin" class="flex flex-col gap-4">
                <div class="flex items-center justify-between gap-3">
                  <h2 class="text-base font-semibold text-foreground">{{ t('settings.usersTitle') }}</h2>
                  <Button size="sm" @click="createUserOpen = true">
                    <LuPlus class="size-3.5" />
                    {{ t('settings.createUser') }}
                  </Button>
                </div>

                <div class="flex flex-col gap-2.5">
                  <Card
                    v-for="u in users"
                    :key="u.id"
                    class="flex items-center justify-between gap-3 p-4"
                  >
                    <div class="flex items-center gap-3 min-w-0">
                      <span class="flex size-9 shrink-0 items-center justify-center rounded-full bg-secondary text-foreground">
                        <LuUsers class="size-4" />
                      </span>
                      <div class="min-w-0">
                        <div class="truncate text-sm font-medium text-foreground">
                          {{ u.display_name }}
                          <span class="text-muted-foreground font-normal">(@{{ u.username }})</span>
                        </div>
                        <div class="mt-0.5 text-xs text-muted-foreground">
                          {{ u.is_admin ? t('settings.roleAdmin') : t('settings.roleUser') }}
                          ·
                          {{ u.is_active ? t('settings.statusActive') : t('settings.statusDisabled') }}
                        </div>
                      </div>
                    </div>

                    <Button
                      variant="ghost"
                      size="icon-sm"
                      :disabled="u.id === auth.user?.id"
                      :title="t('common.delete')"
                      :aria-label="t('common.delete')"
                      @click="handleDeleteUser(u)"
                    >
                      <LuTrash2 class="size-4 text-destructive" />
                    </Button>
                  </Card>
                </div>
              </div>

              <!-- Overview -->
              <div v-else-if="activeSection === 'overview'" class="flex flex-col gap-4">
                <Card v-if="auth.user" class="flex items-center justify-between gap-3 p-4">
                  <div class="min-w-0">
                    <div class="truncate text-sm font-semibold text-foreground">
                      {{ auth.user.display_name || auth.user.username }}
                    </div>
                    <div class="mt-0.5 truncate text-xs text-muted-foreground">
                      @{{ auth.user.username }} · {{ auth.isAdmin ? t('settings.roleAdmin') : t('settings.roleUser') }}
                    </div>
                  </div>
                  <Button variant="destructive" size="sm" @click="handleLogout">
                    <LuLogOut class="size-3.5" />
                    {{ t('nav.logout') }}
                  </Button>
                </Card>

                <div v-if="overview" class="grid grid-cols-2 sm:grid-cols-3 gap-3">
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.version') }}</div>
                    <div class="mt-1 text-xl font-semibold tracking-tight text-foreground">
                      v{{ overview.version }}
                    </div>
                  </Card>
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.pollingInterval') }}</div>
                    <div class="mt-1 text-xl font-semibold tracking-tight text-foreground">
                      {{ Math.round(overview.polling_interval_secs / 60) }}m
                    </div>
                  </Card>
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.totalFeeds') }}</div>
                    <div class="mt-1 text-xl font-semibold tracking-tight text-foreground">
                      {{ overview.feeds_count }}
                    </div>
                  </Card>
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.erroredFeeds') }}</div>
                    <div
                      class="mt-1 text-xl font-semibold tracking-tight"
                      :class="overview.errored_feeds_count > 0 ? 'text-destructive' : 'text-foreground'"
                    >
                      {{ overview.errored_feeds_count }}
                    </div>
                  </Card>
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.unreadEntries') }}</div>
                    <div class="mt-1 text-xl font-semibold tracking-tight text-primary">
                      {{ overview.unread_entries_count }}
                    </div>
                  </Card>
                  <Card class="p-4">
                    <div class="text-xs text-muted-foreground">{{ t('settings.readEntries') }}</div>
                    <div class="mt-1 text-xl font-semibold tracking-tight text-foreground">
                      {{ overview.read_entries_count }}
                    </div>
                  </Card>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />

    <!-- Create API Key Dialog -->
    <Dialog
      :open="createKeyOpen"
      :title="t('settings.createApiKey')"
      content-class="max-w-md"
      @close="createKeyOpen = false"
    >
      <Field
        v-model="newKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleCreateApiKey"
      />
      <template #footer>
        <Button variant="ghost" size="sm" @click="createKeyOpen = false">
          {{ t('common.cancel') }}
        </Button>
        <Button size="sm" :disabled="creatingKey" @click="handleCreateApiKey">
          {{ t('settings.createApiKey') }}
        </Button>
      </template>
    </Dialog>

    <!-- Edit API Key Tag Dialog -->
    <Dialog
      :open="editingKey !== null"
      :title="t('settings.editApiKey')"
      content-class="max-w-md"
      @close="editingKey = null"
    >
      <Field
        v-model="editKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleSaveApiKeyEdit"
      />
      <template #footer>
        <Button variant="ghost" size="sm" @click="editingKey = null">
          {{ t('common.cancel') }}
        </Button>
        <Button size="sm" :disabled="savingKeyEdit" @click="handleSaveApiKeyEdit">
          {{ t('common.save') }}
        </Button>
      </template>
    </Dialog>

    <!-- Create User Dialog -->
    <Dialog
      :open="createUserOpen"
      :title="t('settings.createUser')"
      content-class="max-w-md"
      @close="createUserOpen = false"
    >
      <div class="flex flex-col gap-3.5">
        <Field v-model="userForm.username" :label="t('auth.username')" />
        <Field v-model="userForm.display_name" :label="t('auth.displayName')" />
        <Field v-model="userForm.password" type="password" :label="t('auth.password')" />
        <div class="flex items-center justify-between gap-4 pt-1">
          <span class="text-sm font-medium text-foreground">{{ t('settings.roleAdmin') }}</span>
          <Switch v-model="userForm.is_admin" />
        </div>
      </div>
      <template #footer>
        <Button variant="ghost" size="sm" @click="createUserOpen = false">
          {{ t('common.cancel') }}
        </Button>
        <Button size="sm" :disabled="savingUser" @click="handleCreateUser">
          {{ t('common.save') }}
        </Button>
      </template>
    </Dialog>
  </div>
</template>
