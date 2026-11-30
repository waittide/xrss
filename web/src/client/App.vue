<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  LuArrowLeft,
  LuBookOpen,
  LuCheckCheck,
  LuChevronDown,
  LuChevronRight,
  LuChevronUp,
  LuChevronsDownUp,
  LuChevronsUpDown,
  LuExternalLink,
  LuInbox,
  LuLayers,
  LuPlus,
  LuRefreshCw,
  LuRss,
  LuSearch,
  LuSettings,
  LuStar,
  LuType,
  LuX,
} from 'vue-icons-plus/lu'
import { MdConfirmHost, MdEmptyState, MdIconButton, MdSnackbarHost } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { registerNativeIconSync, useThemeStore } from '@/stores/theme'
import { clientApi, type ClientEntryDto } from './api'
import AccountModal from './components/AccountModal.vue'
import ReadingBottomBar from './components/ReadingBottomBar.vue'
import ReadYouFilterBar from './components/ReadYouFilterBar.vue'
import SettingsPage from './components/SettingsPage.vue'
import SubscribeModal from './components/SubscribeModal.vue'
import TypographyDialog from './components/TypographyDialog.vue'
import { resolveReaderFontFamily, useClientStore, type FlowFilter } from './stores/client'
import { applyBionicReading, extractFirstImage, htmlToPlainText } from './utils/reading'

const theme = useThemeStore()
const client = useClientStore()
const snackbar = useSnackbarStore()

const mobilePane = ref<'feeds' | 'flow' | 'reading'>('flow')
const collapsedCats = ref<Record<string, boolean>>({})
const searchOpen = ref(false)
const accountModalOpen = ref(false)
const subscribeModalOpen = ref(false)
const typographyOpen = ref(false)
const settingsOpen = ref(false)
const lightboxSrc = ref<string | null>(null)
const speaking = ref(false)
const fetchingFull = ref(false)

