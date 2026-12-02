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
import { MdSelect, MdTextField } from '@/components/ui'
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

function readSliderNum(ev: Event, fallback: number): number {
  const v = Number((ev.target as { value?: number }).value)
  return Number.isFinite(v) ? v : fallback
}

function readChecked(ev: Event): boolean {
  return Boolean((ev.target as { checked?: boolean }).checked)
}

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
  <div class="settings-shell">
    <DesktopFilterRail
      :settings-open="true"
      @select-filter="handleRailFilter"
      @open-subscribe="subscribeModalOpen = true"
      @toggle-settings="router.push({ name: 'home' })"
    />

    <section class="settings-main">
      <header class="compact-header" :class="{ 'is-scrolled': isScrolled }">
        <div class="compact-header-inner">
          <m3e-icon-button
            :title="t('common.back')"
            :aria-label="t('common.back')"
            @click="handleTopBack"
          >
            <LuArrowLeft class="icon-md" />
          </m3e-icon-button>
          <span class="md-title-large compact-title">
            {{ mobileShowDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
          </span>
        </div>
      </header>

      <div class="settings-scroll" @scroll.capture="onContentScroll">
        <div class="settings-container">
          <div class="settings-layout">
            <!-- Left Navigation -->
            <nav
              :aria-label="t('settings.title')"
              class="settings-nav"
              :class="{ 'is-hidden-compact': mobileShowDetail }"
            >
              <div class="compact-nav-list">
                <button
                  v-for="item in visibleSections"
                  :key="`mobile-${item.id}`"
                  type="button"
                  class="compact-nav-row"
                  @click="selectSection(item.id)"
                >
                  <component :is="item.icon" class="icon-md is-primary" aria-hidden="true" />
                  <span class="md-body-large nav-label">{{ t(item.labelKey) }}</span>
                  <LuChevronRight class="icon-sm nav-arrow" aria-hidden="true" />
                </button>
              </div>

              <div class="expanded-nav-list">
                <button
                  v-for="item in visibleSections"
                  :key="item.id"
                  type="button"
                  :aria-current="activeSection === item.id ? 'page' : undefined"
                  class="expanded-nav-btn md-label-large"
                  :class="{ 'is-active': activeSection === item.id }"
                  @click="selectSection(item.id)"
                >
                  <component :is="item.icon" class="icon-sm" />
                  <span class="nav-label">{{ t(item.labelKey) }}</span>
                </button>
              </div>
            </nav>

            <!-- Right Detail Pane -->
            <div class="settings-detail" :class="{ 'is-visible-compact': mobileShowDetail }">
              <AppearancePanel v-if="activeSection === 'appearance'" />

              <!-- Reading -->
              <div v-else-if="activeSection === 'reading'" class="detail-stack">
                <m3e-card variant="outlined" class="settings-card">
                  <div slot="content" class="card-stack">
                    <div class="md-label-medium is-primary">实时预览</div>
                    <div :style="previewStyle" class="preview-box">
                      <h3 class="preview-heading">阅读排版预览</h3>
                      <!-- eslint-disable-next-line vue/no-v-html -->
                      <div class="preview-body" v-html="previewBodyHtml" />
                      <div
                        class="preview-image-demo"
                        :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                      >
                        <span class="md-label-medium preview-img-label">正文图片圆角预览</span>
                        <span class="md-label-small preview-img-val">
                          {{ client.readerPrefs.imageBorderRadius }}px
                        </span>
                      </div>
                    </div>
                  </div>
                </m3e-card>

                <m3e-card variant="filled" class="settings-card">
                  <div slot="content" class="card-stack">
                    <div class="grid-2">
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

                    <div class="slider-group">
                      <div class="slider-header md-label-large">
                        <span class="slider-label">字号</span>
                        <span class="slider-val">{{ client.readerPrefs.fontSize }}px</span>
                      </div>
                      <m3e-slider :min="14" :max="24" :step="1" labelled size="small" class="full-slider">
                        <m3e-slider-thumb
                          aria-label="字号"
                          :value="client.readerPrefs.fontSize"
                          @input="(e: Event) => (client.readerPrefs.fontSize = readSliderNum(e, client.readerPrefs.fontSize))"
                        />
                      </m3e-slider>
                    </div>

                    <div class="slider-group">
                      <div class="slider-header md-label-large">
                        <span class="slider-label">行高</span>
                        <span class="slider-val">{{ client.readerPrefs.lineHeight.toFixed(1) }}</span>
                      </div>
                      <m3e-slider :min="1.4" :max="2.2" :step="0.1" labelled size="small" class="full-slider">
                        <m3e-slider-thumb
                          aria-label="行高"
                          :value="client.readerPrefs.lineHeight"
                          @input="(e: Event) => (client.readerPrefs.lineHeight = readSliderNum(e, client.readerPrefs.lineHeight))"
                        />
                      </m3e-slider>
                    </div>

                    <div class="slider-group">
                      <div class="slider-header md-label-large">
                        <span class="slider-label">图片圆角</span>
                        <span class="slider-val">{{ client.readerPrefs.imageBorderRadius }}px</span>
                      </div>
                      <m3e-slider :min="0" :max="32" :step="2" labelled size="small" class="full-slider">
                        <m3e-slider-thumb
                          aria-label="图片圆角"
                          :value="client.readerPrefs.imageBorderRadius"
                          @input="(e: Event) => (client.readerPrefs.imageBorderRadius = readSliderNum(e, client.readerPrefs.imageBorderRadius))"
                        />
                      </m3e-slider>
                    </div>

                    <m3e-divider />

                    <div class="switches-stack">
                      <label class="switch-row">
                        <span class="switch-text">
                          <span class="md-body-large switch-title">仿生阅读</span>
                          <span class="md-body-small switch-desc">自动加粗英文词首字母以提升扫读速度</span>
                        </span>
                        <m3e-switch
                          icons="selected"
                          :checked="client.readerPrefs.bionicReading"
                          @change="(e: Event) => (client.readerPrefs.bionicReading = readChecked(e))"
                        />
                      </label>

                      <label class="switch-row">
                        <span class="switch-text">
                          <span class="md-body-large switch-title">文章列表缩略图</span>
                          <span class="md-body-small switch-desc">在文章流卡片右侧显示首图预览</span>
                        </span>
                        <m3e-switch
                          icons="selected"
                          :checked="client.readerPrefs.showThumbnails"
                          @change="(e: Event) => (client.readerPrefs.showThumbnails = readChecked(e))"
                        />
                      </label>

                      <label class="switch-row">
                        <span class="switch-text">
                          <span class="md-body-large switch-title">打开文章时自动标记已读</span>
                        </span>
                        <m3e-switch
                          icons="selected"
                          :checked="client.readerPrefs.markReadOnOpen"
                          @change="(e: Event) => (client.readerPrefs.markReadOnOpen = readChecked(e))"
                        />
                      </label>
                    </div>
                  </div>
                </m3e-card>
              </div>

              <!-- Plugins -->
              <PluginsView v-else-if="activeSection === 'plugins'" embedded />

              <!-- OPML -->
              <OpmlView v-else-if="activeSection === 'opml'" embedded />

              <!-- Open Protocols -->
              <div v-else-if="activeSection === 'protocols'" class="detail-stack">
                <m3e-card variant="filled" class="settings-card">
                  <div slot="content" class="card-stack">
                    <div class="protocol-head">
                      <h3 class="md-title-medium card-heading">XRSS</h3>
                      <span class="status-pill md-label-small">Active</span>
                    </div>
                    <div class="code-row">
                      <code :title="origin" class="code-text md-body-small">{{ origin }}</code>
                      <m3e-icon-button
                        size="small"
                        :title="t('settings.copy')"
                        :aria-label="t('settings.copy')"
                        @click="copyText(origin)"
                      >
                        <LuCopy class="icon-sm" />
                      </m3e-icon-button>
                    </div>

                    <m3e-divider />

                    <div class="apikeys-head">
                      <span class="md-title-small card-heading">{{ t('settings.tabApiKeys') }}</span>
                      <m3e-button variant="tonal" size="small" @click="openCreateApiKey">
                        <LuPlus slot="icon" class="icon-sm" />
                        {{ t('settings.createApiKey') }}
                      </m3e-button>
                    </div>

                    <div v-if="apiKeys.length" class="apikeys-list">
                      <div v-for="key in apiKeys" :key="key.id" class="code-row">
                        <span
                          v-if="key.description.trim()"
                          :title="key.description"
                          class="key-tag md-label-small"
                        >
                          {{ key.description }}
                        </span>
                        <code :title="key.token" class="code-text is-primary md-body-small">
                          {{ key.token }}
                        </code>
                        <div class="row-actions">
                          <m3e-icon-button
                            size="small"
                            :title="t('settings.copy')"
                            :aria-label="t('settings.copy')"
                            @click="copyText(key.token)"
                          >
                            <LuCopy class="icon-sm" />
                          </m3e-icon-button>
                          <m3e-icon-button
                            size="small"
                            :title="t('feeds.edit')"
                            :aria-label="t('feeds.edit')"
                            @click="openEditApiKey(key)"
                          >
                            <LuPencil class="icon-sm" />
                          </m3e-icon-button>
                          <m3e-icon-button
                            size="small"
                            :title="t('common.delete')"
                            :aria-label="t('common.delete')"
                            @click="handleDeleteApiKey(key.id)"
                          >
                            <LuTrash2 class="icon-sm is-danger" />
                          </m3e-icon-button>
                        </div>
                      </div>
                    </div>
                    <p v-else class="md-body-small empty-hint">{{ t('settings.noApiKeys') }}</p>
                  </div>
                </m3e-card>

                <m3e-card variant="filled" class="settings-card">
                  <div slot="content" class="card-stack">
                    <div class="protocol-head">
                      <h3 class="md-title-medium card-heading">Fever API</h3>
                      <span class="status-pill md-label-small">Active</span>
                    </div>
                    <div class="code-row">
                      <code :title="`${origin}/fever/`" class="code-text md-body-small">{{ origin }}/fever/</code>
                      <m3e-icon-button
                        size="small"
                        :title="t('settings.copy')"
                        :aria-label="t('settings.copy')"
                        @click="copyText(`${origin}/fever/`)"
                      >
                        <LuCopy class="icon-sm" />
                      </m3e-icon-button>
                    </div>
                    <div v-if="overview?.protocols.fever.api_key" class="code-row">
                      <code
                        :title="overview.protocols.fever.api_key"
                        class="code-text is-primary md-body-small"
                      >
                        {{ overview.protocols.fever.api_key }}
                      </code>
                      <m3e-icon-button
                        size="small"
                        :title="t('settings.copy')"
                        :aria-label="t('settings.copy')"
                        @click="copyText(overview.protocols.fever.api_key!)"
                      >
                        <LuCopy class="icon-sm" />
                      </m3e-icon-button>
                    </div>
                  </div>
                </m3e-card>

                <m3e-card variant="filled" class="settings-card">
                  <div slot="content" class="card-stack">
                    <div class="protocol-head">
                      <h3 class="md-title-medium card-heading">Google Reader API</h3>
                      <span class="status-pill md-label-small">Active</span>
                    </div>
                    <div class="code-row">
                      <code :title="origin" class="code-text md-body-small">{{ origin }}</code>
                      <m3e-icon-button
                        size="small"
                        :title="t('settings.copy')"
                        :aria-label="t('settings.copy')"
                        @click="copyText(origin)"
                      >
                        <LuCopy class="icon-sm" />
                      </m3e-icon-button>
                    </div>
                  </div>
                </m3e-card>
              </div>

              <!-- Users (Admin) -->
              <div v-else-if="activeSection === 'users' && auth.isAdmin" class="detail-stack">
                <div class="section-bar">
                  <h2 class="md-title-large card-heading">{{ t('settings.usersTitle') }}</h2>
                  <m3e-button variant="filled" size="small" @click="createUserOpen = true">
                    <LuPlus slot="icon" class="icon-sm" />
                    {{ t('settings.createUser') }}
                  </m3e-button>
                </div>

                <div class="users-list">
                  <m3e-card v-for="u in users" :key="u.id" variant="filled" class="settings-card">
                    <div slot="content" class="user-row">
                      <div class="user-left">
                        <div class="user-avatar">
                          <LuUsers class="icon-md" />
                        </div>
                        <div class="user-info">
                          <div class="md-title-small user-name">
                            {{ u.display_name }} <span class="user-handle">(@{{ u.username }})</span>
                          </div>
                          <div class="md-label-small user-meta">
                            <span>{{ u.is_admin ? t('settings.roleAdmin') : t('settings.roleUser') }}</span>
                            <span>· {{ u.is_active ? t('settings.statusActive') : t('settings.statusDisabled') }}</span>
                          </div>
                        </div>
                      </div>
                      <m3e-icon-button
                        size="small"
                        :disabled="u.id === auth.user?.id"
                        :title="t('common.delete')"
                        :aria-label="t('common.delete')"
                        @click="handleDeleteUser(u)"
                      >
                        <LuTrash2 class="icon-sm is-danger" />
                      </m3e-icon-button>
                    </div>
                  </m3e-card>
                </div>
              </div>

              <!-- Overview -->
              <div v-else-if="activeSection === 'overview'" class="detail-stack">
                <m3e-card v-if="auth.user" variant="filled" class="settings-card">
                  <div slot="content" class="profile-row">
                    <div class="min-w-0">
                      <div class="md-title-medium card-heading truncate">
                        {{ auth.user.display_name || auth.user.username }}
                      </div>
                      <div class="md-body-small card-sub truncate">
                        @{{ auth.user.username }} · {{ auth.isAdmin ? t('settings.roleAdmin') : t('settings.roleUser') }}
                      </div>
                    </div>
                    <m3e-button variant="tonal" size="small" class="danger-btn" @click="handleLogout">
                      <LuLogOut slot="icon" class="icon-sm" />
                      {{ t('nav.logout') }}
                    </m3e-button>
                  </div>
                </m3e-card>

                <div v-if="overview" class="stats-grid">
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.version') }}</div>
                      <div class="md-headline-small stat-val">v{{ overview.version }}</div>
                    </div>
                  </m3e-card>
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.pollingInterval') }}</div>
                      <div class="md-headline-small stat-val">{{ Math.round(overview.polling_interval_secs / 60) }}m</div>
                    </div>
                  </m3e-card>
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.totalFeeds') }}</div>
                      <div class="md-headline-small stat-val">{{ overview.feeds_count }}</div>
                    </div>
                  </m3e-card>
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.erroredFeeds') }}</div>
                      <div
                        class="md-headline-small stat-val"
                        :class="{ 'is-danger': overview.errored_feeds_count > 0 }"
                      >
                        {{ overview.errored_feeds_count }}
                      </div>
                    </div>
                  </m3e-card>
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.unreadEntries') }}</div>
                      <div class="md-headline-small stat-val is-primary">{{ overview.unread_entries_count }}</div>
                    </div>
                  </m3e-card>
                  <m3e-card variant="filled" class="settings-card">
                    <div slot="content" class="stat-body">
                      <div class="md-label-medium stat-label">{{ t('settings.readEntries') }}</div>
                      <div class="md-headline-small stat-val">{{ overview.read_entries_count }}</div>
                    </div>
                  </m3e-card>
                </div>
              </div>
            </div>
          </div>
        </div>
      </div>
    </section>

    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />

    <!-- Create API Key Dialog -->
    <m3e-dialog class="std-dialog" dismissible :open="createKeyOpen" @closed="createKeyOpen = false">
      <span slot="header">{{ t('settings.createApiKey') }}</span>
      <MdTextField
        v-model="newKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleCreateApiKey"
      />
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="createKeyOpen = false">{{ t('common.cancel') }}</m3e-button>
        <m3e-button variant="filled" :disabled="creatingKey" @click="handleCreateApiKey">
          {{ t('settings.createApiKey') }}
        </m3e-button>
      </div>
    </m3e-dialog>

    <!-- Edit API Key Tag Dialog -->
    <m3e-dialog class="std-dialog" dismissible :open="editingKey !== null" @closed="editingKey = null">
      <span slot="header">{{ t('settings.editApiKey') }}</span>
      <MdTextField
        v-model="editKeyDesc"
        :label="t('settings.apiKeyLabel')"
        :placeholder="t('settings.apiKeyPlaceholder')"
        @keydown.enter.prevent="handleSaveApiKeyEdit"
      />
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="editingKey = null">{{ t('common.cancel') }}</m3e-button>
        <m3e-button variant="filled" :disabled="savingKeyEdit" @click="handleSaveApiKeyEdit">
          {{ t('common.save') }}
        </m3e-button>
      </div>
    </m3e-dialog>

    <!-- Create User Dialog -->
    <m3e-dialog class="std-dialog" dismissible :open="createUserOpen" @closed="createUserOpen = false">
      <span slot="header">{{ t('settings.createUser') }}</span>
      <div class="dialog-form">
        <MdTextField v-model="userForm.username" :label="t('auth.username')" />
        <MdTextField v-model="userForm.display_name" :label="t('auth.displayName')" />
        <MdTextField v-model="userForm.password" type="password" :label="t('auth.password')" />
        <label class="switch-row">
          <span class="md-body-large switch-title">{{ t('settings.roleAdmin') }}</span>
          <m3e-switch
            icons="selected"
            :checked="userForm.is_admin"
            @change="(e: Event) => (userForm.is_admin = readChecked(e))"
          />
        </label>
      </div>
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="createUserOpen = false">{{ t('common.cancel') }}</m3e-button>
        <m3e-button variant="filled" :disabled="savingUser" @click="handleCreateUser">
          {{ t('common.save') }}
        </m3e-button>
      </div>
    </m3e-dialog>
  </div>
</template>

<style scoped>
.settings-shell {
  height: 100dvh;
  width: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  user-select: text;
}

@media (min-width: 840px) {
  .settings-shell {
    flex-direction: row;
  }
}

.settings-main {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.compact-header {
  display: flex;
  align-items: center;
  min-height: 3.5rem;
  padding: calc(0.25rem + var(--safe-area-top)) 0.75rem 0;
  flex-shrink: 0;
  user-select: none;
  background: var(--md-sys-color-surface);
  transition: background-color 150ms ease;
}

.compact-header.is-scrolled {
  background: var(--md-sys-color-surface-container);
}

@media (min-width: 840px) {
  .compact-header {
    display: none;
  }
}

.compact-header-inner {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
}

.compact-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.settings-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 0.5rem 1rem max(2rem, var(--safe-area-bottom));
}

@media (min-width: 600px) {
  .settings-scroll {
    padding-inline: 1.5rem;
  }
}

@media (min-width: 840px) {
  .settings-scroll {
    padding-top: calc(1.5rem + var(--safe-area-top));
  }
}

@media (min-width: 1200px) {
  .settings-scroll {
    padding-inline: 2rem;
  }
}

.settings-container {
  width: 100%;
  max-width: 72rem;
  margin-inline: auto;
}

.settings-layout {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
}

@media (min-width: 840px) {
  .settings-layout {
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 1.75rem;
  }
}

@media (min-width: 1200px) {
  .settings-layout {
    grid-template-columns: 224px minmax(0, 1fr);
    gap: 2rem;
  }
}

.settings-nav {
  user-select: none;
}

.settings-nav.is-hidden-compact {
  display: none;
}

@media (min-width: 840px) {
  .settings-nav,
  .settings-nav.is-hidden-compact {
    display: block;
    position: sticky;
    top: 0.5rem;
    align-self: start;
  }
}

.compact-nav-list {
  border-radius: var(--md-sys-shape-corner-extra-large);
  background: var(--md-sys-color-surface-container-low);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

@media (min-width: 840px) {
  .compact-nav-list {
    display: none;
  }
}

.compact-nav-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  height: 3.25rem;
  width: 100%;
  padding-inline: 1rem;
  border: none;
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  background: transparent;
  color: var(--md-sys-color-on-surface);
  text-align: left;
  cursor: pointer;
}

.compact-nav-row:last-child {
  border-bottom: none;
}

.compact-nav-row:hover {
  background: var(--md-sys-color-surface-container);
}

.expanded-nav-list {
  display: none;
  flex-direction: column;
  gap: 0.25rem;
}

@media (min-width: 840px) {
  .expanded-nav-list {
    display: flex;
  }
}

.expanded-nav-btn {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  height: 2.75rem;
  width: 100%;
  padding-inline: 1rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-full);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  text-align: left;
  cursor: pointer;
  transition: background-color 150ms ease, color 150ms ease;
}

.expanded-nav-btn:hover {
  background: color-mix(in srgb, var(--md-sys-color-surface-container-high) 65%, transparent);
  color: var(--md-sys-color-on-surface);
}

.expanded-nav-btn.is-active {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
  font-weight: 500;
}

.nav-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.nav-arrow {
  color: var(--md-sys-color-on-surface-variant);
  flex-shrink: 0;
}

.settings-detail {
  min-width: 0;
  display: none;
  flex-direction: column;
  gap: 1rem;
}

.settings-detail.is-visible-compact {
  display: flex;
}

@media (min-width: 840px) {
  .settings-detail {
    display: flex;
  }
}

.detail-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.settings-card {
  width: 100%;
  --m3e-filled-card-container-color: var(--md-sys-color-surface-container-low);
}

.card-stack {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
  padding: 0.5rem;
}

.card-heading { color: var(--md-sys-color-on-surface); }
.card-sub { color: var(--md-sys-color-on-surface-variant); margin-top: 0.125rem; }

.grid-2 {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
}

@media (min-width: 600px) {
  .grid-2 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.preview-box {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  color: var(--md-sys-color-on-surface);
}

.preview-heading {
  font-size: 1.25em;
  font-weight: 600;
  line-height: 1.35;
}

.preview-body {
  color: color-mix(in srgb, var(--md-sys-color-on-surface) 90%, transparent);
}

.preview-image-demo {
  width: 100%;
  height: 6rem;
  overflow: hidden;
  background: linear-gradient(
    135deg,
    var(--md-sys-color-primary-container),
    var(--md-sys-color-secondary-container),
    color-mix(in srgb, var(--md-sys-color-tertiary-container) 80%, transparent)
  );
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  transition: border-radius 150ms ease;
}

.preview-img-label {
  color: var(--md-sys-color-on-primary-container);
  font-weight: 500;
}

.preview-img-val {
  color: color-mix(in srgb, var(--md-sys-color-on-primary-container) 75%, transparent);
}

.slider-group {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.slider-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.slider-label { color: var(--md-sys-color-on-surface-variant); }
.slider-val { color: var(--md-sys-color-primary); font-weight: 500; }
.full-slider { width: 100%; }

.switches-stack {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  cursor: pointer;
  user-select: none;
}

.switch-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.switch-title { color: var(--md-sys-color-on-surface); }
.switch-desc { color: var(--md-sys-color-on-surface-variant); }

.protocol-head,
.apikeys-head,
.section-bar {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
}

.status-pill {
  padding: 0.2rem 0.625rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-success-container);
  color: var(--md-sys-color-on-success-container);
}

.code-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding: 0.375rem 0.5rem 0.375rem 0.875rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container);
  min-width: 0;
}

