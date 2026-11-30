<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import {
  LuArrowLeft,
  LuCheckCheck,
  LuInbox,
  LuSearch,
  LuStar,
  LuX,
} from 'vue-icons-plus/lu'
import { MdButton, MdEmptyState, MdIconButton } from '@/components/ui'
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
const searchOpen = ref(false)

const ptr = usePullToRefresh(scrollRef, toRef(props, 'refreshing'), () => emit('refresh'))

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
  }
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
  <section
    class="flex-1 sm:flex-none flex-col w-full sm:w-88 lg:w-96 shrink-0 border-r border-outline-variant/25 bg-surface overflow-hidden"
  >
    <!-- Minimalist MD3 Top App Bar (No refresh icon; pull down to refresh) -->
    <header
      class="flex items-center justify-between gap-2 min-h-15 px-3 pt-[max(0.5rem,env(safe-area-inset-top))] pb-2 bg-surface shrink-0"
    >
      <div class="flex items-center gap-1.5 min-w-0">
        <MdIconButton class="sm:hidden shrink-0" title="返回订阅" @click="emit('back')">
          <LuArrowLeft class="size-5" />
        </MdIconButton>
        <div class="min-w-0 pl-1 sm:pl-2">
          <h2 class="text-title-medium font-semibold text-on-surface truncate leading-tight">
            {{ scopeTitle }}
          </h2>
          <p v-if="client.totalEntries > 0" class="text-label-small text-on-surface-variant">
            {{ client.totalEntries }} 篇文章
          </p>
        </div>
      </div>

      <div class="flex items-center gap-0.5 shrink-0">
        <MdIconButton :active="searchOpen" title="搜索" @click="toggleSearch">
          <LuSearch class="size-4.5" />
        </MdIconButton>
        <MdIconButton title="全部标为已读" @click="emit('markScopeRead')">
          <LuCheckCheck class="size-4.5" />
        </MdIconButton>
      </div>
    </header>

    <!-- MD3 Search Pill Bar -->
    <div v-if="searchOpen" class="px-4 pb-3 shrink-0">
      <div
        class="flex items-center gap-2.5 h-11 px-4 rounded-corner-full bg-surface-container-high border border-outline-variant/30"
      >
        <LuSearch class="size-4 text-on-surface-variant shrink-0" />
        <input
          v-model="client.search"
          type="search"
          placeholder="搜索标题、正文或作者..."
          autofocus
          class="flex-1 bg-transparent text-body-medium text-on-surface placeholder:text-on-surface-variant/70 outline-none min-w-0 select-text"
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
    </div>

    <!-- Pull-to-Refresh Article Stream -->
    <div class="relative flex-1 min-h-0 overflow-hidden">
      <PullRefreshIndicator
        :pull-distance="ptr.pullDistance.value"
        :progress="ptr.progress.value"
        :ready="ptr.readyToRelease.value"
        :refreshing="refreshing"
      />

      <div
        ref="scrollRef"
        class="h-full overflow-y-auto px-3 pb-4 overscroll-y-contain"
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
          class="p-10 text-center text-body-medium text-on-surface-variant"
        >
          加载中...
        </div>

        <MdEmptyState
          v-else-if="!client.entries.length"
          title="暂无文章"
          description="下拉刷新获取最新内容，或切换底部筛选条件。"
          class="py-16"
        >
          <template #icon><LuInbox class="size-6" /></template>
        </MdEmptyState>

        <template v-else>
          <div v-for="section in groupedEntries" :key="section.key" class="mb-3">
            <!-- MD3 Sticky Date Header -->
            <div
              class="sticky top-0 z-10 px-2.5 py-2 bg-surface/92 backdrop-blur-md text-label-medium font-medium text-primary"
            >
              {{ section.label }}
            </div>

            <!-- MD3 Tonal Article Cards -->
            <div class="flex flex-col gap-2">
              <button
                v-for="entry in section.entries"
                :key="entry.id"
                type="button"
                class="w-full text-left px-4 py-3.5 rounded-[20px] transition-all duration-150 active:scale-[0.99] cursor-pointer flex gap-3.5 items-start border"
                :class="[
                  client.selectedEntry?.id === entry.id
                    ? 'bg-secondary-container/80 border-primary/25 text-on-secondary-container'
                    : 'bg-surface-container-low border-outline-variant/15 hover:bg-surface-container text-on-surface',
                  entry.status === 'read' && client.selectedEntry?.id !== entry.id
                    ? 'opacity-65'
                    : '',
                ]"
                @click="emit('openEntry', entry)"
              >
                <div class="flex-1 min-w-0">
                  <div class="flex items-center justify-between gap-2 text-label-small text-on-surface-variant mb-1.5">
                    <span class="inline-flex items-center gap-1.5 truncate font-medium">
                      <span
                        v-if="entry.status === 'unread'"
                        class="size-2 rounded-corner-full bg-primary shrink-0"
                      />
                      <span class="truncate">{{ entry.feed_title }}</span>
                    </span>
                    <span class="inline-flex items-center gap-1 shrink-0 opacity-80">
                      <LuStar
                        v-if="entry.starred"
                        class="size-3.5 text-primary fill-primary"
                      />
                      <span>{{ formatTime(entry.published_at) }}</span>
                    </span>
                  </div>

                  <h3
                    class="text-title-small leading-snug line-clamp-2 text-on-surface"
                    :class="entry.status === 'unread' ? 'font-semibold' : 'font-normal'"
                  >
                    {{ entry.title }}
                  </h3>

                  <p
                    v-if="entryExcerpt(entry)"
                    class="text-body-small text-on-surface-variant line-clamp-2 mt-1.5 leading-relaxed"
                  >
                    {{ entryExcerpt(entry) }}
                  </p>
                </div>

                <img
                  v-if="entryThumb(entry)"
                  :src="entryThumb(entry)!"
                  alt=""
                  loading="lazy"
                  class="size-19 rounded-[14px] object-cover shrink-0 bg-surface-container-high mt-0.5 border border-outline-variant/20"
                />
              </button>
            </div>
          </div>

          <div v-if="client.entries.length < client.totalEntries" class="py-3 flex justify-center">
            <MdButton
              variant="tonal"
              :loading="client.loadingEntries"
              @click="client.loadEntries(client.entries.length, true)"
            >
              加载更多
            </MdButton>
          </div>
        </template>
      </div>
    </div>

    <!-- Bottom MD3 Filter Bar -->
    <ReadYouFilterBar
      :model-value="client.filter"
      @update:model-value="(f) => emit('setFilter', f)"
    />
  </section>
</template>
