<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import {
  LuArrowLeft,
  LuBookOpen,
  LuCheck,
  LuCheckCheck,
  LuChevronDown,
  LuChevronRight,
  LuExternalLink,
  LuFileText,
  LuInbox,
  LuLayers,
  LuPlus,
  LuRefreshCw,
  LuRss,
  LuSearch,
  LuSettings,
  LuSparkles,
  LuStar,
  LuType,
  LuVolume2,
  LuVolumeX,
  LuX,
} from 'vue-icons-plus/lu'
import { MdConfirmHost, MdEmptyState, MdIconButton, MdSnackbarHost } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { useThemeStore } from '@/stores/theme'
import type { ClientEntryDto } from './api'
import AccountModal from './components/AccountModal.vue'
import SettingsPage from './components/SettingsPage.vue'
import SubscribeModal from './components/SubscribeModal.vue'
import TypographyDialog from './components/TypographyDialog.vue'
import { useClientStore, type FlowFilter } from './stores/client'
import { applyBionicReading, extractFirstImage, htmlToPlainText } from './utils/reading'

useThemeStore()
const client = useClientStore()
const snackbar = useSnackbarStore()

const mobilePane = ref<'feeds' | 'flow' | 'reading'>('flow')
const collapsedCats = ref<Record<string, boolean>>({})
const accountModalOpen = ref(false)
const subscribeModalOpen = ref(false)
const typographyOpen = ref(false)
const settingsOpen = ref(false)
const lightboxSrc = ref<string | null>(null)
const speaking = ref(false)

