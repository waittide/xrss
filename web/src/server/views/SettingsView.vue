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
  MdButton,
  MdCard,
  MdDialog,
  MdIconButton,
  MdSelect,
  MdSlider,
  MdSwitch,
  MdTextField,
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
    '<p>Material Design 3 emphasizes clean hierarchy, generous breathing room, and calm reading ergonomics. 优良的排版让长文阅读如翻阅纸质杂志般从容。</p>'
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
  <div class="h-dvh w-full flex flex-col md:flex-row overflow-hidden bg-surface text-on-surface select-text">
    <!-- Persistent Desktop Left Filter Rail (Option A) -->
    <DesktopFilterRail
      :settings-open="true"
      @select-filter="handleRailFilter"
      @open-subscribe="subscribeModalOpen = true"
      @toggle-settings="router.push({ name: 'home' })"
    />

    <section class="flex-1 min-w-0 min-h-0 flex flex-col overflow-hidden">
      <!-- Compact Top App Bar (< md only; Expanded >= 840px uses persistent left rail) -->
      <header
        class="flex md:hidden items-center justify-between gap-2 min-h-14 px-3 pt-[calc(0.25rem+var(--safe-area-top))] shrink-0 select-none transition-colors duration-150"
        :class="isScrolled ? 'bg-surface-container' : 'bg-surface'"
      >
        <div class="flex items-center gap-1.5 min-w-0">
          <MdIconButton
            :title="t('common.back')"
            @click="handleTopBack"
          >
            <LuArrowLeft class="size-5" />
          </MdIconButton>
          <span class="text-title-large font-medium text-on-surface truncate">
            {{ mobileShowDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
          </span>
        </div>
      </header>

      <!-- Scrollable Content Container -->
      <div
        class="flex-1 min-h-0 overflow-y-auto px-4 pb-[max(2rem,var(--safe-area-bottom))] pt-2 md:pt-[calc(1.5rem+var(--safe-area-top))] sm:px-6 lg:px-8"
        @scroll.capture="onContentScroll"
      >
        <div class="w-full max-w-6xl mx-auto">
          <!-- MD3 Single-Level List-Detail Grid -->
          <div class="grid grid-cols-1 gap-4 sm:gap-6 md:grid-cols-[200px_minmax(0,1fr)] lg:grid-cols-[224px_minmax(0,1fr)] md:gap-7 lg:gap-8">
          <!-- Left List Pane -->
          <nav
            :aria-label="t('settings.title')"
            class="md:sticky md:top-2 md:self-start select-none"
            :class="mobileShowDetail ? 'hidden md:block' : 'block'"
          >
            <!-- Mobile Spliced Group (< 840px) -->
            <div class="divide-y divide-outline-variant/25 overflow-hidden rounded-corner-xl bg-surface-container-low md:hidden">
              <button
                v-for="item in visibleSections"
                :key="`mobile-${item.id}`"
                type="button"
                class="flex h-13 w-full cursor-pointer items-center gap-3 px-4 text-left transition-colors text-on-surface hover:bg-surface-container"
                @click="selectSection(item.id)"
              >
                <component
                  :is="item.icon"
                  class="size-5 shrink-0 text-primary"
                  aria-hidden="true"
                />
                <span class="text-body-large min-w-0 flex-1 truncate">
                  {{ t(item.labelKey) }}
                </span>
                <LuChevronRight class="size-4 shrink-0 text-on-surface-variant" aria-hidden="true" />
              </button>
            </div>

            <!-- Desktop Vertical Rail (>= 840px) -->
            <div class="hidden flex-col gap-1 md:flex">
              <button
                v-for="item in visibleSections"
                :key="item.id"
                type="button"
                :aria-current="activeSection === item.id ? 'page' : undefined"
                class="flex h-11 w-full cursor-pointer items-center gap-3 rounded-corner-full px-4 text-left text-label-large transition-colors"
                :class="
                  activeSection === item.id
                    ? 'bg-secondary-container font-medium text-on-secondary-container'
                    : 'text-on-surface-variant hover:bg-surface-container-high/60 hover:text-on-surface'
                "
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="size-4.5 shrink-0" />
                <span class="truncate">{{ t(item.labelKey) }}</span>
              </button>
            </div>
          </nav>

          <!-- Right Detail Pane -->
          <div
            class="min-w-0 flex-col gap-4"
            :class="mobileShowDetail ? 'flex' : 'hidden md:flex'"
          >
            <!-- Appearance Section -->
            <AppearancePanel v-if="activeSection === 'appearance'" />

            <!-- Reading Section -->
            <div v-else-if="activeSection === 'reading'" class="flex flex-col gap-4">
              <MdCard
                variant="filled"
                padding="lg"
                class="rounded-corner-xl border border-outline-variant/40 bg-surface-container-low"
              >
                <div class="text-label-medium text-primary mb-2">实时预览</div>
                <div :style="previewStyle" class="flex flex-col gap-3 text-on-surface">
                  <h3 class="text-[1.25em] font-semibold leading-snug">阅读排版预览</h3>
                  <!-- eslint-disable-next-line vue/no-v-html -->
                  <div class="text-on-surface/90" v-html="previewBodyHtml" />
                  <div
                    class="w-full h-24 overflow-hidden bg-gradient-to-br from-primary-container via-secondary-container to-tertiary-container/80 flex items-end justify-between px-4 py-3 border border-outline-variant/25 transition-[border-radius] duration-150"
                    :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                  >
                    <span class="text-label-medium text-on-primary-container/90 font-medium">
                      正文图片圆角预览
                    </span>
                    <span class="text-label-small text-on-primary-container/75">
                      {{ client.readerPrefs.imageBorderRadius }}px
                    </span>
                  </div>
                </div>
              </MdCard>

              <MdCard variant="filled" padding="lg" class="flex flex-col gap-5">
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <MdSelect
                    :model-value="client.readerPrefs.fontFamily"
                    label="正文字体"
                    searchable
                    :search-placeholder="t('settings.searchFonts')"
                    :options="fontOptions"
                    @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                  />

                  <MdSelect
                    :model-value="client.readerPrefs.maxWidth"
                    label="栏宽"
                    :options="widthOptions"
                    @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                  />
                </div>

                <MdSlider
                  :model-value="client.readerPrefs.fontSize"
                  label="字号"
                  :value-label="`${client.readerPrefs.fontSize}px`"
                  :min="14"
                  :max="24"
                  :step="1"
                  @update:model-value="(v) => (client.readerPrefs.fontSize = v)"
                />

                <MdSlider
                  :model-value="client.readerPrefs.lineHeight"
                  label="行高"
                  :value-label="client.readerPrefs.lineHeight.toFixed(1)"
                  :min="1.4"
                  :max="2.2"
                  :step="0.1"
                  @update:model-value="(v) => (client.readerPrefs.lineHeight = v)"
                />

                <MdSlider
                  :model-value="client.readerPrefs.imageBorderRadius"
                  label="图片圆角"
                  :value-label="`${client.readerPrefs.imageBorderRadius}px`"
                  :min="0"
                  :max="32"
                  :step="2"
                  @update:model-value="(v) => (client.readerPrefs.imageBorderRadius = v)"
                />

                <div class="flex flex-col gap-3 pt-2 border-t border-outline-variant/30">
                  <MdSwitch
                    :model-value="client.readerPrefs.bionicReading"
                    label="仿生阅读"
                    description="自动加粗英文词首字母以提升扫读速度"
                    @update:model-value="(v) => (client.readerPrefs.bionicReading = v)"
                  />
                  <MdSwitch
                    :model-value="client.readerPrefs.showThumbnails"
                    label="文章列表缩略图"
                    description="在文章流卡片右侧显示首图预览"
                    @update:model-value="(v) => (client.readerPrefs.showThumbnails = v)"
                  />
                  <MdSwitch
                    :model-value="client.readerPrefs.markReadOnOpen"
                    label="打开文章时自动标记已读"
                    @update:model-value="(v) => (client.readerPrefs.markReadOnOpen = v)"
                  />
                </div>
              </MdCard>
            </div>

            <!-- Plugins Section -->
            <PluginsView v-else-if="activeSection === 'plugins'" embedded />

            <!-- OPML Section -->
            <OpmlView v-else-if="activeSection === 'opml'" embedded />

            <!-- Open Protocols Section -->
            <div v-else-if="activeSection === 'protocols'" class="flex flex-col gap-4">
              <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
                <div class="flex items-center justify-between">
                  <h3 class="text-title-medium text-on-surface">XRSS</h3>
                  <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
                    Active
                  </span>
                </div>
                <div class="flex items-center gap-2.5 px-3.5 py-2 rounded-corner-md bg-surface-container-low min-w-0">
                  <code :title="origin" class="text-body-small text-on-surface truncate flex-1 min-w-0">{{ origin }}</code>
                  <MdIconButton class="shrink-0" :title="t('settings.copy')" @click="copyText(origin)">
                    <LuCopy class="size-4" />
                  </MdIconButton>
                </div>

                <!-- Merged API Keys section -->
                <div class="border-t border-outline-variant/40 pt-3 mt-1 flex flex-col gap-2.5">
                  <div class="flex items-center justify-between gap-2">
                    <span class="text-title-small text-on-surface">{{ t('settings.tabApiKeys') }}</span>
                    <MdButton variant="tonal" size="sm" @click="openCreateApiKey">
                      <LuPlus class="size-4" />
                      <span>{{ t('settings.createApiKey') }}</span>
                    </MdButton>
                  </div>

                  <div v-if="apiKeys.length" class="flex flex-col gap-2">
                    <div
                      v-for="key in apiKeys"
                      :key="key.id"
                      class="flex items-center gap-2.5 px-3.5 py-2 rounded-corner-md bg-surface-container-low min-w-0"
                    >
                      <span
                        v-if="key.description.trim()"
                        :title="key.description"
                        class="px-2 py-0.5 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-small font-medium shrink-0 max-w-28 truncate"
                      >
                        {{ key.description }}
                      </span>
                      <code
                        :title="key.token"
                        class="text-body-small text-primary truncate flex-1 min-w-0"
                      >
                        {{ key.token }}
                      </code>
                      <div class="flex items-center gap-0.5 shrink-0">
                        <MdIconButton :title="t('settings.copy')" @click="copyText(key.token)">
                          <LuCopy class="size-4" />
                        </MdIconButton>
                        <MdIconButton :title="t('feeds.edit')" @click="openEditApiKey(key)">
                          <LuPencil class="size-4" />
                        </MdIconButton>
                        <MdIconButton :title="t('common.delete')" @click="handleDeleteApiKey(key.id)">
                          <LuTrash2 class="size-4 text-error" />
                        </MdIconButton>
                      </div>
                    </div>
                  </div>
                  <p v-else class="text-body-small text-on-surface-variant">{{ t('settings.noApiKeys') }}</p>
                </div>
              </MdCard>

              <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
                <div class="flex items-center justify-between">
                  <h3 class="text-title-medium text-on-surface">Fever API</h3>
                  <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
                    Active
                  </span>
                </div>
                <div class="flex items-center gap-2.5 px-3.5 py-2 rounded-corner-md bg-surface-container-low min-w-0">
                  <code :title="`${origin}/fever/`" class="text-body-small text-on-surface truncate flex-1 min-w-0">{{ origin }}/fever/</code>
                  <MdIconButton class="shrink-0" :title="t('settings.copy')" @click="copyText(`${origin}/fever/`)">
                    <LuCopy class="size-4" />
                  </MdIconButton>
                </div>
                <div
                  v-if="overview?.protocols.fever.api_key"
                  class="flex items-center gap-2.5 px-3.5 py-2 rounded-corner-md bg-surface-container-low min-w-0"
                >
                  <code
                    :title="overview.protocols.fever.api_key"
                    class="text-body-small text-primary truncate flex-1 min-w-0"
                  >
                    {{ overview.protocols.fever.api_key }}
                  </code>
                  <MdIconButton
                    class="shrink-0"
                    :title="t('settings.copy')"
                    @click="copyText(overview.protocols.fever.api_key!)"
                  >
                    <LuCopy class="size-4" />
                  </MdIconButton>
                </div>
              </MdCard>

              <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
                <div class="flex items-center justify-between">
                  <h3 class="text-title-medium text-on-surface">Google Reader API</h3>
                  <span class="px-2.5 py-1 rounded-corner-full bg-success-container text-on-success-container text-label-small">
                    Active
                  </span>
                </div>
                <div class="flex items-center gap-2.5 px-3.5 py-2 rounded-corner-md bg-surface-container-low min-w-0">
                  <code :title="origin" class="text-body-small text-on-surface truncate flex-1 min-w-0">{{ origin }}</code>
                  <MdIconButton class="shrink-0" :title="t('settings.copy')" @click="copyText(origin)">
                    <LuCopy class="size-4" />
                  </MdIconButton>
                </div>
              </MdCard>
            </div>

            <!-- Users Section (Admin) -->
            <div v-else-if="activeSection === 'users' && auth.isAdmin" class="flex flex-col gap-4">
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

            <!-- About & System Overview Section -->
            <div v-else-if="activeSection === 'overview'" class="flex flex-col gap-4">
              <MdCard v-if="auth.user" variant="filled" padding="lg" class="flex items-center justify-between gap-3">
                <div class="min-w-0">
                  <div class="text-title-medium text-on-surface truncate">
                    {{ auth.user.display_name || auth.user.username }}
                  </div>
                  <div class="text-body-small text-on-surface-variant truncate">
                    @{{ auth.user.username }} · {{ auth.isAdmin ? t('settings.roleAdmin') : t('settings.roleUser') }}
                  </div>
                </div>
                <MdButton variant="tonal" tone="danger" size="sm" @click="handleLogout">
                  <LuLogOut class="size-4" />
                  <span>{{ t('nav.logout') }}</span>
                </MdButton>
              </MdCard>

              <div v-if="overview" class="grid grid-cols-2 sm:grid-cols-3 gap-3.5">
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
          </div>
        </div>
      </div>
      </div>
    </section>

    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />

    <!-- Create API Key Dialog -->
    <MdDialog :open="createKeyOpen" :title="t('settings.createApiKey')" @close="createKeyOpen = false">
      <MdTextField
        v-model="newKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleCreateApiKey"
      />
      <template #actions>
        <MdButton variant="text" @click="createKeyOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="creatingKey" @click="handleCreateApiKey">{{ t('settings.createApiKey') }}</MdButton>
      </template>
    </MdDialog>

    <!-- Edit API Key Tag Dialog -->
    <MdDialog :open="editingKey !== null" :title="t('settings.editApiKey')" @close="editingKey = null">
      <MdTextField
        v-model="editKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleSaveApiKeyEdit"
      />
      <template #actions>
        <MdButton variant="text" @click="editingKey = null">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="savingKeyEdit" @click="handleSaveApiKeyEdit">{{ t('common.save') }}</MdButton>
      </template>
    </MdDialog>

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
