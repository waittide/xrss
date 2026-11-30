<script setup lang="ts">
import { computed, onMounted, ref, watch } from 'vue'
import { useRoute, useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  LuArrowLeft,
  LuCheck,
  LuCheckCheck,
  LuExternalLink,
  LuFileText,
  LuInbox,
  LuRefreshCw,
  LuSearch,
  LuShield,
  LuStar,
  LuTrash2,
} from 'vue-icons-plus/lu'
import { MdButton, MdChip, MdEmptyState, MdIconButton } from '@/components/ui'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'
import type { EntryDto } from '@/types/api'

const props = defineProps<{
  mode: 'unread' | 'starred' | 'history'
}>()

const { t } = useI18n()
const route = useRoute()
const router = useRouter()
const rss = useRssStore()
const snackbar = useSnackbarStore()

const searchText = ref('')
const selectedEntry = ref<EntryDto | null>(null)
const fetchingContent = ref(false)
const proxyMedia = ref<boolean>((() => {
  try {
    return localStorage.getItem('xrss.proxy_media') === '1'
  } catch {
    return false
  }
})())
const offset = ref(0)
const pageSize = 50

const activeFeedId = computed(() => {
  const raw = Number(route.query.feed_id)
  return Number.isFinite(raw) && raw > 0 ? raw : undefined
})

const activeCategoryId = computed(() => {
  const raw = Number(route.query.category_id)
  return Number.isFinite(raw) && raw > 0 ? raw : undefined
})

const pageTitle = computed(() => {
  if (activeFeedId.value) {
    const f = rss.feeds.find((x) => x.id === activeFeedId.value)
    if (f) return f.title
  }
  if (activeCategoryId.value) {
    const c = rss.categories.find((x) => x.id === activeCategoryId.value)
    if (c) return c.title
  }
  if (props.mode === 'starred') return t('nav.starred')
  if (props.mode === 'history') return t('nav.history')
  return t('nav.unread')
})

async function fetchEntries(append = false): Promise<void> {
  if (!append) {
    offset.value = 0
  }
  await rss.loadEntries({
    status: props.mode === 'unread' ? 'unread' : props.mode === 'history' ? 'read' : undefined,
    starred: props.mode === 'starred' ? true : undefined,
    feed_id: activeFeedId.value,
    category_id: activeCategoryId.value,
    search: searchText.value.trim() || undefined,
    limit: pageSize,
    offset: offset.value,
    append,
    proxy_media: proxyMedia.value,
  })
  if (!append && selectedEntry.value) {
    const found = rss.entries.find((e) => e.id === selectedEntry.value?.id)
    selectedEntry.value = found ?? null
  }
}

watch(
  [() => props.mode, activeFeedId, activeCategoryId],
  () => {
    selectedEntry.value = null
    void fetchEntries(false)
  },
  { immediate: true },
)

onMounted(() => {
  if (!rss.feeds.length) {
    void rss.loadCategoriesAndFeeds()
  }
})

let searchTimer: ReturnType<typeof setTimeout> | null = null
watch(searchText, () => {
  if (searchTimer) clearTimeout(searchTimer)
  searchTimer = setTimeout(() => {
    void fetchEntries(false)
  }, 260)
})

async function openEntry(entry: EntryDto): Promise<void> {
  selectedEntry.value = entry
  if (entry.status === 'unread') {
    try {
      await rss.setEntriesStatus([entry.id], 'read')
    } catch {
      // ignore transient error
    }
  }
}

