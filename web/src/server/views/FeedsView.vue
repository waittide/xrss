<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  LuAlertTriangle,
  LuCheckCheck,
  LuCompass,
  LuPencil,
  LuPlus,
  LuRefreshCw,
  LuRss,
  LuSearch,
  LuTrash2,
} from 'vue-icons-plus/lu'
import {
  MdButton,
  MdCard,
  MdDialog,
  MdEmptyState,
  MdIconButton,
  MdSelect,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'
import type { DiscoveredFeedDto, FeedDto } from '@/types/api'

const { t } = useI18n()
const router = useRouter()
const rss = useRssStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const filterCategoryId = ref<number | undefined>(undefined)
const feedSearch = ref('')

// Add Feed dialog state
const addOpen = ref(false)
const addUrl = ref('')
const addTitle = ref('')
const addCategoryId = ref<number | undefined>(undefined)
const addCrawler = ref(false)
const discovering = ref(false)
const discovered = ref<DiscoveredFeedDto[]>([])
const creating = ref(false)

// Edit Feed dialog state
const editOpen = ref(false)
const editingFeed = ref<FeedDto | null>(null)
const editForm = ref({
  title: '',
  feed_url: '',
  category_id: 0,
  crawler: false,
  disabled: false,
  ignore_http_cache: false,
  hide_globally: false,
  user_agent: '',
  scraper_rules: '',
  rewrite_rules: '',
  blocklist_rules: '',
  keeplist_rules: '',
})
const savingEdit = ref(false)

onMounted(() => {
  void rss.loadCategoriesAndFeeds()
})

const categoryOptions = computed(() =>
  rss.categories.map((cat) => ({
    value: String(cat.id),
    label: cat.title,
    badge: cat.feed_count,
  })),
)

const filterCategoryOptions = computed(() => [
  {
    value: 'all',
    label: t('reader.allFeeds'),
    badge: rss.feeds.length,
  },
  ...rss.categories.map((cat) => ({
    value: String(cat.id),
    label: cat.title,
    badge: cat.feed_count,
  })),
])

const visibleFeeds = computed(() => {
  const q = feedSearch.value.trim().toLowerCase()
  return rss.feeds.filter((f) => {
    if (filterCategoryId.value && f.category_id !== filterCategoryId.value) return false
    if (!q) return true
    return (
      f.title.toLowerCase().includes(q) ||
      f.feed_url.toLowerCase().includes(q) ||
      f.category_title.toLowerCase().includes(q)
    )
  })
})

function selectDiscovered(item: DiscoveredFeedDto): void {
  addUrl.value = item.url
  addTitle.value = item.title
}

function openAddDialog(): void {
  addUrl.value = ''
  addTitle.value = ''
  addCategoryId.value = rss.categories[0]?.id
  addCrawler.value = false
  discovered.value = []
  addOpen.value = true
}

async function handleDiscover(): Promise<void> {
  if (!addUrl.value.trim()) return
  discovering.value = true
  try {
    discovered.value = await rss.discover(addUrl.value.trim())
    if (discovered.value.length === 1) {
      addUrl.value = discovered.value[0].url
      if (!addTitle.value) addTitle.value = discovered.value[0].title
    }
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    discovering.value = false
  }
}

async function handleCreateFeed(): Promise<void> {
  if (!addUrl.value.trim()) return
  creating.value = true
  try {
    await rss.createFeed({
      feed_url: addUrl.value.trim(),
      category_id: addCategoryId.value,
      title: addTitle.value.trim() || undefined,
      crawler: addCrawler.value,
    })
    addOpen.value = false
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    creating.value = false
  }
}

function openEditDialog(feed: FeedDto): void {
  editingFeed.value = feed
  editForm.value = {
    title: feed.title,
    feed_url: feed.feed_url,
    category_id: feed.category_id,
    crawler: feed.crawler,
    disabled: feed.disabled,
    ignore_http_cache: feed.ignore_http_cache,
    hide_globally: feed.hide_globally,
    user_agent: feed.user_agent,
    scraper_rules: feed.scraper_rules,
    rewrite_rules: feed.rewrite_rules,
    blocklist_rules: feed.blocklist_rules,
    keeplist_rules: feed.keeplist_rules,
  }
  editOpen.value = true
}

async function handleSaveEdit(): Promise<void> {
  if (!editingFeed.value) return
  savingEdit.value = true
  try {
    await rss.updateFeed(editingFeed.value.id, editForm.value)
    editOpen.value = false
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingEdit.value = false
  }
}

async function handleRefreshAll(): Promise<void> {
  try {
    const summary = await rss.refreshAllFeeds()
    snackbar.show(`${t('common.refreshed')} (+${summary.new_entries})`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleRefreshFeed(feed: FeedDto): Promise<void> {
  try {
    const res = await rss.refreshFeed(feed.id)
    snackbar.show(`${feed.title}: +${res.new_entries}`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleMarkRead(feed: FeedDto): Promise<void> {
  try {
    await rss.markAllRead({ feedId: feed.id })
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleDeleteFeed(feed: FeedDto): Promise<void> {
  const ok = await confirm.ask({
    title: t('feeds.delete'),
    message: t('feeds.confirmDelete', { title: feed.title }),
    confirmText: t('feeds.delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await rss.deleteFeed(feed.id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}
</script>

<template>
  <div class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8">
    <div class="w-full max-w-5xl mx-auto flex flex-col gap-5">
      <!-- Header -->
      <div class="flex flex-wrap items-center justify-between gap-3">
        <h1 class="text-headline-medium font-medium text-on-surface">{{ t('feeds.title') }}</h1>
        <div class="flex items-center gap-2">
          <MdButton variant="tonal" :loading="rss.refreshing" @click="handleRefreshAll">
            <LuRefreshCw class="size-4" />
            <span>{{ t('feeds.refreshAll') }}</span>
          </MdButton>
          <MdButton @click="openAddDialog">
            <LuPlus class="size-4" />
            <span>{{ t('feeds.addFeed') }}</span>
          </MdButton>
        </div>
      </div>

      <!-- Single-row Category Select & Search Bar -->
      <div v-if="rss.categories.length || rss.feeds.length" class="flex flex-col sm:flex-row sm:items-center gap-2.5">
        <MdSelect
          v-if="rss.categories.length"
          :model-value="filterCategoryId ? String(filterCategoryId) : 'all'"
          variant="pill"
          class="w-full sm:w-64 shrink-0"
          :searchable="rss.categories.length > 5"
          :options="filterCategoryOptions"
          @update:model-value="(v) => (filterCategoryId = v === 'all' ? undefined : Number(v))"
        />

        <div class="relative flex-1 min-w-0">
          <LuSearch
            class="size-4 text-on-surface-variant absolute left-3.5 top-1/2 -translate-y-1/2 pointer-events-none"
          />
          <input
            v-model="feedSearch"
            type="search"
            :placeholder="t('reader.searchPlaceholder')"
            class="w-full h-9 pl-10 pr-4 rounded-corner-full bg-surface-container-high text-body-medium text-on-surface placeholder:text-on-surface-variant outline-none border border-transparent focus:border-primary"
          />
        </div>
      </div>

      <!-- Feed list -->
      <MdEmptyState
        v-if="!visibleFeeds.length"
        :title="t('feeds.noFeeds')"
        :description="t('feeds.noFeedsHint')"
      >
        <template #icon>
          <LuRss class="size-7" />
        </template>
        <template #action>
          <MdButton @click="openAddDialog">
            <LuPlus class="size-4" />
            <span>{{ t('feeds.addFeed') }}</span>
          </MdButton>
        </template>
      </MdEmptyState>

      <div v-else class="grid grid-cols-1 md:grid-cols-2 gap-3.5">
        <MdCard
          v-for="feed in visibleFeeds"
          :key="feed.id"
          variant="filled"
          padding="md"
          class="flex flex-col gap-3"
        >
          <div class="flex items-start justify-between gap-3">
            <div
              class="flex items-start gap-3 min-w-0 cursor-pointer flex-1"
              @click="router.push({ name: 'unread', query: { feed_id: String(feed.id) } })"
            >
              <div
                class="size-10 rounded-corner-md bg-surface-container-high flex items-center justify-center shrink-0 overflow-hidden"
              >
                <img
                  v-if="feed.icon_id"
                  :src="`/api/v1/icons/${feed.icon_id}`"
                  alt=""
                  class="size-full object-cover"
                />
                <LuRss v-else class="size-5 text-primary" />
              </div>
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2">
                  <h2 class="text-title-medium text-on-surface truncate hover:text-primary">
                    {{ feed.title }}
                  </h2>
                  <span
                    v-if="feed.unread_count > 0"
                    class="px-2 py-0.5 rounded-corner-full bg-primary-container text-on-primary-container text-label-small shrink-0"
                  >
                    {{ feed.unread_count }}
                  </span>
                </div>
                <p class="text-body-small text-on-surface-variant truncate">{{ feed.feed_url }}</p>
                <div class="flex flex-wrap items-center gap-2 mt-1">
                  <span class="px-2 py-0.5 rounded-corner-xs bg-surface-container-highest text-label-small text-on-surface-variant">
                    {{ feed.category_title }}
                  </span>
                  <span
                    v-if="feed.disabled"
                    class="px-2 py-0.5 rounded-corner-xs bg-warning-container text-on-warning-container text-label-small"
                  >
                    {{ t('feeds.disabled') }}
                  </span>
                </div>
              </div>
            </div>
          </div>

          <div
            v-if="feed.parsing_error_count > 0"
            class="flex items-center gap-2 px-3 py-2 rounded-corner-md bg-error-container text-on-error-container text-body-small"
          >
            <LuAlertTriangle class="size-4 shrink-0" />
            <span class="truncate">
              {{ t('feeds.errorCount', { count: feed.parsing_error_count }) }}:
              {{ feed.parsing_error_message }}
            </span>
          </div>

          <div class="flex items-center justify-end gap-1 pt-1 border-t border-outline-variant/30">
            <MdIconButton :title="t('feeds.refresh')" @click="handleRefreshFeed(feed)">
              <LuRefreshCw class="size-4" />
            </MdIconButton>
            <MdIconButton :title="t('feeds.markRead')" @click="handleMarkRead(feed)">
              <LuCheckCheck class="size-4" />
            </MdIconButton>
            <MdIconButton :title="t('feeds.edit')" @click="openEditDialog(feed)">
              <LuPencil class="size-4" />
            </MdIconButton>
            <MdIconButton :title="t('feeds.delete')" @click="handleDeleteFeed(feed)">
              <LuTrash2 class="size-4 text-error" />
            </MdIconButton>
          </div>
        </MdCard>
      </div>
    </div>

    <!-- Add Feed Dialog -->
    <MdDialog :open="addOpen" :title="t('feeds.addFeed')" @close="addOpen = false">
      <div class="flex flex-col gap-3.5">
        <div class="flex flex-col sm:flex-row sm:items-end gap-2">
          <MdTextField
            v-model="addUrl"
            :label="t('feeds.feedUrl')"
            placeholder="https://example.com or https://example.com/rss.xml"
            class="flex-1"
          />
          <MdButton
            variant="tonal"
            :loading="discovering"
            class="shrink-0 h-11 self-end sm:self-auto"
            @click="handleDiscover"
          >
            <LuCompass class="size-4" />
            <span>{{ t('feeds.discover') }}</span>
          </MdButton>
        </div>

        <div
          v-if="discovered.length"
          class="flex flex-col gap-1.5 p-3 rounded-corner-lg bg-surface-container"
        >
          <span class="text-label-medium text-on-surface-variant">{{ t('feeds.discoveredHint') }}</span>
          <button
            v-for="item in discovered"
            :key="item.url"
            type="button"
            class="text-left px-3 py-2 rounded-corner-md hover:bg-secondary-container/60 transition-colors cursor-pointer"
            @click="selectDiscovered(item)"
          >
            <div class="text-label-large text-on-surface">{{ item.title }}</div>
            <div class="text-body-small text-on-surface-variant truncate">
              [{{ item.feed_type.toUpperCase() }}] {{ item.url }}
            </div>
          </button>
        </div>

        <MdSelect
          :model-value="addCategoryId ? String(addCategoryId) : ''"
          :label="t('feeds.category')"
          :options="categoryOptions"
          @update:model-value="(v) => (addCategoryId = v ? Number(v) : undefined)"
        />

        <MdTextField v-model="addTitle" :label="t('feeds.customTitle')" />
        <MdSwitch v-model="addCrawler" :label="t('feeds.crawler')" />
      </div>

      <template #actions>
        <MdButton variant="text" @click="addOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="creating" @click="handleCreateFeed">{{ t('feeds.addFeed') }}</MdButton>
      </template>
    </MdDialog>

    <!-- Edit Feed Dialog -->
    <MdDialog :open="editOpen" :title="t('feeds.editTitle')" max-width="max-w-xl" @close="editOpen = false">
      <div class="flex flex-col gap-3.5">
        <MdTextField v-model="editForm.title" :label="t('feeds.customTitle')" />
        <MdTextField v-model="editForm.feed_url" :label="t('feeds.feedUrl')" />
        <MdSelect
          :model-value="String(editForm.category_id)"
          :label="t('feeds.category')"
          :options="categoryOptions"
          @update:model-value="(v) => (editForm.category_id = Number(v))"
        />
        <MdTextField v-model="editForm.user_agent" :label="t('feeds.userAgent')" />
        <MdTextField v-model="editForm.scraper_rules" :label="t('feeds.scraperRules')" />
        <MdTextField v-model="editForm.rewrite_rules" :label="t('feeds.rewriteRules')" />
        <MdTextField v-model="editForm.blocklist_rules" :label="t('feeds.blocklistRules')" />
        <MdTextField v-model="editForm.keeplist_rules" :label="t('feeds.keeplistRules')" />
        <MdSwitch v-model="editForm.crawler" :label="t('feeds.crawler')" />
        <MdSwitch v-model="editForm.disabled" :label="t('feeds.disabled')" />
        <MdSwitch v-model="editForm.ignore_http_cache" :label="t('feeds.ignoreCache')" />
        <MdSwitch v-model="editForm.hide_globally" :label="t('feeds.hideGlobally')" />
      </div>

      <template #actions>
        <MdButton variant="text" @click="editOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="savingEdit" @click="handleSaveEdit">{{ t('common.save') }}</MdButton>
      </template>
    </MdDialog>
  </div>
</template>