onMounted(async () => {
  registerNativeIconSync(async (icon) => {
    await clientApi.setAppIcon(icon)
  })
  try {
    await client.init()
    const nativeIcon = await clientApi.getAppIcon().catch(() => null)
    if (nativeIcon?.icon && nativeIcon.icon !== theme.appIcon) {
      let hasLocalPref = false
      try {
        const raw = JSON.parse(localStorage.getItem('xrss.preferences') || '{}') as {
          app_icon?: string
        }
        hasLocalPref = Boolean(raw.app_icon)
      } catch {
        hasLocalPref = false
      }
      if (hasLocalPref) {
        void clientApi.setAppIcon(theme.appIcon).catch(() => {})
      } else {
        theme.setAppIcon(nativeIcon.icon, false)
      }
    }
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
  registerNativeIconSync(null)
  stopTts()
})

const allGroupsCollapsed = computed(
  () =>
    client.sidebar.categories.length > 0 &&
    client.sidebar.categories.every((c) => Boolean(collapsedCats.value[c.id])),
)

function toggleAllGroups(): void {
  const nextCollapsed = !allGroupsCollapsed.value
  const map: Record<string, boolean> = {}
  for (const c of client.sidebar.categories) {
    map[c.id] = nextCollapsed
  }
  collapsedCats.value = map
}

const flowTitle = computed(() => {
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
  return '全部文章'
})

// Group entries by date label for ReadYou StickyHeader
interface DateSection {
  key: string
  label: string
  entries: ClientEntryDto[]
}

function dateBucket(iso: string): { key: string; label: string } {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return { key: 'unknown', label: '更早' }
  const now = new Date()
  const todayKey = `${now.getFullYear()}-${now.getMonth()}-${now.getDate()}`
  const yest = new Date(now)
  yest.setDate(now.getDate() - 1)
  const yestKey = `${yest.getFullYear()}-${yest.getMonth()}-${yest.getDate()}`
  const key = `${d.getFullYear()}-${d.getMonth()}-${d.getDate()}`
  if (key === todayKey) return { key, label: '今天' }
  if (key === yestKey) return { key, label: '昨天' }
  if (d.getFullYear() === now.getFullYear()) {
    return { key, label: `${d.getMonth() + 1}月${d.getDate()}日` }
  }
  return { key, label: `${d.getFullYear()}年${d.getMonth() + 1}月${d.getDate()}日` }
}

const groupedEntries = computed<DateSection[]>(() => {
  const sections: DateSection[] = []
  const byKey = new Map<string, DateSection>()
  for (const entry of client.entries) {
    const { key, label } = dateBucket(entry.published_at)
    let sec = byKey.get(key)
    if (!sec) {
      sec = { key, label, entries: [] }
      byKey.set(key, sec)
      sections.push(sec)
    }
    sec.entries.push(entry)
  }
  return sections
})

const currentEntryIndex = computed(() => {
  if (!client.selectedEntry) return -1
  return client.entries.findIndex((e) => e.id === client.selectedEntry?.id)
})

const prevEntry = computed(() =>
  currentEntryIndex.value > 0 ? client.entries[currentEntryIndex.value - 1] ?? null : null,
)
const nextEntry = computed(() =>
  currentEntryIndex.value >= 0 && currentEntryIndex.value + 1 < client.entries.length
    ? client.entries[currentEntryIndex.value + 1] ?? null
    : null,
)

const renderedArticleHtml = computed(() => {
  const entry = client.selectedEntry
  if (!entry) return ''
  return client.readerPrefs.bionicReading ? applyBionicReading(entry.content) : entry.content
})

const articleStyle = computed(() => {
  const p = client.readerPrefs
  const maxWidth =
    p.maxWidth === 'narrow' ? '58ch' : p.maxWidth === 'wide' ? '82ch' : '68ch'
  return {
    fontFamily: resolveReaderFontFamily(p.fontFamily),
    fontSize: `${p.fontSize}px`,
    lineHeight: String(p.lineHeight),
    maxWidth,
  }
})

function feedsInCategory(catId: string) {
  return client.sidebar.feeds.filter((f) => f.category_id === catId)
}

function feedInitial(title: string): string {
  const clean = title.trim()
  return clean ? clean.slice(0, 1).toUpperCase() : 'R'
}

function toggleCategoryCollapse(catId: string): void {
  collapsedCats.value[catId] = !collapsedCats.value[catId]
}

async function selectScope(opts: {
  categoryId?: string | null
  feedId?: string | null
}): Promise<void> {
  settingsOpen.value = false
  client.selectedCategoryId = opts.categoryId ?? null
  client.selectedFeedId = opts.feedId ?? null
  mobilePane.value = 'flow'
  await client.loadEntries(0, false)
}

async function setFilter(next: FlowFilter): Promise<void> {
  client.filter = next
  await client.loadEntries(0, false)
}

async function handleOpenEntry(entry: ClientEntryDto): Promise<void> {
  stopTts()
  mobilePane.value = 'reading'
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

function toggleSearch(): void {
  searchOpen.value = !searchOpen.value
  if (!searchOpen.value && client.search) {
    client.search = ''
  }
}

function onProseClick(ev: MouseEvent): void {
  const target = ev.target as HTMLElement | null
  if (target && target.tagName === 'IMG') {
    const src = (target as HTMLImageElement).src
    if (src) {
      ev.preventDefault()
      lightboxSrc.value = src
    }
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
  const entry = client.selectedEntry
  if (!entry) return
  if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
    snackbar.show('当前平台不支持语音朗读', 'error')
    return
  }
  const text = `${entry.title}。${htmlToPlainText(entry.content)}`
  const utter = new SpeechSynthesisUtterance(text)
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

function formatShortTime(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleTimeString(undefined, {
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
}

function formatFullDate(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleString(undefined, {
    year: 'numeric',
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <div class="h-dvh w-full flex flex-col sm:flex-row overflow-hidden bg-surface text-on-surface select-none">
    <!-- COLUMN 1: ReadYou FeedsPage Sidebar -->
    <aside
      class="flex-1 min-h-0 sm:flex-none flex-col w-full sm:w-72 lg:w-76 shrink-0 bg-surface-container border-r border-outline-variant/35 overflow-hidden"
      :class="!settingsOpen && mobilePane === 'feeds' ? 'flex' : 'hidden sm:flex'"
    >
      <!-- Minimalist ReadYou Header (Brand + Refresh / Add Subscription / Settings) -->
      <div
        class="flex items-center justify-between gap-2 px-4 pt-[max(0.875rem,env(safe-area-inset-top))] pb-2.5 shrink-0"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <img
            :src="theme.appIconSrc"
            alt="XRSS"
            class="size-9 rounded-[12px] shrink-0 shadow-elevation-1"
          />
          <span class="text-title-medium font-semibold text-on-surface tracking-tight truncate">
            XRSS
          </span>
        </div>

        <div class="flex items-center gap-0.5 shrink-0">
          <MdIconButton
            title="刷新订阅"
            :disabled="client.refreshing"
            @click="handleRefresh"
          >
            <LuRefreshCw class="size-4.5" :class="client.refreshing ? 'animate-spin' : ''" />
          </MdIconButton>
          <MdIconButton
            v-if="client.activeAccount?.kind !== 'fever'"
            title="添加订阅"
            @click="subscribeModalOpen = true"
          >
            <LuPlus class="size-4.5" />
          </MdIconButton>
          <MdIconButton
            title="设置"
            :active="settingsOpen"
            @click="settingsOpen = !settingsOpen"
          >
            <LuSettings class="size-4.5" />
          </MdIconButton>
        </div>
      </div>

      <!-- Scrollable Feeds Body -->
      <div class="flex-1 overflow-y-auto px-3.5 pb-6 flex flex-col gap-3">
        <!-- ReadYou FeedsBanner (All Subscriptions Highlight Card) -->
        <button
          type="button"
          class="w-full flex items-center justify-between gap-3 px-5 py-4 rounded-[28px] transition-colors cursor-pointer text-left"
          :class="
            !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
              ? 'bg-primary-container text-on-primary-container'
              : 'bg-surface-container-low text-on-surface hover:bg-surface-container-high'
          "
          @click="selectScope({ categoryId: null, feedId: null })"
        >
          <div class="flex items-center gap-3.5 min-w-0">
            <LuLayers class="size-5 shrink-0" />
            <div class="min-w-0">
              <div class="text-title-medium font-medium leading-tight">全部订阅</div>
              <div class="text-body-small opacity-80 mt-0.5">
                {{
                  client.sidebar.total_unread > 0
                    ? `${client.sidebar.total_unread} 篇未读`
                    : `${client.sidebar.feeds.length} 个订阅源`
                }}
              </div>
            </div>
          </div>
          <LuChevronRight class="size-4.5 opacity-70 shrink-0" />
        </button>

        <!-- Groups Section Title + Expand/Collapse All -->
        <div
          v-if="client.sidebar.categories.length"
          class="flex items-center justify-between px-2 pt-1"
        >
          <span class="text-label-large text-primary font-medium">订阅分组</span>
          <MdIconButton
            size="sm"
            :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
            @click="toggleAllGroups"
          >
            <LuChevronsUpDown v-if="allGroupsCollapsed" class="size-4" />
            <LuChevronsDownUp v-else class="size-4" />
          </MdIconButton>
        </div>

        <!-- ReadYou GroupWithFeedsContainer Cards (Shape32 -> rounded-[28px]) -->
        <div
          v-for="cat in client.sidebar.categories"
          :key="cat.id"
          class="rounded-[28px] bg-surface-container-low overflow-hidden transition-colors"
        >
          <!-- Group Header Row -->
          <div
            class="flex items-center justify-between gap-2 px-5 py-4 cursor-pointer transition-colors"
            :class="
              !settingsOpen && client.selectedCategoryId === cat.id && !client.selectedFeedId
                ? 'bg-secondary-container/75 text-on-secondary-container'
                : 'text-on-surface hover:bg-on-surface/5'
            "
            @click="selectScope({ categoryId: cat.id, feedId: null })"
          >
            <span class="text-title-medium font-medium truncate flex-1">{{ cat.title }}</span>
            <div class="flex items-center gap-2 shrink-0">
              <span
                v-if="cat.unread_count > 0"
                class="text-label-medium font-medium opacity-80"
              >
                {{ cat.unread_count }}
              </span>
              <button
                type="button"
                class="size-6 rounded-corner-full bg-surface-container-high text-on-secondary-container flex items-center justify-center hover:brightness-95 transition cursor-pointer"
                :title="collapsedCats[cat.id] ? '展开' : '折叠'"
                @click.stop="toggleCategoryCollapse(cat.id)"
              >
                <LuChevronDown v-if="collapsedCats[cat.id]" class="size-4" />
                <LuChevronUp v-else class="size-4" />
              </button>
            </div>
          </div>

          <!-- Feeds Inside Group Container -->
          <div
            v-if="!collapsedCats[cat.id] && feedsInCategory(cat.id).length"
            class="px-2.5 pb-2.5 flex flex-col gap-0.5"
          >
            <button
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              type="button"
              class="w-full flex items-center justify-between gap-2.5 px-3 py-2.5 rounded-[18px] text-left transition-colors cursor-pointer"
              :class="
                !settingsOpen && client.selectedFeedId === feed.id
                  ? 'bg-secondary-container text-on-secondary-container font-medium'
                  : 'text-on-surface-variant hover:bg-on-surface/5 hover:text-on-surface'
              "
              @click="selectScope({ categoryId: cat.id, feedId: feed.id })"
            >
              <span
                class="size-6 rounded-corner-full bg-primary-container/75 text-on-primary-container text-label-small font-semibold flex items-center justify-center shrink-0"
              >
                {{ feedInitial(feed.title) }}
              </span>
              <span class="text-body-medium truncate flex-1">{{ feed.title }}</span>
              <span
                v-if="feed.unread_count > 0"
                class="px-2 py-0.5 rounded-corner-full bg-surface-container-highest text-on-surface-variant text-label-small shrink-0"
              >
                {{ feed.unread_count }}
              </span>
            </button>
          </div>
        </div>
      </div>
    </aside>

    <!-- FULL-PAGE READYOU SETTINGS VIEW -->
    <SettingsPage
      v-if="settingsOpen"
      @back="settingsOpen = false"
      @add-account="accountModalOpen = true"
    />

    <!-- COLUMN 2: ReadYou FlowPage Article Stream -->
    <section
      v-if="!settingsOpen"
      class="flex-1 min-h-0 flex-col w-full lg:w-[400px] xl:w-[430px] lg:flex-none shrink-0 bg-surface border-r border-outline-variant/35 overflow-hidden"
      :class="[
        mobilePane === 'flow' ? 'flex' : 'hidden',
        client.selectedEntry ? 'sm:hidden lg:flex' : 'sm:flex',
      ]"
    >
      <!-- ReadYou Flow TopBar -->
      <header
        class="flex flex-col gap-2 px-3 pt-[max(0.5rem,env(safe-area-inset-top))] pb-2.5 border-b border-outline-variant/30 bg-surface-container-low shrink-0"
      >
        <div class="flex items-center justify-between gap-1.5 min-h-11">
          <div class="flex items-center gap-1 min-w-0">
            <MdIconButton class="sm:hidden" title="订阅列表" @click="mobilePane = 'feeds'">
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <div class="min-w-0 pl-1">
              <h1 class="text-title-large font-medium text-on-surface truncate leading-tight">
                {{ flowTitle }}
              </h1>
            </div>
          </div>

          <div class="flex items-center gap-0.5 shrink-0">
            <MdIconButton
              :active="searchOpen"
              title="搜索文章"
              @click="toggleSearch"
            >
              <LuSearch class="size-5" />
            </MdIconButton>
            <MdIconButton title="全部标记已读" @click="handleMarkScopeRead">
              <LuCheckCheck class="size-5" />
            </MdIconButton>
            <MdIconButton
              class="sm:hidden"
              title="刷新"
              :disabled="client.refreshing"
              @click="handleRefresh"
            >
              <LuRefreshCw class="size-4.5" :class="client.refreshing ? 'animate-spin' : ''" />
            </MdIconButton>
          </div>
        </div>

        <!-- Expandable Search Bar (ReadYou SearchBar) -->
        <div
          v-if="searchOpen"
          class="flex items-center gap-2 h-10 px-3.5 rounded-corner-full bg-surface-container-high mx-1"
        >
          <LuSearch class="size-4 text-on-surface-variant shrink-0" />
          <input
            v-model="client.search"
            type="search"
            placeholder="搜索标题、正文或作者..."
            class="flex-1 bg-transparent text-body-medium text-on-surface placeholder:text-on-surface-variant outline-none min-w-0"
          />
          <button
            v-if="client.search"
            type="button"
            class="text-on-surface-variant hover:text-on-surface cursor-pointer"
            @click="client.search = ''"
          >
            <LuX class="size-4" />
          </button>
        </div>
      </header>

      <!-- Scrollable Date-Grouped Article List -->
      <div class="flex-1 overflow-y-auto pb-4">
        <div
          v-if="client.loadingEntries && !client.entries.length"
          class="p-8 text-center text-body-medium text-on-surface-variant"
        >
          加载中...
        </div>

        <MdEmptyState
          v-else-if="!client.entries.length"
          title="暂无文章"
          description="点击顶部刷新，或切换底部筛选条件。"
        >
          <template #icon><LuInbox class="size-6" /></template>
        </MdEmptyState>

        <template v-else>
          <div v-for="section in groupedEntries" :key="section.key" class="flex flex-col">
            <!-- ReadYou StickyHeader -->
            <div
              class="sticky top-0 z-10 px-6 pt-3 pb-1.5 bg-surface/95 backdrop-blur-xs text-label-large font-medium text-primary"
            >
              {{ section.label }}
            </div>

            <!-- ReadYou ArticleItem Cards -->
            <div class="px-2.5 flex flex-col gap-0.5">
              <article
                v-for="entry in section.entries"
                :key="entry.id"
                class="flex flex-col gap-1.5 px-3.5 py-3 rounded-[20px] cursor-pointer transition-colors"
                :class="[
                  client.selectedEntry?.id === entry.id
                    ? 'bg-secondary-container/65'
                    : 'hover:bg-on-surface/5',
                  entry.status === 'read' && !entry.starred ? 'opacity-55' : 'opacity-100',
                ]"
                @click="handleOpenEntry(entry)"
              >
                <!-- Top Meta Row: Feed Name (tertiary) + Star + Time -->
                <div class="flex items-center justify-between gap-2 text-label-medium">
                  <span class="text-tertiary truncate pl-8.5">{{ entry.feed_title }}</span>
                  <div class="flex items-center gap-1.5 shrink-0 text-on-surface-variant">
                    <LuStar v-if="entry.starred" class="size-3.5 text-primary fill-current" />
                    <span>{{ formatShortTime(entry.published_at) }}</span>
                  </div>
                </div>

                <!-- Main Row: Feed Icon + Title/Excerpt + Thumbnail -->
                <div class="flex items-start gap-2.5">
                  <span
                    class="size-6 mt-0.5 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-small font-semibold flex items-center justify-center shrink-0"
                  >
                    {{ feedInitial(entry.feed_title) }}
                  </span>

                  <div class="flex-1 min-w-0 flex flex-col gap-1">
                    <h2
                      class="text-title-medium text-on-surface leading-[1.35] line-clamp-2"
                      :class="entry.status === 'unread' ? 'font-medium' : 'font-normal'"
                    >
                      {{ entry.title }}
                    </h2>
                    <p
                      class="text-body-small text-on-surface-variant line-clamp-2 leading-relaxed"
                    >
                      {{ htmlToPlainText(entry.content).slice(0, 120) }}
                    </p>
                  </div>

                  <img
                    v-if="client.readerPrefs.showThumbnails && extractFirstImage(entry.content)"
                    :src="extractFirstImage(entry.content)!"
                    alt=""
                    loading="lazy"
                    class="size-20 rounded-[14px] object-cover shrink-0 bg-surface-container-highest"
                  />
                </div>
              </article>
            </div>
          </div>
        </template>
      </div>

      <!-- ReadYou Signature Bottom 3-Way FilterBar -->
      <ReadYouFilterBar :model-value="client.filter" @update:model-value="setFilter" />
    </section>

    <!-- COLUMN 3: ReadYou ReadingPage -->
    <main
      v-if="!settingsOpen"
      class="flex-1 min-w-0 min-h-0 flex-col bg-surface overflow-hidden select-text"
      :class="[
        mobilePane === 'reading' ? 'flex' : 'hidden',
        client.selectedEntry ? 'sm:flex' : 'lg:flex',
      ]"
    >
      <template v-if="client.selectedEntry">
        <!-- Minimalist ReadYou Reading TopBar -->
        <header
          class="flex items-center justify-between gap-2 min-h-14 px-3 pt-[env(safe-area-inset-top)] border-b border-outline-variant/25 bg-surface shrink-0 select-none"
        >
          <div class="flex items-center gap-1 min-w-0">
            <MdIconButton
              class="lg:hidden"
              title="返回文章流"
              @click="
                stopTts();
                mobilePane = 'flow';
                client.selectedEntry = null
              "
            >
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <span class="text-label-large text-on-surface-variant truncate pl-1">
              {{ client.selectedEntry.feed_title }}
            </span>
          </div>

          <div class="flex items-center gap-0.5 shrink-0">
            <MdIconButton title="排版设置" @click="typographyOpen = true">
              <LuType class="size-4.5" />
            </MdIconButton>
            <a
              v-if="client.selectedEntry.url"
              :href="client.selectedEntry.url"
              target="_blank"
              rel="noopener noreferrer"
              title="在浏览器中打开原文"
              class="size-10 inline-flex items-center justify-center rounded-corner-full text-on-surface-variant hover:bg-on-surface/8"
            >
              <LuExternalLink class="size-4.5" />
            </a>
          </div>
        </header>

        <!-- Scrollable Immersive Article Body (ReadYou Metadata + Content) -->
        <div class="flex-1 overflow-y-auto px-5 sm:px-10 py-6 sm:py-8">
          <div class="mx-auto flex flex-col gap-5" :style="{ maxWidth: articleStyle.maxWidth }">
            <!-- Metadata Block -->
            <header class="flex flex-col gap-2.5 pb-4 border-b border-outline-variant/30">
              <div class="flex flex-wrap items-center gap-2 text-label-medium text-on-surface-variant">
                <span>{{ formatFullDate(client.selectedEntry.published_at) }}</span>
                <span v-if="client.selectedEntry.author">· {{ client.selectedEntry.author }}</span>
                <span v-if="client.selectedEntry.reading_time > 0">
                  · 约 {{ client.selectedEntry.reading_time }} 分钟
                </span>
              </div>

              <a
                :href="client.selectedEntry.url || undefined"
                target="_blank"
                rel="noopener noreferrer"
                class="text-headline-medium sm:text-headline-large font-medium text-on-surface hover:text-primary transition-colors leading-snug"
              >
                {{ client.selectedEntry.title }}
              </a>

              <div class="flex items-center gap-2 pt-0.5">
                <span
                  class="inline-flex items-center gap-1.5 px-3 py-1 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-medium font-medium"
                >
                  {{ client.selectedEntry.feed_title }}
                </span>
              </div>
            </header>

            <!-- Article Content -->
            <!-- eslint-disable-next-line vue/no-v-html -->
            <div
              class="rss-prose [&_img]:cursor-zoom-in"
              :style="articleStyle"
              @click="onProseClick"
              v-html="renderedArticleHtml"
            />

            <!-- Previous / Next Article Navigation Cards -->
            <div
              v-if="prevEntry || nextEntry"
              class="grid grid-cols-1 sm:grid-cols-2 gap-3 pt-6 mt-4 border-t border-outline-variant/30 select-none"
            >
              <button
                v-if="prevEntry"
                type="button"
                class="flex flex-col gap-1 p-4 rounded-[20px] bg-surface-container-low hover:bg-surface-container-high text-left transition-colors cursor-pointer"
                @click="handleOpenEntry(prevEntry)"
              >
                <span class="text-label-small text-primary">上一篇</span>
                <span class="text-title-small text-on-surface line-clamp-2">
                  {{ prevEntry.title }}
                </span>
              </button>
              <div v-else class="hidden sm:block" />

              <button
                v-if="nextEntry"
                type="button"
                class="flex flex-col gap-1 p-4 rounded-[20px] bg-surface-container-low hover:bg-surface-container-high text-left sm:text-right transition-colors cursor-pointer"
                @click="handleOpenEntry(nextEntry)"
              >
                <span class="text-label-small text-primary">下一篇</span>
                <span class="text-title-small text-on-surface line-clamp-2">
                  {{ nextEntry.title }}
                </span>
              </button>
            </div>
          </div>
        </div>

        <!-- ReadYou Signature Reading BottomBar -->
        <ReadingBottomBar
          :is-unread="client.selectedEntry.status === 'unread'"
          :is-starred="client.selectedEntry.starred"
          :has-next="Boolean(nextEntry)"
          :bionic-active="client.readerPrefs.bionicReading"
          :speaking="speaking"
          :fetching-full="fetchingFull"
          @toggle-read="handleToggleRead(client.selectedEntry)"
          @toggle-star="handleToggleStar(client.selectedEntry)"
          @next-article="nextEntry && handleOpenEntry(nextEntry)"
          @fetch-full="handleFetchFull(client.selectedEntry)"
          @toggle-bionic="client.readerPrefs.bionicReading = !client.readerPrefs.bionicReading"
          @toggle-tts="toggleTts"
        />
      </template>

      <div v-else class="flex-1 flex items-center justify-center p-8 select-none">
        <MdEmptyState
          title="XRSS Reader"
          description="从左侧选择一篇文章开始阅读。"
        >
          <template #icon><LuBookOpen class="size-7" /></template>
        </MdEmptyState>
      </div>
    </main>

    <!-- Mobile Bottom Bar (shown only on Feeds pane; Flow uses ReadYouFilterBar, Reading uses ReadingBottomBar) -->
    <nav
      v-if="!settingsOpen && mobilePane === 'feeds'"
      class="shrink-0 flex sm:hidden items-center justify-around bg-surface-container border-t border-outline-variant/35 pt-2 pb-[max(0.5rem,env(safe-area-inset-bottom))]"
    >
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-0.5 cursor-pointer text-on-surface"
        @click="mobilePane = 'feeds'"
      >
        <span class="px-5 py-1 rounded-corner-full bg-secondary-container text-on-secondary-container">
          <LuRss class="size-5" />
        </span>
        <span class="text-label-small font-medium">订阅</span>
      </button>
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-0.5 cursor-pointer text-on-surface-variant"
        @click="mobilePane = 'flow'"
      >
        <span class="px-5 py-1 rounded-corner-full">
          <LuInbox class="size-5" />
        </span>
        <span class="text-label-small">阅读流</span>
      </button>
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-0.5 cursor-pointer text-on-surface-variant"
        @click="settingsOpen = true"
      >
        <span class="px-5 py-1 rounded-corner-full">
          <LuSettings class="size-5" />
        </span>
        <span class="text-label-small">设置</span>
      </button>
    </nav>

    <!-- Image Lightbox -->
    <Teleport to="body">
      <div
        v-if="lightboxSrc"
        class="fixed inset-0 z-70 bg-black/88 flex items-center justify-center p-4 cursor-zoom-out"
        @click="lightboxSrc = null"
      >
        <button
          type="button"
          class="fixed top-4 right-4 size-11 rounded-corner-full bg-white/15 text-white flex items-center justify-center hover:bg-white/25 cursor-pointer"
          @click="lightboxSrc = null"
        >
          <LuX class="size-6" />
        </button>
        <img
          :src="lightboxSrc"
          alt=""
          class="max-w-[94vw] max-h-[90vh] object-contain rounded-corner-lg shadow-elevation-3"
          @click.stop
        />
      </div>
    </Teleport>

    <!-- Modals -->
    <AccountModal :open="accountModalOpen" @close="accountModalOpen = false" />
    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />
    <TypographyDialog :open="typographyOpen" @close="typographyOpen = false" />
    <MdSnackbarHost />
    <MdConfirmHost />
  </div>
</template>
