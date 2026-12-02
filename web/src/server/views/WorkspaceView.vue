<script setup lang="ts">
import { computed, onBeforeUnmount, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { SplitterGroup, SplitterPanel, SplitterResizeHandle } from 'reka-ui'
import { LuX } from 'vue-icons-plus/lu'
import { Button } from '@/components/ui'
import type { ClientCategoryDto, ClientEntryDto, ClientFeedDto } from '@/client/api'
import ArticleFlowPane from '@/client/components/ArticleFlowPane.vue'
import DesktopFilterRail from '@/client/components/DesktopFilterRail.vue'
import FeedOptionSheet from '@/client/components/FeedOptionSheet.vue'
import FeedsPane from '@/client/components/FeedsPane.vue'
import GroupOptionSheet from '@/client/components/GroupOptionSheet.vue'
import ReadYouFilterBar from '@/client/components/ReadYouFilterBar.vue'
import ReadingPane from '@/client/components/ReadingPane.vue'
import SubscribeModal from '@/client/components/SubscribeModal.vue'
import TypographyDialog from '@/client/components/TypographyDialog.vue'
import { useNavigationStack } from '@/client/composables/useNavigationStack'
import {
  registerCategoryOrderSync,
  useClientStore,
  type FlowFilter,
} from '@/client/stores/client'
import { htmlToPlainText } from '@/client/utils/reading'
import { useAuthStore } from '@/stores/auth'
import { useSnackbarStore } from '@/stores/snackbar'
import { loadServerFonts } from '@/theme/customFonts'

const route = useRoute()
const router = useRouter()
const auth = useAuthStore()
const client = useClientStore()
const snackbar = useSnackbarStore()

const listPane = ref<'feeds' | 'flow'>('feeds')
const mobileShowReading = ref(false)
const subscribeModalOpen = ref(false)
const typographyOpen = ref(false)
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
  if (isCompactViewport.value) {
    if (mobileShowReading.value) depth += 2
    else if (listPane.value === 'flow') depth += 1
  }
  if (lightboxSrc.value) depth += 1
  if (editingFeed.value) depth += 1
  if (editingCategory.value) depth += 1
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
  if (subscribeModalOpen.value) {
    subscribeModalOpen.value = false
    return
  }
  if (typographyOpen.value) {
    typographyOpen.value = false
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

onMounted(async () => {
  window.addEventListener('keydown', onGlobalKeydown)
  if (Array.isArray(auth.user?.preferences?.category_order)) {
    client.hydrateCategoryOrder('server', auth.user.preferences.category_order)
  }
  registerCategoryOrderSync(async (order) => {
    if (!auth.user) return
    await auth.updateMe({
      preferences: {
        ...auth.user.preferences,
        category_order: order,
      },
    })
  })
  const initialFilter = route.query.filter
  if (
    initialFilter === 'starred' ||
    initialFilter === 'unread' ||
    initialFilter === 'read' ||
    initialFilter === 'all'
  ) {
    client.filter = initialFilter
  }
  try {
    await Promise.all([loadServerFonts(), client.init()])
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
  registerCategoryOrderSync(null)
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
  if (client.filter === next && listPane.value === 'flow') {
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

function onSplitResize(size: number): void {
  if (!Number.isFinite(size)) return
  const clamped = Math.min(52, Math.max(22, Math.round(size * 10) / 10))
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
  if (editingFeed.value || editingCategory.value || subscribeModalOpen.value || typographyOpen.value) {
    return
  }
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
  <div class="flex h-dvh w-full flex-col overflow-hidden bg-background text-foreground select-none md:flex-row">
    <DesktopFilterRail
      :settings-open="false"
      @select-filter="selectDesktopFilter"
      @open-subscribe="subscribeModalOpen = true"
      @toggle-settings="router.push('/settings')"
    />

    <!-- Expanded (>= 840px) Resizable shadcn Split Pane -->
    <SplitterGroup
      v-if="!isCompactViewport"
      direction="horizontal"
      class="flex-1 min-w-0 h-full"
    >
      <SplitterPanel
        :default-size="splitRatio"
        :min-size="22"
        :max-size="52"
        class="h-full min-w-0 overflow-hidden"
        @resize="onSplitResize"
      >
        <FeedsPane
          v-show="listPane === 'feeds'"
          :settings-open="false"
          :refreshing="client.refreshing"
          @select-scope="selectScope"
          @open-feed-options="(f) => (editingFeed = f)"
          @open-group-options="(c) => (editingCategory = c)"
          @open-subscribe="subscribeModalOpen = true"
          @open-accounts="router.push('/settings')"
          @toggle-settings="router.push('/settings')"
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
      </SplitterPanel>

      <SplitterResizeHandle
        aria-label="调整文章列表与阅读栏宽度"
        class="relative flex w-px items-center justify-center bg-border transition-colors hover:bg-primary/50 focus-visible:outline-none data-[state=drag]:bg-primary after:absolute after:inset-y-0 after:-left-1.5 after:-right-1.5 after:content-['']"
      />

      <SplitterPanel class="h-full min-w-0 overflow-hidden">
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
      </SplitterPanel>
    </SplitterGroup>

    <!-- Compact (< 840px) Single-Pane Flow -->
    <template v-else>
      <FeedsPane
        v-show="!mobileShowReading && listPane === 'feeds'"
        :settings-open="false"
        :refreshing="client.refreshing"
        @select-scope="selectScope"
        @open-feed-options="(f) => (editingFeed = f)"
        @open-group-options="(c) => (editingCategory = c)"
        @open-subscribe="subscribeModalOpen = true"
        @open-accounts="router.push('/settings')"
        @toggle-settings="router.push('/settings')"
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
      <div
        v-if="lightboxSrc"
        class="fixed inset-0 z-[100] flex items-center justify-center bg-black/85 p-4 cursor-zoom-out"
        @click="lightboxSrc = null"
      >
        <Button
          variant="secondary"
          size="icon"
          class="fixed right-[max(1rem,var(--safe-area-right))] top-[max(1rem,var(--safe-area-top))] rounded-full"
          aria-label="关闭大图"
          @click.stop="lightboxSrc = null"
        >
          <LuX class="size-4" />
        </Button>
        <img
          :src="lightboxSrc"
          alt=""
          class="max-h-[90vh] max-w-[94vw] rounded-lg object-contain shadow-2xl"
          @click.stop
        />
      </div>
    </Teleport>

    <SubscribeModal :open="subscribeModalOpen" @close="subscribeModalOpen = false" />
    <TypographyDialog :open="typographyOpen" @close="typographyOpen = false" />
    <FeedOptionSheet :feed="editingFeed" @close="editingFeed = null" />
    <GroupOptionSheet
      :category="editingCategory"
      :feed-count="editingCategoryFeedCount"
      @close="editingCategory = null"
    />
  </div>
</template>