onMounted(async () => {
  try {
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
  stopTts()
})

const flowTitle = computed(() => {
  if (client.selectedFeedId) {
    const f = client.sidebar.feeds.find((x) => x.id === client.selectedFeedId)
    if (f) return f.title
  }
  if (client.selectedCategoryId) {
    const c = client.sidebar.categories.find((x) => x.id === client.selectedCategoryId)
    if (c) return c.title
  }
  if (client.filter === 'starred') return '星标文章'
  if (client.filter === 'unread') return '未读文章'
  return '全部文章'
})

const renderedArticleHtml = computed(() => {
  const entry = client.selectedEntry
  if (!entry) return ''
  return client.readerPrefs.bionicReading
    ? applyBionicReading(entry.content)
    : entry.content
})

const articleStyle = computed(() => {
  const p = client.readerPrefs
  const family =
    p.fontFamily === 'serif'
      ? 'Georgia, "Noto Serif SC", "Songti SC", serif'
      : p.fontFamily === 'mono'
        ? 'ui-monospace, SFMono-Regular, Menlo, monospace'
        : 'var(--font-sans)'
  return {
    '--rss-font-size': `${p.fontSize}px`,
    '--rss-line-height': String(p.lineHeight),
    fontFamily: family,
  }
})

const articleMaxWidthClass = computed(() => {
  if (client.readerPrefs.maxWidth === 'narrow') return 'max-w-xl'
  if (client.readerPrefs.maxWidth === 'wide') return 'max-w-4xl'
  return 'max-w-2xl'
})

function feedsInCategory(catId: string) {
  return client.sidebar.feeds.filter((f) => f.category_id === catId)
}

function toggleCategoryCollapse(catId: string): void {
  collapsedCats.value[catId] = !collapsedCats.value[catId]
}

async function selectScope(opts: { categoryId?: string | null; feedId?: string | null }): Promise<void> {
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
  try {
    await client.fetchFullContent(entry)
    snackbar.show('已提取原文正文')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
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

function toggleTts(): void {
  if (typeof window === 'undefined' || !('speechSynthesis' in window)) {
    snackbar.show('当前平台不支持系统语音朗读', 'error')
    return
  }
  if (speaking.value) {
    stopTts()
    return
  }
  const entry = client.selectedEntry
  if (!entry) return
  const plain = `${entry.title}. ${htmlToPlainText(entry.content)}`
  if (!plain.trim()) return
  window.speechSynthesis.cancel()
  const utter = new SpeechSynthesisUtterance(plain)
  utter.onend = () => {
    speaking.value = false
  }
  utter.onerror = () => {
    speaking.value = false
  }
  speaking.value = true
  window.speechSynthesis.speak(utter)
}

function stopTts(): void {
  if (typeof window !== 'undefined' && 'speechSynthesis' in window) {
    window.speechSynthesis.cancel()
  }
  speaking.value = false
}

function formatDate(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleString(undefined, {
    month: 'short',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
  })
}
</script>

<template>
  <div class="h-dvh w-full flex flex-col sm:flex-row overflow-hidden bg-surface text-on-surface select-none">
    <!-- COLUMN 1: Feeds Sidebar (ReadYou FeedsPage) -->
    <aside
      class="flex-1 min-h-0 sm:flex-none flex-col w-full sm:w-68 lg:w-72 shrink-0 bg-surface-container border-r border-outline-variant/40 overflow-hidden"
      :class="!settingsOpen && mobilePane === 'feeds' ? 'flex' : 'hidden sm:flex'"
    >
      <!-- Sidebar Header -->
      <div class="flex items-center justify-between gap-2 px-3.5 pt-[max(0.875rem,env(safe-area-inset-top))] pb-2.5 border-b border-outline-variant/30 mb-2">
        <div class="flex items-center gap-2.5 min-w-0">
          <div
            class="size-9 rounded-corner-lg bg-primary text-on-primary flex items-center justify-center shrink-0 shadow-elevation-1"
          >
            <LuRss class="size-4.5" />
          </div>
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

      <!-- All Feeds Entry -->
      <div class="px-2.5 pb-1">
        <button
          type="button"
          class="w-full flex items-center justify-between gap-2 px-3.5 h-11 rounded-corner-full text-label-large transition-colors cursor-pointer"
          :class="
            !client.selectedCategoryId && !client.selectedFeedId
              ? 'bg-secondary-container text-on-secondary-container font-medium'
              : 'text-on-surface hover:bg-on-surface/6'
          "
          @click="selectScope({ categoryId: null, feedId: null })"
        >
          <span class="flex items-center gap-2.5">
            <LuLayers class="size-4.5" />
            <span>全部订阅</span>
          </span>
          <span
            v-if="client.sidebar.total_unread > 0"
            class="px-2 py-0.5 rounded-corner-full bg-primary text-on-primary text-label-small"
          >
            {{ client.sidebar.total_unread }}
          </span>
        </button>
      </div>

      <!-- Categories & Feeds Tree -->
      <div class="flex-1 overflow-y-auto px-2.5 py-1.5 flex flex-col gap-1 pb-20 sm:pb-4">
        <div
          v-for="cat in client.sidebar.categories"
          :key="cat.id"
          class="flex flex-col gap-0.5"
        >
          <div
            class="flex items-center gap-1 h-10 px-2 rounded-corner-full transition-colors"
            :class="
              client.selectedCategoryId === cat.id && !client.selectedFeedId
                ? 'bg-secondary-container text-on-secondary-container font-medium'
                : 'text-on-surface hover:bg-on-surface/6'
            "
          >
            <button
              type="button"
              class="size-7 flex items-center justify-center rounded-corner-full hover:bg-on-surface/8 cursor-pointer shrink-0"
              @click="toggleCategoryCollapse(cat.id)"
            >
              <LuChevronRight v-if="collapsedCats[cat.id]" class="size-4" />
              <LuChevronDown v-else class="size-4" />
            </button>
            <button
              type="button"
              class="flex-1 flex items-center justify-between gap-2 min-w-0 text-left text-label-large cursor-pointer pr-2"
              @click="selectScope({ categoryId: cat.id, feedId: null })"
            >
              <span class="truncate">{{ cat.title }}</span>
              <span v-if="cat.unread_count > 0" class="text-label-small opacity-75 shrink-0">
                {{ cat.unread_count }}
              </span>
            </button>
          </div>

          <div v-if="!collapsedCats[cat.id]" class="flex flex-col gap-0.5 pl-4">
            <button
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              type="button"
              class="flex items-center justify-between gap-2 h-9 px-3 rounded-corner-full text-body-medium transition-colors cursor-pointer"
              :class="
                client.selectedFeedId === feed.id
                  ? 'bg-primary-container text-on-primary-container font-medium'
                  : 'text-on-surface-variant hover:bg-on-surface/6'
              "
              @click="selectScope({ categoryId: cat.id, feedId: feed.id })"
            >
              <span class="flex items-center gap-2 min-w-0">
                <img
                  v-if="feed.icon_url"
                  :src="feed.icon_url"
                  alt=""
                  class="size-4 rounded-corner-xs shrink-0 object-cover"
                />
                <LuRss v-else class="size-3.5 shrink-0 opacity-70" />
                <span class="truncate">{{ feed.title }}</span>
              </span>
              <span v-if="feed.unread_count > 0" class="text-label-small shrink-0 opacity-80">
                {{ feed.unread_count }}
              </span>
            </button>
          </div>
        </div>
      </div>
    </aside>

    <!-- FULL-PAGE SETTINGS VIEW -->
    <SettingsPage
      v-if="settingsOpen"
      @back="settingsOpen = false"
      @add-account="accountModalOpen = true"
    />

    <!-- COLUMN 2: Flow Article Stream (ReadYou FlowPage) -->
    <section
      v-if="!settingsOpen"
      class="flex-1 min-h-0 flex-col w-full lg:w-[390px] xl:w-[420px] lg:flex-none shrink-0 bg-surface-container-low border-r border-outline-variant/40 overflow-hidden"
      :class="[
        mobilePane === 'flow' ? 'flex' : 'hidden',
        client.selectedEntry ? 'sm:hidden lg:flex' : 'sm:flex',
      ]"
    >
      <!-- Flow Header -->
      <div class="flex flex-col gap-2.5 px-3.5 pb-3.5 pt-[max(0.875rem,env(safe-area-inset-top))] border-b border-outline-variant/35">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-1.5 min-w-0">
            <MdIconButton class="sm:hidden" @click="mobilePane = 'feeds'">
              <LuRss class="size-5" />
            </MdIconButton>
            <h1 class="text-title-large font-medium text-on-surface truncate">{{ flowTitle }}</h1>
          </div>
          <div class="flex items-center gap-0.5 shrink-0">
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

        <!-- ReadYou Signature 3-Way Filter Segmented Bar -->
        <div class="grid grid-cols-3 p-1 rounded-corner-full bg-surface-container-high gap-1">
          <button
            type="button"
            class="flex items-center justify-center gap-1.5 h-8 rounded-corner-full text-label-large transition-colors cursor-pointer"
            :class="
              client.filter === 'starred'
                ? 'bg-secondary-container text-on-secondary-container shadow-elevation-1'
                : 'text-on-surface-variant hover:text-on-surface'
            "
            @click="setFilter('starred')"
          >
            <LuStar class="size-3.5" />
            <span>星标</span>
          </button>
          <button
            type="button"
            class="flex items-center justify-center gap-1.5 h-8 rounded-corner-full text-label-large transition-colors cursor-pointer"
            :class="
              client.filter === 'unread'
                ? 'bg-secondary-container text-on-secondary-container shadow-elevation-1'
                : 'text-on-surface-variant hover:text-on-surface'
            "
            @click="setFilter('unread')"
          >
            <LuInbox class="size-3.5" />
            <span>未读</span>
          </button>
          <button
            type="button"
            class="flex items-center justify-center gap-1.5 h-8 rounded-corner-full text-label-large transition-colors cursor-pointer"
            :class="
              client.filter === 'all'
                ? 'bg-secondary-container text-on-secondary-container shadow-elevation-1'
                : 'text-on-surface-variant hover:text-on-surface'
            "
            @click="setFilter('all')"
          >
            <LuBookOpen class="size-3.5" />
            <span>全部</span>
          </button>
        </div>

        <!-- Search Pill -->
        <div
          class="flex items-center gap-2 h-9 px-3.5 rounded-corner-full bg-surface-container-high text-on-surface"
        >
          <LuSearch class="size-4 text-on-surface-variant shrink-0" />
          <input
            v-model="client.search"
            type="search"
            placeholder="搜索文章..."
            class="w-full bg-transparent text-body-medium outline-none placeholder:text-on-surface-variant/70"
          />
        </div>
      </div>

      <!-- Article Stream Cards -->
      <div class="flex-1 overflow-y-auto p-2.5 flex flex-col gap-2 pb-20 sm:pb-4">
        <div
          v-if="client.loadingEntries && !client.entries.length"
          class="py-10 text-center text-body-medium text-on-surface-variant"
        >
          加载中...
        </div>

        <MdEmptyState
          v-else-if="!client.entries.length"
          title="这里很安静"
          description="点击「订阅」添加 RSS 源，或切换筛选器查看已读/全部文章。"
        >
          <template #icon><LuInbox class="size-7" /></template>
        </MdEmptyState>

        <article
          v-for="entry in client.entries"
          :key="entry.id"
          class="flex gap-3 p-3.5 rounded-corner-xl transition-all duration-150 cursor-pointer"
          :class="[
            client.selectedEntry?.id === entry.id
              ? 'bg-secondary-container text-on-secondary-container'
              : 'bg-surface hover:bg-surface-container-high',
            entry.status === 'read' ? 'opacity-72' : '',
          ]"
          @click="handleOpenEntry(entry)"
        >
          <div class="flex-1 min-w-0 flex flex-col gap-1.5">
            <div class="flex items-center gap-1.5 text-label-small text-on-surface-variant">
              <span
                v-if="entry.status === 'unread'"
                class="size-2 rounded-corner-full bg-primary shrink-0"
              />
              <span class="truncate font-medium">{{ entry.feed_title }}</span>
              <span class="shrink-0">· {{ formatDate(entry.published_at) }}</span>
              <LuStar v-if="entry.starred" class="size-3 text-warning fill-current shrink-0 ml-auto" />
            </div>

            <h2
              class="text-title-small text-on-surface line-clamp-2 leading-snug"
              :class="entry.status === 'unread' ? 'font-semibold' : 'font-normal'"
            >
              {{ entry.title }}
            </h2>

            <p class="text-body-small text-on-surface-variant line-clamp-2">
              {{ htmlToPlainText(entry.content).slice(0, 110) }}
            </p>
          </div>

          <img
            v-if="client.readerPrefs.showThumbnails && extractFirstImage(entry.content)"
            :src="extractFirstImage(entry.content)!"
            alt=""
            loading="lazy"
            class="size-20 rounded-corner-lg object-cover shrink-0 self-center bg-surface-container-highest"
          />
        </article>
      </div>
    </section>

    <!-- COLUMN 3: Reading Pane (ReadYou ReadingPage) -->
    <main
      v-if="!settingsOpen"
      class="flex-1 min-w-0 min-h-0 flex-col bg-surface overflow-hidden select-text"
      :class="[
        mobilePane === 'reading' ? 'flex' : 'hidden',
        client.selectedEntry ? 'sm:flex' : 'lg:flex',
      ]"
    >
      <template v-if="client.selectedEntry">
        <!-- Sticky MD3 Reading Toolbar -->
        <header
          class="flex items-center justify-between gap-2 min-h-14 px-3.5 pt-[env(safe-area-inset-top)] border-b border-outline-variant/35 bg-surface-container-low shrink-0 select-none"
        >
          <div class="flex items-center gap-1 min-w-0">
            <MdIconButton
              class="lg:hidden"
              title="返回列表"
              @click="
                stopTts();
                mobilePane = 'flow';
                client.selectedEntry = null
              "
            >
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <span class="text-label-large text-on-surface-variant truncate">
              {{ client.selectedEntry.feed_title }}
            </span>
          </div>

          <div class="flex items-center gap-0.5 shrink-0">
            <MdIconButton
              :disabled="client.fetchingContent || !client.selectedEntry.url"
              title="抓取全文 (Readability)"
              @click="handleFetchFull(client.selectedEntry)"
            >
              <LuFileText
                class="size-5"
                :class="client.fetchingContent ? 'animate-pulse text-primary' : ''"
              />
            </MdIconButton>
            <MdIconButton
              :active="client.readerPrefs.bionicReading"
              title="仿生阅读 (Bionic Reading)"
              @click="client.readerPrefs.bionicReading = !client.readerPrefs.bionicReading"
            >
              <LuSparkles class="size-5" />
            </MdIconButton>
            <MdIconButton
              :active="speaking"
              title="大声朗读 (TTS)"
              @click="toggleTts"
            >
              <LuVolumeX v-if="speaking" class="size-5" />
              <LuVolume2 v-else class="size-5" />
            </MdIconButton>
            <MdIconButton title="阅读排版" @click="typographyOpen = true">
              <LuType class="size-5" />
            </MdIconButton>
            <MdIconButton
              :active="client.selectedEntry.starred"
              title="星标"
              @click="handleToggleStar(client.selectedEntry)"
            >
              <LuStar
                class="size-5"
                :class="client.selectedEntry.starred ? 'fill-current' : ''"
              />
            </MdIconButton>
            <MdIconButton
              :active="client.selectedEntry.status === 'read'"
              title="切换已读/未读"
              @click="handleToggleRead(client.selectedEntry)"
            >
              <LuCheck class="size-5" />
            </MdIconButton>
            <a
              v-if="client.selectedEntry.url"
              :href="client.selectedEntry.url"
              target="_blank"
              rel="noopener noreferrer"
              title="打开原文"
              class="inline-flex size-10 items-center justify-center rounded-corner-full text-on-surface-variant hover:bg-on-surface/8"
            >
              <LuExternalLink class="size-5" />
            </a>
          </div>
        </header>

        <!-- Article Canvas -->
        <div class="flex-1 overflow-y-auto px-5 py-8 sm:px-10">
          <div class="mx-auto flex flex-col gap-6" :class="articleMaxWidthClass">
            <header class="flex flex-col gap-3 pb-5 border-b border-outline-variant/40">
              <a
                :href="client.selectedEntry.url || '#'"
                target="_blank"
                rel="noopener noreferrer"
                class="text-headline-medium font-medium text-on-surface hover:text-primary transition-colors leading-snug"
              >
                {{ client.selectedEntry.title }}
              </a>
              <div class="flex flex-wrap items-center gap-x-2.5 gap-y-1 text-body-small text-on-surface-variant">
                <span class="px-2.5 py-0.5 rounded-corner-full bg-primary-container text-on-primary-container font-medium">
                  {{ client.selectedEntry.feed_title }}
                </span>
                <span v-if="client.selectedEntry.author">{{ client.selectedEntry.author }}</span>
                <span>· {{ formatDate(client.selectedEntry.published_at) }}</span>
                <span v-if="client.selectedEntry.reading_time > 0">
                  · {{ client.selectedEntry.reading_time }} min
                </span>
              </div>
            </header>

            <!-- eslint-disable-next-line vue/no-v-html -->
            <div
              class="rss-prose [&_img]:cursor-zoom-in"
              :style="articleStyle"
              @click="onProseClick"
              v-html="renderedArticleHtml"
            />
          </div>
        </div>
      </template>

      <div v-else class="flex-1 flex items-center justify-center p-8 select-none">
        <MdEmptyState
          title="XRSS Reader"
          description="从左侧文章流中选择一篇文章开始沉浸式阅读，支持全文抽取、仿生阅读、语音朗读与 Material You 动态色彩。"
        >
          <template #icon><LuBookOpen class="size-7" /></template>
        </MdEmptyState>
      </div>
    </main>

    <!-- Compact Mobile Bottom Bar -->
    <nav
      v-if="settingsOpen || mobilePane !== 'reading'"
      class="shrink-0 flex sm:hidden items-center justify-around bg-surface-container border-t border-outline-variant/40 pt-1.5 pb-[max(0.375rem,env(safe-area-inset-bottom))]"
    >
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-1 cursor-pointer"
        :class="!settingsOpen && mobilePane === 'feeds' ? 'text-on-surface' : 'text-on-surface-variant'"
        @click="
          settingsOpen = false;
          mobilePane = 'feeds'
        "
      >
        <span
          class="px-5 py-1 rounded-corner-full"
          :class="!settingsOpen && mobilePane === 'feeds' ? 'bg-secondary-container text-on-secondary-container' : ''"
        >
          <LuRss class="size-5" />
        </span>
        <span class="text-label-small">订阅</span>
      </button>
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-1 cursor-pointer"
        :class="!settingsOpen && mobilePane === 'flow' ? 'text-on-surface' : 'text-on-surface-variant'"
        @click="
          settingsOpen = false;
          mobilePane = 'flow'
        "
      >
        <span
          class="px-5 py-1 rounded-corner-full"
          :class="!settingsOpen && mobilePane === 'flow' ? 'bg-secondary-container text-on-secondary-container' : ''"
        >
          <LuInbox class="size-5" />
        </span>
        <span class="text-label-small">阅读流</span>
      </button>
      <button
        type="button"
        class="flex flex-col items-center gap-0.5 flex-1 py-1 cursor-pointer"
        :class="settingsOpen ? 'text-on-surface' : 'text-on-surface-variant'"
        @click="settingsOpen = true"
      >
        <span
          class="px-5 py-1 rounded-corner-full"
          :class="settingsOpen ? 'bg-secondary-container text-on-secondary-container' : ''"
        >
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
