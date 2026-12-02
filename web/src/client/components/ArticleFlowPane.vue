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
import { MdEmptyState } from '@/components/ui'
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
  [() => client.activeAccountId, () => client.selectedFeedId, () => client.selectedCategoryId, () => client.filter],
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
  <section class="flow-pane">
    <header class="flow-header">
      <div class="header-left">
        <m3e-icon-button title="返回订阅" aria-label="返回订阅" @click="emit('back')">
          <LuArrowLeft class="icon-md" />
        </m3e-icon-button>
        <div class="header-titles">
          <h2 class="md-title-medium scope-title">{{ scopeTitle }}</h2>
          <p v-if="client.totalEntries > 0" class="md-label-small scope-count">
            {{ client.totalEntries }} 篇文章
          </p>
        </div>
      </div>

      <div class="header-actions">
        <m3e-icon-button
          title="搜索"
          aria-label="搜索"
          :variant="searchOpen ? 'tonal' : 'standard'"
          @click="toggleSearch"
        >
          <LuSearch class="icon-sm" />
        </m3e-icon-button>
        <m3e-icon-button
          v-if="client.filter !== 'read'"
          title="全部标为已读"
          aria-label="全部标为已读"
          @click="emit('markScopeRead')"
        >
          <LuCheckCheck class="icon-sm" />
        </m3e-icon-button>
      </div>
    </header>

    <!-- Search Bar -->
    <div v-if="searchOpen" class="search-wrap">
      <m3e-search-bar
        class="flow-search-bar"
        clearable
        clear-label="清除搜索"
        @clear="onSearchClear"
      >
        <LuSearch slot="leading" class="icon-sm search-icon" aria-hidden="true" />
        <input
          ref="searchInputRef"
          slot="input"
          type="search"
          :value="client.search"
          placeholder="搜索文章标题或正文..."
          aria-label="搜索文章"
          @input="onSearchInput"
        />
        <LuX slot="clear-icon" class="icon-sm search-icon" aria-hidden="true" />
      </m3e-search-bar>
    </div>

    <!-- Scrollable Pull-to-Refresh Flow -->
    <div class="scroll-stage">
      <PullRefreshIndicator
        :pull-distance="ptr.pullDistance.value"
        :progress="ptr.progress.value"
        :ready="ptr.readyToRelease.value"
        :refreshing="refreshing"
      />

      <div
        ref="scrollRef"
        class="scroll-body"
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
          class="skeleton-list"
          aria-busy="true"
        >
          <div v-for="n in 6" :key="n" class="skeleton-card">
            <div class="skel-top">
              <div class="skel-bar skel-feed" />
              <div class="skel-bar skel-time" />
            </div>
            <div class="skel-bar skel-title" />
            <div class="skel-bar skel-excerpt" />
          </div>
        </div>

        <MdEmptyState
          v-else-if="!client.entries.length"
          title="暂无文章"
          description="下拉刷新获取最新内容，或切换筛选条件。"
        >
          <template #icon><LuInbox class="icon-lg" /></template>
        </MdEmptyState>

        <template v-else>
          <div v-for="section in groupedEntries" :key="section.key" class="date-section">
            <div class="sticky-date md-label-medium">{{ section.label }}</div>

            <div class="entry-cards">
              <button
                v-for="entry in section.entries"
                :key="entry.id"
                type="button"
                class="entry-card"
                :class="{
                  'is-selected': client.selectedEntry?.id === entry.id,
                  'is-read': entry.status === 'read' && client.selectedEntry?.id !== entry.id,
                }"
                @click="emit('openEntry', entry)"
              >
                <div class="entry-main">
                  <div class="entry-meta md-label-small">
                    <span class="meta-feed">
                      <span v-if="entry.status === 'unread'" class="unread-dot" />
                      <span class="feed-name">{{ entry.feed_title }}</span>
                    </span>
                    <span class="meta-right">
                      <LuStar v-if="entry.starred" class="star-icon" />
                      <span>{{ formatTime(entry.published_at) }}</span>
                    </span>
                  </div>

                  <h3
                    class="md-title-small entry-title"
                    :class="{ 'is-unread': entry.status === 'unread' }"
                  >
                    {{ entry.title }}
                  </h3>

                  <p v-if="entryExcerpt(entry)" class="md-body-small entry-excerpt">
                    {{ entryExcerpt(entry) }}
                  </p>
                </div>

                <img
                  v-if="entryThumb(entry)"
                  :src="entryThumb(entry)!"
                  alt=""
                  loading="lazy"
                  class="entry-thumb"
                />
              </button>
            </div>
          </div>

          <div v-if="client.entries.length < client.totalEntries" class="load-more-wrap">
            <m3e-button
              variant="tonal"
              :disabled="client.loadingEntries"
              @click="client.loadEntries(client.entries.length, true)"
            >
              {{ client.loadingEntries ? '加载中...' : '加载更多' }}
            </m3e-button>
          </div>
        </template>
      </div>
    </div>

    <ReadYouFilterBar
      class="compact-filter-bar"
      :model-value="client.filter"
      @update:model-value="(f) => emit('setFilter', f)"
    />
  </section>
