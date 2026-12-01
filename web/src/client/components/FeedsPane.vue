<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import {
  LuCheckCheck,
  LuChevronDown,
  LuChevronRight,
  LuChevronUp,
  LuChevronsDownUp,
  LuChevronsUpDown,
  LuCircleDot,
  LuLayers,
  LuMoreVertical,
  LuPlus,
  LuRefreshCw,
  LuRss,
  LuSettings,
  LuStar,
} from 'vue-icons-plus/lu'
import { MdEmptyState, MdIconButton } from '@/components/ui'
import type { ClientCategoryDto, ClientFeedDto } from '../api'
import { useLongPress } from '../composables/useLongPress'
import { usePullToRefresh } from '../composables/usePullToRefresh'
import { useClientStore } from '../stores/client'
import PullRefreshIndicator from './PullRefreshIndicator.vue'

const props = defineProps<{
  settingsOpen: boolean
  refreshing: boolean
}>()

const emit = defineEmits<{
  selectScope: [opts: { categoryId?: string | null; feedId?: string | null }]
  openFeedOptions: [feed: ClientFeedDto]
  openGroupOptions: [category: ClientCategoryDto]
  openSubscribe: []
  openAccounts: []
  toggleSettings: []
  refresh: []
}>()

const client = useClientStore()

const scrollRef = ref<HTMLElement | null>(null)
const collapsedCats = ref<Record<string, boolean>>({})

const ptr = usePullToRefresh(scrollRef, toRef(props, 'refreshing'), () => emit('refresh'))

const allGroupsCollapsed = computed(
  () =>
    client.sidebar.categories.length > 0 &&
    client.sidebar.categories.every((c) => Boolean(collapsedCats.value[c.id])),
)

const bannerMeta = computed(() => {
  if (client.filter === 'starred') {
    return {
      title: '星标',
      desc: '已收藏的文章',
      icon: LuStar,
    }
  }
  if (client.filter === 'read') {
    return {
      title: '已读',
      desc: '已阅读的文章',
      icon: LuCheckCheck,
    }
  }
  if (client.filter === 'unread') {
    return {
      title: '未读',
      desc:
        client.sidebar.total_unread > 0
          ? `${client.sidebar.total_unread} 篇未读`
          : '全部已读',
      icon: LuCircleDot,
    }
  }
  return {
    title: '全部',
    desc:
      client.sidebar.total_unread > 0
        ? `${client.sidebar.total_unread} 篇未读 · ${client.sidebar.feeds.length} 个订阅源`
        : `${client.sidebar.feeds.length} 个订阅源`,
    icon: LuLayers,
  }
})

const desktopAllDesc = computed(() => {
  if (client.filter === 'unread') {
    return client.sidebar.total_unread > 0
      ? `${client.sidebar.total_unread} 篇未读`
      : '全部已读'
  }
  if (client.filter === 'starred') return '全部星标文章'
  if (client.filter === 'read') return '全部已读文章'
  return `${client.sidebar.feeds.length} 个订阅源`
})

function scrollToTop(): void {
  scrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
}

function toggleAllGroups(): void {
  const nextCollapsed = !allGroupsCollapsed.value
  const map: Record<string, boolean> = {}
  for (const c of client.sidebar.categories) {
    map[c.id] = nextCollapsed
  }
  collapsedCats.value = map
}

function toggleCategoryCollapse(catId: string): void {
  collapsedCats.value[catId] = !collapsedCats.value[catId]
}

function feedsInCategory(catId: string): ClientFeedDto[] {
  return client.sidebar.feeds.filter((f) => f.category_id === catId)
}

function feedInitial(title: string): string {
  const clean = title.trim()
  return clean ? clean.slice(0, 1).toUpperCase() : 'R'
}

const feedPress = useLongPress<ClientFeedDto>((feed) => emit('openFeedOptions', feed))
const groupPress = useLongPress<ClientCategoryDto>((cat) => emit('openGroupOptions', cat))

