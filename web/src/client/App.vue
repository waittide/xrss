<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuX } from 'vue-icons-plus/lu'
import { MdConfirmHost, MdSnackbarHost } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { setHostSystemFonts } from '@/theme/customFonts'
import {
  registerNativeIconSync,
  registerNativePrefsSync,
  useThemeStore,
  type StoredThemePrefs,
} from '@/stores/theme'
import {
  clientApi,
  type ClientCategoryDto,
  type ClientEntryDto,
  type ClientFeedDto,
} from './api'
import AccountModal from './components/AccountModal.vue'
import AccountsDialog from './components/AccountsDialog.vue'
import ArticleFlowPane from './components/ArticleFlowPane.vue'
import DesktopFilterRail from './components/DesktopFilterRail.vue'
import FeedOptionSheet from './components/FeedOptionSheet.vue'
import FeedsPane from './components/FeedsPane.vue'
import GroupOptionSheet from './components/GroupOptionSheet.vue'
import ReadYouFilterBar from './components/ReadYouFilterBar.vue'
import ReadingPane from './components/ReadingPane.vue'
import SettingsPage from './components/SettingsPage.vue'
import SubscribeModal from './components/SubscribeModal.vue'
import TypographyDialog from './components/TypographyDialog.vue'
import { useNavigationStack } from './composables/useNavigationStack'
import { useClientStore, type FlowFilter } from './stores/client'
import { htmlToPlainText } from './utils/reading'

const { t, locale } = useI18n()
const theme = useThemeStore()
const client = useClientStore()
const snackbar = useSnackbarStore()

const listPane = ref<'feeds' | 'flow'>('feeds')
const mobileShowReading = ref(false)
const accountsDialogOpen = ref(false)
const accountModalOpen = ref(false)
const subscribeModalOpen = ref(false)
const typographyOpen = ref(false)
const settingsOpen = ref(false)
const settingsInDetail = ref(false)
const editingFeed = ref<ClientFeedDto | null>(null)
const editingCategory = ref<ClientCategoryDto | null>(null)
const lightboxSrc = ref<string | null>(null)
const speaking = ref(false)
const fetchingFull = ref(false)

const compactMedia =
  typeof window !== 'undefined' ? window.matchMedia('(max-width: 839.98px)') : null
const isCompactViewport = ref(compactMedia ? compactMedia.matches : false)
const onCompactMediaChange = (ev: MediaQueryListEvent) => {
  isCompactViewport.value = ev.matches
  if (!ev.matches) {
    mobileShowReading.value = false
  }
}
compactMedia?.addEventListener('change', onCompactMediaChange)

const navigationDepth = computed(() => {
  let depth = 0
  if (settingsOpen.value) {
    depth += 1
    if (isCompactViewport.value && settingsInDetail.value) {
      depth += 1
    }
  } else if (isCompactViewport.value) {
    if (mobileShowReading.value) depth += 2
    else if (listPane.value === 'flow') depth += 1
  }
  if (lightboxSrc.value) depth += 1
  if (editingFeed.value) depth += 1
  if (editingCategory.value) depth += 1
  if (accountsDialogOpen.value) depth += 1
  if (accountModalOpen.value) depth += 1
  if (subscribeModalOpen.value) depth += 1
  if (typographyOpen.value) depth += 1
  return depth
})

function handleSystemBackStep(): void {
  if (lightboxSrc.value) {
    lightboxSrc.value = null
    return
  }
  if (editingFeed.value) {
    editingFeed.value = null
    return
  }
  if (editingCategory.value) {
    editingCategory.value = null
    return
  }
  if (accountModalOpen.value) {
    accountModalOpen.value = false
    return
  }
  if (accountsDialogOpen.value) {
    accountsDialogOpen.value = false
    return
  }
  if (subscribeModalOpen.value) {
    subscribeModalOpen.value = false
    return
  }
  if (typographyOpen.value) {
    typographyOpen.value = false
    return
  }
  if (settingsOpen.value) {
    if (isCompactViewport.value && settingsInDetail.value) {
      settingsInDetail.value = false
    } else {
      settingsOpen.value = false
      settingsInDetail.value = false
    }
    return
  }
  if (mobileShowReading.value) {
    stopTts()
    mobileShowReading.value = false
    return
  }
  if (listPane.value === 'flow') {
    listPane.value = 'feeds'
  }
}