</template>

<style scoped>
.flow-pane {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  width: 100%;
  flex-shrink: 0;
  background: var(--md-sys-color-surface);
  border-right: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  overflow: hidden;
}

@media (min-width: 840px) {
  .flow-pane {
    flex: none;
    width: 100%;
    height: 100%;
    border-right: none;
  }
}

.flow-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  min-height: 3.5rem;
  padding: calc(0.5rem + var(--safe-area-top)) 0.75rem 0.5rem;
  background: var(--md-sys-color-surface);
  flex-shrink: 0;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
}

.header-titles {
  min-width: 0;
  padding-left: 0.25rem;
}

.scope-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.scope-count {
  color: var(--md-sys-color-on-surface-variant);
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 0.125rem;
  flex-shrink: 0;
}

.search-wrap {
  padding: 0 1rem 0.75rem;
  flex-shrink: 0;
}

.flow-search-bar {
  width: 100%;
  --m3e-search-bar-container-height: 2.75rem;
}

.search-icon {
  color: var(--md-sys-color-on-surface-variant);
}

.scroll-stage {
  position: relative;
  flex: 1;
  min-height: 0;
  overflow: hidden;
}

.scroll-body {
  height: 100%;
  overflow-y: auto;
  padding-bottom: 1rem;
  overscroll-behavior-y: contain;
}

.skeleton-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 0.5rem 0.75rem;
}

.skeleton-card {
  padding: 0.875rem 1rem;
  border-radius: var(--md-sys-shape-corner-large-increased);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 15%, transparent);
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  animation: xrss-pulse 1.5s ease-in-out infinite;
}

.skel-top {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
}

.skel-bar {
  height: 0.75rem;
  border-radius: var(--md-sys-shape-corner-small);
  background: var(--md-sys-color-surface-container-high);
}

.skel-feed { width: 6rem; border-radius: 9999px; }
.skel-time { width: 2.5rem; border-radius: 9999px; }
.skel-title { width: 84%; height: 1rem; }
.skel-excerpt { width: 66%; opacity: 0.7; }

@keyframes xrss-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.5; }
}

.date-section {
  padding-bottom: 0.75rem;
}

.date-section:last-of-type {
  padding-bottom: 0;
}

.sticky-date {
  position: sticky;
  top: 0;
  z-index: 10;
  padding: 0.5rem 1.375rem;
  background: var(--md-sys-color-surface);
  color: var(--md-sys-color-primary);
  font-weight: 500;
}

.entry-cards {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding-inline: 0.75rem;
}

.entry-card {
  width: 100%;
  text-align: left;
  padding: 0.875rem 1rem;
  border-radius: var(--md-sys-shape-corner-large-increased);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 18%, transparent);
  background: var(--md-sys-color-surface-container-low);
  color: var(--md-sys-color-on-surface);
  display: flex;
  align-items: flex-start;
  gap: 0.875rem;
  cursor: pointer;
  transition: background-color 150ms ease, transform 150ms ease, opacity 150ms ease;
}

.entry-card:hover {
  background: var(--md-sys-color-surface-container);
}

.entry-card:active {
  transform: scale(0.99);
}

.entry-card.is-selected {
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 82%, transparent);
  border-color: color-mix(in srgb, var(--md-sys-color-primary) 25%, transparent);
  color: var(--md-sys-color-on-secondary-container);
}

.entry-card.is-read {
  opacity: 0.65;
}

.entry-main {
  flex: 1;
  min-width: 0;
}

.entry-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  color: var(--md-sys-color-on-surface-variant);
  margin-bottom: 0.375rem;
}

.meta-feed {
  display: inline-flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
  font-weight: 500;
}

.unread-dot {
  width: 0.5rem;
  height: 0.5rem;
  border-radius: 9999px;
  background: var(--md-sys-color-primary);
  flex-shrink: 0;
}

.feed-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.meta-right {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  flex-shrink: 0;
  opacity: 0.82;
}

.star-icon {
  width: 0.875rem;
  height: 0.875rem;
  color: var(--md-sys-color-primary);
  fill: var(--md-sys-color-primary);
}

.entry-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 400;
  line-height: 1.38;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.entry-title.is-unread {
  font-weight: 600;
}

.entry-excerpt {
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 0.375rem;
  line-height: 1.5;
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.entry-thumb {
  width: 4.75rem;
  height: 4.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  object-fit: cover;
  flex-shrink: 0;
  background: var(--md-sys-color-surface-container-high);
  margin-top: 0.125rem;
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 20%, transparent);
}

.load-more-wrap {
  padding-block: 0.75rem;
  display: flex;
  justify-content: center;
}

.compact-filter-bar {
  display: block;
}

@media (min-width: 840px) {
  .compact-filter-bar {
    display: none;
  }
}

.icon-sm { width: 1.125rem; height: 1.125rem; }
.icon-md { width: 1.25rem; height: 1.25rem; }
.icon-lg { width: 1.5rem; height: 1.5rem; }
</style>