function onSelectGroup(cat: ClientCategoryDto): void {
  if (groupPress.shouldIgnoreClick()) return
  emit('selectScope', { categoryId: cat.id, feedId: null })
}

function onSelectFeed(feed: ClientFeedDto): void {
  if (feedPress.shouldIgnoreClick()) return
  emit('selectScope', { categoryId: null, feedId: feed.id })
}
</script>

<template>
  <aside
    class="relative flex-1 min-h-0 sm:flex-none flex-col w-full sm:w-88 lg:w-96 shrink-0 bg-surface sm:bg-surface-container-lowest border-r border-outline-variant/25 overflow-hidden select-none"
  >
    <!-- Mobile ReadYou-style TopAppBar (Left: Settings, Right: Add Subscription, Tap bar: Scroll to Top) -->
    <header
      class="flex sm:hidden items-center justify-between min-h-12 px-2 pt-[max(0.375rem,env(safe-area-inset-top))] pb-0 bg-surface shrink-0"
      @click="scrollToTop"
    >
      <MdIconButton
        title="设置"
        :active="settingsOpen"
        @click.stop="emit('toggleSettings')"
      >
        <LuSettings class="size-5 text-on-surface" />
      </MdIconButton>

      <div class="flex-1 h-full" />

      <MdIconButton
        v-if="client.activeAccount?.kind !== 'fever'"
        title="添加订阅"
        @click.stop="emit('openSubscribe')"
      >
        <LuPlus class="size-5.5 text-on-surface" />
      </MdIconButton>
    </header>

    <!-- Desktop compact toolbar (Account/Filter heading + Refresh) -->
    <header
      class="hidden sm:flex items-center justify-between gap-2 min-h-15 px-4 pt-2 pb-1 shrink-0"
    >
      <button
        type="button"
        class="text-left min-w-0 cursor-pointer hover:opacity-80 transition-opacity"
        @click="emit('openAccounts')"
      >
        <div class="text-title-medium font-semibold text-on-surface truncate leading-tight">
          {{ bannerMeta.title }}
        </div>
        <div class="text-label-small text-on-surface-variant truncate">
          {{ client.activeAccount?.name || 'XRSS' }}
        </div>
      </button>
      <div class="flex items-center gap-0.5 shrink-0">
        <MdIconButton
          title="刷新订阅"
          :disabled="refreshing"
          @click="emit('refresh')"
        >
          <LuRefreshCw class="size-4.5" :class="refreshing ? 'animate-spin' : ''" />
        </MdIconButton>
      </div>
    </header>

    <!-- Scrollable Pull-to-Refresh Feeds Body -->
    <div class="relative flex-1 min-h-0 overflow-hidden">
      <PullRefreshIndicator
        :pull-distance="ptr.pullDistance.value"
        :progress="ptr.progress.value"
        :ready="ptr.readyToRelease.value"
        :refreshing="refreshing"
      />

      <div
        ref="scrollRef"
        class="h-full overflow-y-auto px-4 pt-0 sm:pt-1 pb-8 sm:pb-6 flex flex-col gap-3.5 overscroll-y-contain"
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
        <!-- Mobile ReadYou DisplayText (Account Name -> Tap to switch / rename account) -->
        <button
          type="button"
          class="sm:hidden w-full text-left px-2 pt-1 pb-1 cursor-pointer active:opacity-70 transition-opacity"
          @click="emit('openAccounts')"
        >
          <h1 class="text-display-small font-normal text-on-surface truncate leading-tight">
            {{ client.activeAccount?.name || 'Local' }}
          </h1>
        </button>

        <!-- Expressive MD3 Hero Banner (ReadYou FeedsBanner, synced with FilterBar on mobile) -->
        <button
          type="button"
          class="w-full flex items-center justify-between gap-3 px-5 py-5 sm:py-4 rounded-corner-xl-increased sm:rounded-corner-xl transition-all duration-150 active:scale-[0.985] cursor-pointer text-left"
          :class="
            !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
              ? 'bg-primary-container text-on-primary-container shadow-elevation-1'
              : 'bg-primary-container text-on-primary-container sm:bg-surface-container-low sm:text-on-surface sm:hover:bg-surface-container-high'
          "
          @click="emit('selectScope', { categoryId: null, feedId: null })"
        >
          <div class="flex items-center gap-4 sm:gap-3.5 min-w-0">
            <span
              class="size-10 rounded-corner-md flex items-center justify-center shrink-0"
              :class="
                !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
                  ? 'bg-primary/15 text-on-primary-container'
                  : 'bg-primary/15 text-on-primary-container sm:bg-secondary-container/70 sm:text-on-secondary-container'
              "
            >
              <component :is="bannerMeta.icon" class="size-5" />
            </span>
            <div class="min-w-0">
              <div class="sm:hidden text-title-large font-normal leading-tight">
                {{ bannerMeta.title }}
              </div>
              <div class="sm:hidden text-body-medium opacity-80 mt-0.5 truncate">
                {{ bannerMeta.desc }}
              </div>
              <div class="hidden sm:block text-title-medium font-medium leading-tight">
                全部
              </div>
              <div class="hidden sm:block text-body-small opacity-80 mt-0.5 truncate">
                {{ desktopAllDesc }}
              </div>
            </div>
          </div>
          <LuChevronRight class="size-5 sm:size-4.5 opacity-75 shrink-0" />
        </button>

        <!-- Groups Section Header -->
        <div
          v-if="client.sidebar.categories.length"
          class="flex items-center justify-between px-2.5 pt-2 sm:pt-1"
        >
          <span class="text-label-large text-primary font-medium tracking-wide">订阅源</span>
          <MdIconButton
            :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
            @click="toggleAllGroups"
          >
            <LuChevronsUpDown v-if="allGroupsCollapsed" class="size-4.5 text-primary" />
            <LuChevronsDownUp v-else class="size-4.5 text-primary" />
          </MdIconButton>
        </div>

        <!-- MD3 Group Cards (ReadYou GroupWithFeedsContainer) -->
        <div
          v-for="cat in client.sidebar.categories"
          :key="cat.id"
          class="rounded-corner-xl-increased sm:rounded-corner-xl bg-surface-container-low overflow-hidden transition-colors border border-outline-variant/20"
        >
          <!-- Group Header Row (long-press / right-click / hover menu -> GroupOptionSheet) -->
          <div
            class="group/cat flex items-center justify-between gap-2 pl-5 pr-3.5 sm:pl-4 sm:pr-2.5 py-4 sm:py-3.5 cursor-pointer transition-colors"
            :class="
              !settingsOpen && client.selectedCategoryId === cat.id && !client.selectedFeedId
                ? 'bg-secondary-container/80 text-on-secondary-container'
                : 'text-on-surface hover:bg-on-surface/5'
            "
            @pointerdown="groupPress.onPointerDown(cat, $event)"
            @pointermove="groupPress.onPointerMove"
            @pointerup="groupPress.onPointerEnd"
            @pointercancel="groupPress.onPointerEnd"
            @pointerleave="groupPress.onPointerEnd"
            @contextmenu="groupPress.onContextMenu(cat, $event)"
            @click="onSelectGroup(cat)"
          >
            <span class="text-title-medium sm:text-title-small font-medium sm:font-semibold truncate flex-1">
              {{ cat.title }}
            </span>
            <div class="flex items-center gap-1.5 shrink-0">
              <button
                type="button"
                title="管理分组"
                class="hidden sm:inline-flex size-7 rounded-corner-full items-center justify-center text-on-surface-variant opacity-0 group-hover/cat:opacity-100 hover:bg-on-surface/10 transition cursor-pointer"
                @click.stop="emit('openGroupOptions', cat)"
              >
                <LuMoreVertical class="size-4" />
              </button>
              <span
                v-if="cat.unread_count > 0"
                class="px-2 py-0.5 rounded-corner-full bg-surface-container-highest/80 text-label-small font-medium text-on-surface-variant"
              >
                {{ cat.unread_count }}
              </span>
              <button
                type="button"
                class="size-7 rounded-corner-full bg-surface-container-high text-on-surface-variant flex items-center justify-center hover:bg-surface-container-highest transition cursor-pointer"
                :title="collapsedCats[cat.id] ? '展开' : '折叠'"
                @click.stop="toggleCategoryCollapse(cat.id)"
              >
                <LuChevronDown v-if="collapsedCats[cat.id]" class="size-4" />
                <LuChevronUp v-else class="size-4" />
              </button>
            </div>
          </div>

          <!-- Feed Items Inside Group -->
          <div
            v-if="!collapsedCats[cat.id] && feedsInCategory(cat.id).length"
            class="px-2.5 sm:px-2 pb-3 sm:pb-2.5 flex flex-col gap-0.5"
          >
            <div
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              role="button"
              tabindex="0"
              class="group/feed w-full flex items-center gap-3 sm:gap-2.5 pl-3 pr-2 py-2.5 rounded-corner-lg text-left transition-all duration-150 active:scale-[0.985] cursor-pointer"
              :class="
                !settingsOpen && client.selectedFeedId === feed.id
                  ? 'bg-secondary-container text-on-secondary-container font-medium'
                  : 'text-on-surface-variant hover:bg-on-surface/5'
              "
              @pointerdown="feedPress.onPointerDown(feed, $event)"
              @pointermove="feedPress.onPointerMove"
              @pointerup="feedPress.onPointerEnd"
              @pointercancel="feedPress.onPointerEnd"
              @pointerleave="feedPress.onPointerEnd"
              @contextmenu="feedPress.onContextMenu(feed, $event)"
              @click="onSelectFeed(feed)"
              @keydown.enter.prevent="emit('selectScope', { categoryId: null, feedId: feed.id })"
            >
              <img
                v-if="feed.icon_url"
                :src="feed.icon_url"
                alt=""
                class="size-6 rounded-corner-sm object-cover shrink-0 bg-surface-container-high"
              />
              <span
                v-else
                class="size-6 rounded-corner-sm bg-primary/12 text-primary text-label-small font-semibold flex items-center justify-center shrink-0"
              >
                {{ feedInitial(feed.title) }}
              </span>
              <span class="text-body-medium truncate flex-1 text-on-surface">{{ feed.title }}</span>
              <button
                type="button"
                title="编辑订阅源"
                class="hidden sm:inline-flex size-7 rounded-corner-full items-center justify-center text-on-surface-variant opacity-0 group-hover/feed:opacity-100 hover:bg-on-surface/10 transition cursor-pointer shrink-0"
                @click.stop="emit('openFeedOptions', feed)"
              >
                <LuMoreVertical class="size-3.5" />
              </button>
              <span
                v-if="feed.unread_count > 0"
                class="px-2 min-w-5 h-5 inline-flex items-center justify-center rounded-corner-full text-label-small font-medium shrink-0"
                :class="
                  !settingsOpen && client.selectedFeedId === feed.id
                    ? 'bg-primary/15 text-on-secondary-container'
                    : 'bg-surface-container-high text-on-surface-variant'
                "
              >
                {{ feed.unread_count }}
              </span>
            </div>
          </div>
        </div>

        <MdEmptyState
          v-if="!client.loadingSidebar && client.sidebar.feeds.length === 0"
          title="尚未添加订阅"
          description="点击右上角加号添加订阅源，或下拉刷新同步云端账户。"
          class="py-10"
        >
          <template #icon><LuRss class="size-6" /></template>
        </MdEmptyState>

        <p
          v-else-if="client.sidebar.feeds.length > 0"
          class="text-center text-label-small text-on-surface-variant/65 pt-1 pb-2"
        >
          下拉刷新 · 长按订阅源或分组可编辑
        </p>
      </div>
    </div>
  </aside>
</template>
