<script setup lang="ts">
import { computed, ref, toRef, watch } from 'vue'
import {
  LuArrowLeft,
  LuCheckCheck,
  LuInbox,
  LuSearch,
  LuStar,
  LuX,
} from 'vue-icons-plus/lu'
import { Button, EmptyState } from '@/components/ui'
import type { ClientEntryDto } from '../api'
import { usePullToRefresh } from '../composables/usePullToRefresh'
import { useClientStore, type FlowFilter } from '../stores/client'
import { extractFirstImage, htmlToPlainText } from '../utils/reading'
import PullRefreshIndicator from './PullRefreshIndicator.vue'
import ReadYouFilterBar from './ReadYouFilterBar.vue'

const props = defineProps<{
  scopeTitle: string
  refreshing: boolean
}>()

const emit = defineEmits<{
  back: []
  openEntry: [entry: ClientEntryDto]
  setFilter: [filter: FlowFilter]
  markScopeRead: []
  refresh: []
}>()

const client = useClientStore()
const scrollRef = ref<HTMLElement | null>(null)
const searchInputRef = ref<HTMLInputElement | null>(null)
const searchOpen = ref(false)

const ptr = usePullToRefresh(scrollRef, toRef(props, 'refreshing'), () => emit('refresh'))

watch(
  [
    () => client.activeAccountId,
    () => client.selectedFeedId,
    () => client.selectedCategoryId,
    () => client.filter,
  ],
  () => {
    if (scrollRef.value) {
      scrollRef.value.scrollTop = 0
    }
  },
)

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
    const bucket = dateBucket(entry.published_at)
    let sec = byKey.get(bucket.key)
    if (!sec) {
      sec = { key: bucket.key, label: bucket.label, entries: [] }
      byKey.set(bucket.key, sec)
      sections.push(sec)
    }
    sec.entries.push(entry)
  }
  return sections
})

function toggleSearch(): void {
  searchOpen.value = !searchOpen.value
  if (!searchOpen.value && client.search) {
    client.search = ''
  } else if (searchOpen.value) {
    requestAnimationFrame(() => searchInputRef.value?.focus())
  }
}

function onSearchInput(ev: Event): void {
  client.search = (ev.target as HTMLInputElement).value
}

function onSearchClear(): void {
  client.search = ''
  searchInputRef.value?.focus()
}

function entryExcerpt(entry: ClientEntryDto): string {
  const plain = htmlToPlainText(entry.content)
  return plain.length > 120 ? `${plain.slice(0, 120)}...` : plain
}

function entryThumb(entry: ClientEntryDto): string | null {
  if (!client.readerPrefs.showThumbnails) return null
  return extractFirstImage(entry.content)
}

function formatTime(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return ''
  return d.toLocaleTimeString([], { hour: '2-digit', minute: '2-digit' })
}
</script>