useNavigationStack(navigationDepth, handleSystemBackStep)

watch(settingsOpen, (open) => {
  if (!open) {
    settingsInDetail.value = false
  }
})

watch(
  [settingsOpen, () => client.filter, () => theme.showTitleSuffix, locale],
  () => {
    if (typeof document === 'undefined') return
    const appName = t('app.name')
    if (!theme.showTitleSuffix) {
      document.title = appName
      return
    }
    const key = settingsOpen.value
      ? 'nav.settings'
      : client.filter === 'unread'
        ? 'nav.unread'
        : client.filter === 'starred'
          ? 'nav.starred'
          : client.filter === 'read'
            ? 'nav.history'
            : 'nav.all'
    document.title = `${appName} - ${t(key)}`
  },
  { immediate: true },
)

onMounted(async () => {
  window.addEventListener('keydown', onGlobalKeydown)
  try {
    const [health, diskPrefs, nativeIcon] = await Promise.all([
      clientApi.getHealth().catch(() => null),
      clientApi.getPreferences().catch(() => null),
      clientApi.getAppIcon().catch(() => null),
      client.loadSystemFonts(),
      client.loadCustomFonts(),
    ])

    if (Array.isArray(health?.host_system_fonts) && health.host_system_fonts.length > 0) {
      setHostSystemFonts(health.host_system_fonts)
    }

    const mergedTheme: Partial<StoredThemePrefs> = {}
    if (diskPrefs && typeof diskPrefs === 'object') {
      if (typeof diskPrefs.theme_mode === 'string') {
        mergedTheme.theme_mode = diskPrefs.theme_mode as StoredThemePrefs['theme_mode']
      }
      if (typeof diskPrefs.theme_seed === 'string') {
        mergedTheme.theme_seed = diskPrefs.theme_seed
      }
      if (typeof diskPrefs.amoled_dark === 'boolean') {
        mergedTheme.amoled_dark = diskPrefs.amoled_dark
      }
      if (typeof diskPrefs.ui_font === 'string') {
        mergedTheme.ui_font = diskPrefs.ui_font
      }
      if (typeof diskPrefs.show_nav_labels === 'boolean') {
        mergedTheme.show_nav_labels = diskPrefs.show_nav_labels
      }
      if (typeof diskPrefs.show_title_suffix === 'boolean') {
        mergedTheme.show_title_suffix = diskPrefs.show_title_suffix
      }
      if (typeof diskPrefs.language === 'string') {
        mergedTheme.language = diskPrefs.language
        if (diskPrefs.language === 'zh-CN' || diskPrefs.language === 'en-US') {
          locale.value = diskPrefs.language
        }
      }
      client.hydrateClientPreferences(diskPrefs)
    }

    if (nativeIcon?.icon) {
      mergedTheme.app_icon = nativeIcon.icon as StoredThemePrefs['app_icon']
    } else if (diskPrefs && typeof diskPrefs.app_icon === 'string') {
      mergedTheme.app_icon = diskPrefs.app_icon as StoredThemePrefs['app_icon']
    }

    if (Object.keys(mergedTheme).length > 0) {
      theme.hydratePreferences(mergedTheme)
    }

    registerNativeIconSync(async (icon) => {
      await clientApi.setAppIcon(icon)
    })
    registerNativePrefsSync(async (patch) => {
      await clientApi.putPreferences(patch as Record<string, unknown>)
    })
    client.enableNativePrefsSync()

    await client.init()
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
})

let searchTimer: ReturnType<typeof setTimeout> | null = null
watch(
  () => client.search,
  () => {
    if (searchTimer) clearTimeout(searchTimer)
    searchTimer = setTimeout(() => {
      void client.loadEntries(0, false)
    }, 240)
  },
)

onBeforeUnmount(() => {
  compactMedia?.removeEventListener('change', onCompactMediaChange)
  window.removeEventListener('keydown', onGlobalKeydown)
  registerNativeIconSync(null)
  registerNativePrefsSync(null)
  stopTts()
})

const activeScopeTitle = computed(() => {
  if (client.selectedFeedId) {
    const f = client.sidebar.feeds.find((x) => x.id === client.selectedFeedId)
    if (f) return f.title
  }
  if (client.selectedCategoryId) {
    const c = client.sidebar.categories.find((x) => x.id === client.selectedCategoryId)
    if (c) return c.title
  }
  if (client.filter === 'starred') return '星标'
  if (client.filter === 'unread') return '未读'
  if (client.filter === 'read') return '已读'
  return '全部文章'
})

const editingCategoryFeedCount = computed(() => {
  if (!editingCategory.value) return 0
  return client.sidebar.feeds.filter((f) => f.category_id === editingCategory.value!.id).length
})

const currentEntryIndex = computed(() => {
  if (!client.selectedEntry) return -1
  return client.entries.findIndex((e) => e.id === client.selectedEntry?.id)
})

const prevEntry = computed(() =>
  currentEntryIndex.value > 0 ? client.entries[currentEntryIndex.value - 1] ?? null : null,
)

const nextEntry = computed(() =>
  currentEntryIndex.value >= 0 && currentEntryIndex.value < client.entries.length - 1
    ? client.entries[currentEntryIndex.value + 1] ?? null
    : null,
)

async function selectScope(opts: {
  categoryId?: string | null
  feedId?: string | null
}): Promise<void> {
  settingsOpen.value = false
  client.selectedCategoryId = opts.categoryId ?? null
  client.selectedFeedId = opts.feedId ?? null
  listPane.value = 'flow'
  mobileShowReading.value = false
  await client.loadEntries(0, false)
}

async function setFilter(next: FlowFilter): Promise<void> {
  client.filter = next
  await client.loadEntries(0, false)
}

async function selectDesktopFilter(next: FlowFilter): Promise<void> {
  const wasSettings = settingsOpen.value
  settingsOpen.value = false
  if (!wasSettings && client.filter === next && listPane.value === 'flow') {
    listPane.value = 'feeds'
    return
  }
  client.filter = next
  await client.loadEntries(0, false)
}

const SPLIT_RATIO_KEY = 'xrss.split_ratio'
function loadSplitRatio(): number {
  try {
    const raw = Number(localStorage.getItem(SPLIT_RATIO_KEY))
    if (Number.isFinite(raw) && raw >= 22 && raw <= 52) return raw
  } catch {
    // ignore
  }
  return 33
}
const splitRatio = ref<number>(loadSplitRatio())

function onSplitPaneChange(ev: Event): void {
  const raw = Number((ev.target as { value?: number | string }).value)
  if (!Number.isFinite(raw)) return
  const clamped = Math.min(52, Math.max(22, Math.round(raw * 10) / 10))
  splitRatio.value = clamped
  try {
    localStorage.setItem(SPLIT_RATIO_KEY, String(clamped))
  } catch {
    // ignore
  }
}

watch(mobileShowReading, (shown, prev) => {
  if (prev && !shown) {
    stopTts()
    client.pruneCurrentFilterEntries()
  }
})

async function handleOpenEntry(entry: ClientEntryDto): Promise<void> {
  stopTts()
  if (isCompactViewport.value) {
    mobileShowReading.value = true
  }
  try {
    await client.openEntry(entry)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleToggleRead(entry: ClientEntryDto): Promise<void> {
  try {
    await client.setStatus(entry, entry.status === 'unread' ? 'read' : 'unread')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleToggleStar(entry: ClientEntryDto): Promise<void> {
  try {
    await client.toggleStar(entry)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleFetchFull(entry: ClientEntryDto): Promise<void> {
  if (fetchingFull.value) return
  fetchingFull.value = true
  try {
    await client.fetchFullContent(entry)
    snackbar.show('已提取全文')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    fetchingFull.value = false
  }
}

async function handleRefresh(): Promise<void> {
  if (client.refreshing) return
  try {
    await client.refreshCurrentAccount()
    snackbar.show('刷新完成')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleMarkScopeRead(): Promise<void> {
  try {
    await client.markCurrentScopeRead()
    snackbar.show('已全部标记已读')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

function stopTts(): void {
  if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
    window.speechSynthesis.cancel()
  }
  speaking.value = false
}

function toggleTts(): void {
  if (speaking.value) {
    stopTts()
    return
  }
  if (!client.selectedEntry) return
  if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
    snackbar.show('当前平台不支持语音朗读', 'error')
    return
  }
  const plain = `${client.selectedEntry.title}。${htmlToPlainText(client.selectedEntry.content)}`
  const utter = new SpeechSynthesisUtterance(plain)
  utter.onend = () => {
    speaking.value = false
  }
  utter.onerror = () => {
    speaking.value = false
  }
  speaking.value = true
  window.speechSynthesis.cancel()
  window.speechSynthesis.speak(utter)
}

function onGlobalKeydown(e: KeyboardEvent): void {
  const tag = (e.target as HTMLElement | null)?.tagName
  if (tag === 'INPUT' || tag === 'TEXTAREA' || (e.target as HTMLElement | null)?.isContentEditable) {
    return
  }
  if (e.key === 'Escape') {
    if (lightboxSrc.value) lightboxSrc.value = null
    return
  }
  if (settingsOpen.value || editingFeed.value || editingCategory.value) return
  if (e.key === 'j' && nextEntry.value) {
    void handleOpenEntry(nextEntry.value)
  } else if (e.key === 'k' && prevEntry.value) {
    void handleOpenEntry(prevEntry.value)
  } else if (e.key === 'r' && !e.metaKey && !e.ctrlKey) {
    void handleRefresh()
  } else if (e.key === 'm' && client.selectedEntry) {
    void handleToggleRead(client.selectedEntry)
  } else if (e.key === 's' && client.selectedEntry) {
    void handleToggleStar(client.selectedEntry)
  }
}
</script>

<template>
  <div class="client-shell">
    <!-- Expanded (>= 840px) Navigation Rail -->
    <DesktopFilterRail
      :settings-open="settingsOpen"
      @select-filter="selectDesktopFilter"
      @open-subscribe="subscribeModalOpen = true"
      @toggle-settings="settingsOpen = !settingsOpen"
    />

    <!-- Inline Settings Page -->
    <SettingsPage
      v-if="settingsOpen"
      v-model:in-detail="settingsInDetail"
      @back="settingsOpen = false"
      @add-account="accountModalOpen = true"
    />

    <!-- Expanded (>= 840px) Resizable M3E Split Pane -->
    <m3e-split-pane
      v-else-if="!isCompactViewport"
      class="desktop-split-pane"
      :value="splitRatio"
      :min="22"
      :max="52"
      label="调整文章列表与阅读栏宽度"
      @change="onSplitPaneChange"
    >
      <div slot="start" class="split-slot">
        <FeedsPane
          v-show="listPane === 'feeds'"
          :settings-open="settingsOpen"
          :refreshing="client.refreshing"
          @select-scope="selectScope"
          @open-feed-options="(f) => (editingFeed = f)"
          @open-group-options="(c) => (editingCategory = c)"
          @open-subscribe="subscribeModalOpen = true"
          @open-accounts="accountsDialogOpen = true"
          @toggle-settings="settingsOpen = !settingsOpen"
          @refresh="handleRefresh"
        />
        <ArticleFlowPane
          v-show="listPane === 'flow'"
          :scope-title="activeScopeTitle"
          :refreshing="client.refreshing"
          @back="listPane = 'feeds'"
          @open-entry="handleOpenEntry"
          @set-filter="setFilter"
          @mark-scope-read="handleMarkScopeRead"
          @refresh="handleRefresh"
        />
      </div>

      <div slot="end" class="split-slot">
        <ReadingPane
          :entry="client.selectedEntry"
          :prev-entry="prevEntry"
          :next-entry="nextEntry"
          :speaking="speaking"
          :fetching-full="fetchingFull"
          @back="mobileShowReading = false"
          @open-typography="typographyOpen = true"
          @open-entry="handleOpenEntry"
          @toggle-read="handleToggleRead"
          @toggle-star="handleToggleStar"
          @fetch-full="handleFetchFull"
          @toggle-tts="toggleTts"
          @open-image="(src) => (lightboxSrc = src)"
        />
      </div>
    </m3e-split-pane>

    <!-- Compact (< 840px) ReadYou Single-Pane Flow -->
    <template v-else>
      <FeedsPane
        v-show="!mobileShowReading && listPane === 'feeds'"
        :settings-open="settingsOpen"
        :refreshing="client.refreshing"
        @select-scope="selectScope"
        @open-feed-options="(f) => (editingFeed = f)"
        @open-group-options="(c) => (editingCategory = c)"
        @open-subscribe="subscribeModalOpen = true"
        @open-accounts="accountsDialogOpen = true"
        @toggle-settings="settingsOpen = !settingsOpen"
        @refresh="handleRefresh"
      />

      <ArticleFlowPane
        v-if="!mobileShowReading && listPane === 'flow'"
        :scope-title="activeScopeTitle"
        :refreshing="client.refreshing"
        @back="listPane = 'feeds'"
        @open-entry="handleOpenEntry"
        @set-filter="setFilter"
        @mark-scope-read="handleMarkScopeRead"
        @refresh="handleRefresh"
      />

      <ReadingPane
        v-if="mobileShowReading"
        :entry="client.selectedEntry"
        :prev-entry="prevEntry"
        :next-entry="nextEntry"
        :speaking="speaking"
        :fetching-full="fetchingFull"
        @back="mobileShowReading = false"
        @open-typography="typographyOpen = true"
        @open-entry="handleOpenEntry"
        @toggle-read="handleToggleRead"
        @toggle-star="handleToggleStar"
        @fetch-full="handleFetchFull"
        @toggle-tts="toggleTts"
        @open-image="(src) => (lightboxSrc = src)"
      />

      <ReadYouFilterBar
        v-if="listPane === 'feeds' && !mobileShowReading"
        :model-value="client.filter"
        @update:model-value="setFilter"
      />
    </template>

    <!-- Image Lightbox -->
    <Teleport to="body">
      <div v-if="lightboxSrc" class="lightbox-backdrop" @click="lightboxSrc = null">
        <m3e-icon-button
          variant="filled"
          class="lightbox-close"
          aria-label="关闭大图"
          @click.stop="lightboxSrc = null"
        >
          <LuX class="icon-md" />
        </m3e-icon-button>
        <img :src="lightboxSrc" alt="" class="lightbox-img" />
      </div>
    </Teleport>

    <!-- Option Bottom Sheets -->
    <FeedOptionSheet :feed="editingFeed" @close="editingFeed = null" />
    <GroupOptionSheet
      :category="editingCategory"
      :feed-count="editingCategoryFeedCount"
      @close="editingCategory = null"
    />

    <!-- Dialogs & Hosts -->
    <AccountsDialog
      :open="accountsDialogOpen"
      @close="accountsDialogOpen = false"
      @add-account="accountModalOpen = true"
    />
    <AccountModal :open="accountModalOpen" @close="accountModalOpen = false" />
    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />
    <TypographyDialog :open="typographyOpen" @close="typographyOpen = false" />
    <MdSnackbarHost />
    <MdConfirmHost />
  </div>
</template>

<style scoped>
.client-shell {
  height: 100dvh;
  width: 100%;
  display: flex;
  flex-direction: column;
  overflow: hidden;
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-on-surface);
  user-select: none;
}

@media (min-width: 840px) {
  .client-shell {
    flex-direction: row;
  }
}

.desktop-split-pane {
  flex: 1;
  min-width: 0;
  height: 100%;
  --m3e-split-pane-drag-handle-container-width: 10px;
  --m3e-split-pane-drag-handle-width: 3px;
  --m3e-split-pane-drag-handle-height: 36px;
  --m3e-split-pane-drag-handle-pressed-width: 5px;
  --m3e-split-pane-drag-handle-color: color-mix(in srgb, var(--md-sys-color-outline-variant) 50%, transparent);
  --m3e-split-pane-drag-handle-pressed-color: var(--md-sys-color-primary);
}

.split-slot {
  width: 100%;
  height: 100%;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  overflow: hidden;
}

.lightbox-backdrop {
  position: fixed;
  inset: 0;
  z-index: var(--z-fullscreen);
  background: color-mix(in srgb, var(--md-sys-color-scrim) 88%, transparent);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  cursor: zoom-out;
}

.lightbox-close {
  position: fixed;
  top: max(1rem, var(--safe-area-top));
  right: max(1rem, var(--safe-area-right));
  --m3e-filled-icon-button-container-color: var(--md-sys-color-inverse-surface);
  --m3e-filled-icon-button-icon-color: var(--md-sys-color-inverse-on-surface);
}

.lightbox-img {
  max-width: 100%;
  max-height: 100%;
  border-radius: var(--md-sys-shape-corner-medium);
  object-fit: contain;
  box-shadow: var(--md-sys-elevation-4);
}

.icon-md {
  width: 1.25rem;
  height: 1.25rem;
}
</style>