async function toggleRead(entry: EntryDto): Promise<void> {
  const next = entry.status === 'unread' ? 'read' : 'unread'
  try {
    await rss.setEntriesStatus([entry.id], next)
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = { ...entry, status: next }
    }
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function toggleStar(entry: EntryDto): Promise<void> {
  try {
    const updated = await rss.toggleStarred(entry.id)
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = updated
    }
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleFetchFullContent(entry: EntryDto): Promise<void> {
  if (fetchingContent.value) return
  fetchingContent.value = true
  try {
    const updated = await rss.fetchEntryContent(entry.id, proxyMedia.value)
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = updated
    }
    snackbar.show(t('reader.fullContentFetched'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    fetchingContent.value = false
  }
}

function toggleProxyMedia(): void {
  proxyMedia.value = !proxyMedia.value
  try {
    localStorage.setItem('xrss.proxy_media', proxyMedia.value ? '1' : '0')
  } catch {
    // ignore
  }
  void fetchEntries(false)
}

async function handleMarkAllRead(): Promise<void> {
  try {
    await rss.markAllRead({
      feedId: activeFeedId.value,
      categoryId: activeCategoryId.value,
    })
    snackbar.show(t('common.saved'))
    await fetchEntries(false)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleRefreshAll(): Promise<void> {
  try {
    const summary = await rss.refreshAllFeeds()
    snackbar.show(`${t('common.refreshed')} (+${summary.new_entries})`)
    await fetchEntries(false)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleFlushHistory(): Promise<void> {
  try {
    await rss.flushHistory()
    snackbar.show(t('common.deleted'))
    selectedEntry.value = null
    await fetchEntries(false)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function loadMore(): Promise<void> {
  offset.value += pageSize
  await fetchEntries(true)
}

function selectCategoryFilter(categoryId?: number): void {
  const query = categoryId ? { category_id: String(categoryId) } : {}
  void router.push({ name: props.mode, query })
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

function stripExcerpt(html: string): string {
  return html.replace(/<[^>]+>/g, ' ').replace(/\s+/g, ' ').trim().slice(0, 140)
}
</script>

<template>
  <div class="flex flex-1 h-[calc(100dvh-3.5rem)] sm:h-dvh overflow-hidden">
    <!-- Entry List Pane -->
    <section
      class="flex flex-col w-full md:w-[390px] lg:w-[420px] shrink-0 border-r border-outline-variant/40 bg-surface-container-lowest"
      :class="selectedEntry ? 'hidden md:flex' : 'flex'"
    >
      <!-- Toolbar -->
      <div class="flex flex-col gap-2.5 p-3.5 border-b border-outline-variant/40 bg-surface-container-low">
        <div class="flex items-center justify-between gap-2">
          <div class="flex items-center gap-2 min-w-0">
            <h1 class="text-title-large font-medium text-on-surface truncate">{{ pageTitle }}</h1>
            <span class="text-label-medium text-on-surface-variant shrink-0">
              ({{ rss.totalEntries }})
            </span>
          </div>
          <div class="flex items-center gap-1 shrink-0">
            <MdIconButton
              :title="t('reader.refreshAll')"
              :disabled="rss.refreshing"
              @click="handleRefreshAll"
            >
              <LuRefreshCw class="size-4.5" :class="rss.refreshing ? 'animate-spin' : ''" />
            </MdIconButton>
            <MdIconButton
              v-if="mode === 'unread'"
              :title="t('reader.markAllRead')"
              @click="handleMarkAllRead"
            >
              <LuCheckCheck class="size-4.5" />
            </MdIconButton>
            <MdIconButton
              v-if="mode === 'history'"
              :title="t('reader.flushHistory')"
              @click="handleFlushHistory"
            >
              <LuTrash2 class="size-4.5" />
            </MdIconButton>
          </div>
        </div>

        <!-- Search input -->
        <div
          class="flex items-center gap-2 h-10 px-3.5 rounded-corner-full bg-surface-container-high text-on-surface"
        >
          <LuSearch class="size-4 text-on-surface-variant shrink-0" />
          <input
            v-model="searchText"
            type="search"
            :placeholder="t('reader.searchPlaceholder')"
            class="w-full bg-transparent text-body-medium outline-none placeholder:text-on-surface-variant/70"
          />
        </div>

        <!-- Category quick filter chips -->
        <div v-if="rss.categories.length > 1" class="flex items-center gap-1.5 overflow-x-auto pb-0.5">
          <MdChip
            :selected="!activeCategoryId && !activeFeedId"
            @click="selectCategoryFilter(undefined)"
          >
            {{ t('reader.allFeeds') }}
          </MdChip>
          <MdChip
            v-for="cat in rss.categories"
            :key="cat.id"
            :selected="activeCategoryId === cat.id"
            @click="selectCategoryFilter(cat.id)"
          >
            <span>{{ cat.title }}</span>
            <span v-if="cat.unread_count > 0" class="text-label-small opacity-80">
              {{ cat.unread_count }}
            </span>
          </MdChip>
        </div>
      </div>

      <!-- Entry list -->
      <div class="flex-1 overflow-y-auto divide-y divide-outline-variant/25">
        <div
          v-if="rss.loadingEntries && !rss.entries.length"
          class="p-6 text-center text-body-medium text-on-surface-variant"
        >
          {{ t('common.loading') }}
        </div>

        <MdEmptyState
          v-else-if="!rss.entries.length"
          :title="t('reader.noEntries')"
          :description="t('reader.noEntriesHint')"
        >
          <template #icon>
            <LuInbox class="size-7" />
          </template>
        </MdEmptyState>

        <article
          v-for="entry in rss.entries"
          :key="entry.id"
          class="flex flex-col gap-1.5 px-4 py-3.5 cursor-pointer transition-colors duration-150"
          :class="[
            selectedEntry?.id === entry.id
              ? 'bg-secondary-container/70'
              : 'hover:bg-surface-container-low',
            entry.status === 'read' ? 'opacity-72' : '',
          ]"
          @click="openEntry(entry)"
        >
          <div class="flex items-center justify-between gap-2 text-label-small text-on-surface-variant">
            <div class="flex items-center gap-1.5 min-w-0">
              <img
                v-if="entry.feed.icon_id"
                :src="`/api/v1/icons/${entry.feed.icon_id}`"
                alt=""
                class="size-4 rounded-corner-xs shrink-0 object-cover"
              />
              <span class="truncate font-medium">{{ entry.feed.title }}</span>
            </div>
            <div class="flex items-center gap-1.5 shrink-0">
              <LuStar v-if="entry.starred" class="size-3.5 text-warning fill-current" />
              <span>{{ formatDate(entry.published_at) }}</span>
            </div>
          </div>

          <h2
            class="text-title-small text-on-surface line-clamp-2"
            :class="entry.status === 'unread' ? 'font-semibold' : 'font-normal'"
          >
            {{ entry.title }}
          </h2>

          <p class="text-body-small text-on-surface-variant line-clamp-2">
            {{ stripExcerpt(entry.content) }}
          </p>
        </article>

        <div
          v-if="rss.entries.length < rss.totalEntries"
          class="p-4 flex justify-center"
        >
          <MdButton variant="tonal" :loading="rss.loadingEntries" @click="loadMore">
            {{ t('reader.loadMore') }}
          </MdButton>
        </div>
      </div>
    </section>

    <!-- Article Reading Pane -->
    <section
      class="flex-1 min-w-0 flex flex-col bg-surface overflow-hidden"
      :class="selectedEntry ? 'flex' : 'hidden md:flex'"
    >
      <template v-if="selectedEntry">
        <!-- Reader top actions -->
        <header
          class="flex items-center justify-between gap-2 h-14 px-4 border-b border-outline-variant/40 bg-surface-container-low shrink-0"
        >
          <div class="flex items-center gap-1 min-w-0">
            <MdIconButton class="md:hidden" @click="selectedEntry = null">
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <span class="text-label-large text-on-surface-variant truncate">
              {{ selectedEntry.feed.title }}
            </span>
          </div>
          <div class="flex items-center gap-1 shrink-0">
            <MdIconButton
              :active="proxyMedia"
              :title="t('reader.proxyMedia')"
              @click="toggleProxyMedia"
            >
              <LuShield class="size-4.5" />
            </MdIconButton>
            <MdIconButton
              :disabled="fetchingContent || !selectedEntry.url"
              :title="t('reader.fetchFullContent')"
              @click="handleFetchFullContent(selectedEntry)"
            >
              <LuFileText class="size-5" :class="fetchingContent ? 'animate-pulse text-primary' : ''" />
            </MdIconButton>
            <MdIconButton
              :active="selectedEntry.status === 'read'"
              :title="selectedEntry.status === 'unread' ? t('reader.markRead') : t('reader.markUnread')"
              @click="toggleRead(selectedEntry)"
            >
              <LuCheck class="size-5" />
            </MdIconButton>
            <MdIconButton
              :active="selectedEntry.starred"
              :title="selectedEntry.starred ? t('reader.unstar') : t('reader.star')"
              @click="toggleStar(selectedEntry)"
            >
              <LuStar class="size-5" :class="selectedEntry.starred ? 'fill-current' : ''" />
            </MdIconButton>
            <a
              v-if="selectedEntry.url"
              :href="selectedEntry.url"
              target="_blank"
              rel="noopener noreferrer"
              class="inline-flex size-10 items-center justify-center rounded-corner-full text-on-surface-variant hover:bg-on-surface/8"
              :title="t('reader.openOriginal')"
            >
              <LuExternalLink class="size-5" />
            </a>
          </div>
        </header>

        <!-- Reader body -->
        <div class="flex-1 overflow-y-auto px-5 py-7 sm:px-10">
          <div class="max-w-3xl mx-auto flex flex-col gap-5">
            <header class="flex flex-col gap-2.5 pb-4 border-b border-outline-variant/40">
              <a
                :href="selectedEntry.url || '#'"
                target="_blank"
                rel="noopener noreferrer"
                class="text-headline-medium font-medium text-on-surface hover:text-primary transition-colors"
              >
                {{ selectedEntry.title }}
              </a>
              <div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-body-small text-on-surface-variant">
                <span class="font-medium text-primary">{{ selectedEntry.feed.title }}</span>
                <span v-if="selectedEntry.author">· {{ selectedEntry.author }}</span>
                <span>· {{ formatDate(selectedEntry.published_at) }}</span>
                <span v-if="selectedEntry.reading_time > 0">
                  · {{ t('reader.readingTime', { mins: selectedEntry.reading_time }) }}
                </span>
              </div>
              <div v-if="selectedEntry.tags.length" class="flex flex-wrap gap-1.5 pt-1">
                <span
                  v-for="tag in selectedEntry.tags"
                  :key="tag"
                  class="px-2.5 py-0.5 rounded-corner-full bg-surface-container-high text-label-small text-on-surface-variant"
                >
                  #{{ tag }}
                </span>
              </div>
            </header>

            <!-- eslint-disable-next-line vue/no-v-html -->
            <div class="rss-prose" v-html="selectedEntry.content" />

            <!-- Enclosures -->
            <div
              v-if="selectedEntry.enclosures.length"
              class="mt-4 p-4 rounded-corner-xl bg-surface-container-low flex flex-col gap-2.5"
            >
              <h3 class="text-label-large text-on-surface-variant">Attachments</h3>
              <div
                v-for="enc in selectedEntry.enclosures"
                :key="enc.id"
                class="flex flex-col gap-1.5"
              >
                <audio
                  v-if="enc.mime_type.startsWith('audio/')"
                  controls
                  :src="enc.url"
                  class="w-full"
                />
                <a
                  :href="enc.url"
                  target="_blank"
                  rel="noopener noreferrer"
                  class="text-body-small text-primary underline break-all"
                >
                  {{ enc.url }} ({{ enc.mime_type || 'file' }})
                </a>
              </div>
            </div>
          </div>
        </div>
      </template>

      <div v-else class="flex-1 flex items-center justify-center p-8">
        <MdEmptyState :title="t('reader.selectEntryHint')">
          <template #icon>
            <LuInbox class="size-7" />
          </template>
        </MdEmptyState>
      </div>
    </section>
  </div>
</template>