<template>
  <section class="flex h-full min-h-0 w-full flex-1 flex-col overflow-hidden bg-background text-foreground">
    <!-- Top Header -->
    <header
      class="flex shrink-0 items-center justify-between gap-2 border-b border-border bg-background px-2.5 pt-[calc(0.375rem+var(--safe-area-top))] pb-2 select-none"
    >
      <div class="flex items-center gap-1.5 min-w-0">
        <Button
          variant="ghost"
          size="icon-sm"
          title="返回订阅"
          aria-label="返回订阅"
          @click="emit('back')"
        >
          <LuArrowLeft class="size-4.5" />
        </Button>
        <div class="min-w-0">
          <h2 class="truncate text-sm font-semibold text-foreground leading-tight">
            {{ scopeTitle }}
          </h2>
          <p v-if="client.totalEntries > 0" class="text-[11px] text-muted-foreground leading-tight mt-0.5">
            {{ client.totalEntries }} 篇文章
          </p>
        </div>
      </div>

      <div class="flex items-center gap-0.5 shrink-0">
        <Button
          :variant="searchOpen ? 'secondary' : 'ghost'"
          size="icon-sm"
          title="搜索"
          aria-label="搜索"
          @click="toggleSearch"
        >
          <LuSearch class="size-4" />
        </Button>
        <Button
          v-if="client.filter !== 'read'"
          variant="ghost"
          size="icon-sm"
          title="全部标为已读"
          aria-label="全部标为已读"
          @click="emit('markScopeRead')"
        >
          <LuCheckCheck class="size-4" />
        </Button>
      </div>
    </header>

    <!-- Inline Search Input -->
    <div v-if="searchOpen" class="shrink-0 border-b border-border px-3 py-2">
      <div class="flex h-9 items-center gap-2 rounded-md border border-input bg-background px-2.5 focus-within:ring-2 focus-within:ring-ring">
        <LuSearch class="size-3.5 text-muted-foreground shrink-0" />
        <input
          ref="searchInputRef"
          type="search"
          :value="client.search"
          placeholder="搜索文章标题或正文..."
          aria-label="搜索文章"
          class="flex-1 min-w-0 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
          @input="onSearchInput"
        />
        <button
          v-if="client.search"
          type="button"
          aria-label="清除搜索"
          class="inline-flex size-5 items-center justify-center rounded-sm text-muted-foreground hover:text-foreground cursor-pointer"
          @click="onSearchClear"
        >
          <LuX class="size-3.5" />
        </button>
      </div>
    </div>

    <!-- Scrollable Pull-to-Refresh Flow -->
    <div class="relative flex-1 min-h-0 overflow-hidden">
      <PullRefreshIndicator
        :pull-distance="ptr.pullDistance.value"
        :progress="ptr.progress.value"
        :ready="ptr.readyToRelease.value"
        :refreshing="refreshing"
      />

      <div
        ref="scrollRef"
        class="h-full overflow-y-auto pb-4 overscroll-y-contain"
        :style="
          ptr.pullDistance.value > 0
            ? { transform: `translateY(${ptr.pullDistance.value * 0.45}px)` }
            : undefined
        "
        @touchstart.passive="ptr.onTouchStart"
        @touchmove="ptr.onTouchMove"
        @touchend="ptr.onTouchEnd"
        @mousedown="ptr.onMouseDown"
        @mousemove="ptr.onMouseMove"
        @mouseup="ptr.onMouseUp"
      >
        <div
          v-if="client.loadingEntries && !client.entries.length"
          class="flex flex-col gap-2 p-3"
          aria-busy="true"
        >
          <div
            v-for="n in 6"
            :key="n"
            class="flex flex-col gap-2 rounded-lg border border-border bg-card p-3.5 animate-pulse"
          >
            <div class="flex items-center justify-between gap-4">
              <div class="h-3 w-24 rounded-full bg-muted" />
              <div class="h-3 w-10 rounded-full bg-muted" />
            </div>
            <div class="h-4 w-4/5 rounded bg-muted" />
            <div class="h-3 w-2/3 rounded bg-muted/70" />
          </div>
        </div>

        <EmptyState
          v-else-if="!client.entries.length"
          title="暂无文章"
          description="下拉刷新获取最新内容，或切换筛选条件。"
        >
          <template #icon><LuInbox class="size-6" /></template>
        </EmptyState>

        <template v-else>
          <div v-for="section in groupedEntries" :key="section.key" class="pb-2 last:pb-0">
            <div class="sticky top-0 z-10 bg-background/95 backdrop-blur-xs px-4 py-2 text-xs font-semibold text-muted-foreground">
              {{ section.label }}
            </div>

            <div class="flex flex-col gap-1.5 px-2.5">
              <button
                v-for="entry in section.entries"
                :key="entry.id"
                type="button"
                class="entry-card flex w-full items-start gap-3 rounded-lg border p-3 text-left transition-colors cursor-pointer"
                :class="[
                  client.selectedEntry?.id === entry.id
                    ? 'border-primary/30 bg-accent'
                    : 'border-border/70 bg-card hover:bg-accent/60',
                  entry.status === 'read' && client.selectedEntry?.id !== entry.id ? 'opacity-65' : '',
                ]"
                @click="emit('openEntry', entry)"
              >
                <div class="min-w-0 flex-1">
                  <div class="mb-1 flex items-center justify-between gap-2 text-xs text-muted-foreground">
                    <span class="inline-flex items-center gap-1.5 min-w-0 font-medium">
                      <span
                        v-if="entry.status === 'unread'"
                        class="size-1.5 rounded-full bg-primary shrink-0"
                      />
                      <span class="truncate">{{ entry.feed_title }}</span>
                    </span>
                    <span class="inline-flex items-center gap-1 shrink-0 tabular-nums">
                      <LuStar v-if="entry.starred" class="size-3.5 fill-primary text-primary" />
                      <span>{{ formatTime(entry.published_at) }}</span>
                    </span>
                  </div>

                  <h3
                    class="entry-title line-clamp-2 text-sm leading-snug text-foreground"
                    :class="entry.status === 'unread' ? 'font-semibold' : 'font-normal'"
                  >
                    {{ entry.title }}
                  </h3>

                  <p
                    v-if="entryExcerpt(entry)"
                    class="mt-1 line-clamp-2 text-xs leading-relaxed text-muted-foreground"
                  >
                    {{ entryExcerpt(entry) }}
                  </p>
                </div>

                <img
                  v-if="entryThumb(entry)"
                  :src="entryThumb(entry)!"
                  alt=""
                  loading="lazy"
                  class="mt-0.5 size-16 shrink-0 rounded-md border border-border/60 bg-muted object-cover"
                />
              </button>
            </div>
          </div>

          <div v-if="client.entries.length < client.totalEntries" class="flex justify-center py-3">
            <Button
              variant="secondary"
              size="sm"
              :disabled="client.loadingEntries"
              @click="client.loadEntries(client.entries.length, true)"
            >
              {{ client.loadingEntries ? '加载中...' : '加载更多' }}
            </Button>
          </div>
        </template>
      </div>
    </div>

    <ReadYouFilterBar
      class="md:hidden"
      :model-value="client.filter"
      @update:model-value="(f) => emit('setFilter', f)"
    />
  </section>
</template>