.code-text {
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
  min-width: 0;
}

.apikeys-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.key-tag {
  padding: 0.125rem 0.5rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
  font-weight: 500;
  flex-shrink: 0;
  max-width: 7rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.row-actions {
  display: flex;
  align-items: center;
  gap: 0.125rem;
  flex-shrink: 0;
}

.empty-hint {
  color: var(--md-sys-color-on-surface-variant);
}

.users-list {
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.user-row,
.profile-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.375rem 0.5rem;
}

.user-left {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  min-width: 0;
}

.user-avatar {
  width: 2.5rem;
  height: 2.5rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.user-info {
  min-width: 0;
}

.user-name {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.user-handle {
  color: var(--md-sys-color-on-surface-variant);
}

.user-meta {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  color: var(--md-sys-color-on-surface-variant);
}

.danger-btn {
  --m3e-tonal-button-container-color: var(--md-sys-color-error-container);
  --m3e-tonal-button-label-text-color: var(--md-sys-color-on-error-container);
}

.stats-grid {
  display: grid;
  grid-template-columns: repeat(2, minmax(0, 1fr));
  gap: 0.875rem;
}

@media (min-width: 600px) {
  .stats-grid {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

.stat-body {
  padding: 0.5rem;
}

.stat-label {
  color: var(--md-sys-color-on-surface-variant);
}

.stat-val {
  color: var(--md-sys-color-on-surface);
  margin-top: 0.25rem;
}

.std-dialog {
  --m3e-dialog-max-width: min(32rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(21rem, calc(100vw - 2rem));
}

.dialog-form {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
}

.min-w-0 { min-width: 0; }
.truncate { overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }
.is-primary { color: var(--md-sys-color-primary); }
.is-danger { color: var(--md-sys-color-error); }
.icon-sm { width: 1rem; height: 1rem; }
.icon-md { width: 1.25rem; height: 1.25rem; }
</style>
