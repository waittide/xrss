<script setup lang="ts">
import { computed, ref, toRef } from 'vue'
import {
  LuChevronDown,
  LuChevronRight,
  LuChevronUp,
  LuChevronsDownUp,
  LuChevronsUpDown,
  LuMoreVertical,
  LuLayers,
  LuPlus,
  LuRss,
  LuSettings,
} from 'vue-icons-plus/lu'
import { MdEmptyState, MdIconButton } from '@/components/ui'
import { useThemeStore } from '@/stores/theme'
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
  toggleSettings: []
  refresh: []
}>()

const client = useClientStore()
const theme = useThemeStore()

const scrollRef = ref<HTMLElement | null>(null)
const collapsedCats = ref<Record<string, boolean>>({})

const ptr = usePullToRefresh(scrollRef, toRef(props, 'refreshing'), () => emit('refresh'))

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
    class="relative flex-1 min-h-0 sm:flex-none flex-col w-full sm:w-76 lg:w-80 shrink-0 bg-surface-container-lowest sm:bg-surface-container border-r border-outline-variant/25 overflow-hidden select-none"
  >
    <!-- Minimalist MD3 Top App Bar (No account pill, no refresh button) -->
    <header
      class="flex items-center justify-between gap-2 px-5 pt-[max(0.875rem,env(safe-area-inset-top))] pb-3 shrink-0"
    >
      <div class="flex items-center gap-3 min-w-0">
        <img
          :src="theme.appIconSrc"
          alt="XRSS"
          class="size-9 rounded-[12px] shrink-0 shadow-elevation-1"
        />
        <span class="text-title-large font-semibold text-on-surface tracking-tight truncate">
          XRSS
        </span>
      </div>

      <!-- Desktop quick actions (Mobile uses FAB + Bottom Navigation Bar) -->
      <div class="hidden sm:flex items-center gap-0.5 shrink-0">
        <MdIconButton
          v-if="client.activeAccount?.kind !== 'fever'"
          title="添加订阅"
          @click="emit('openSubscribe')"
        >
          <LuPlus class="size-5" />
        </MdIconButton>
        <MdIconButton
          title="设置"
          :active="settingsOpen"
          @click="emit('toggleSettings')"
        >
          <LuSettings class="size-5" />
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
        class="h-full overflow-y-auto px-4 pb-24 sm:pb-6 flex flex-col gap-3.5 overscroll-y-contain"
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
        <!-- Expressive MD3 Hero Banner: All Subscriptions -->
        <button
          type="button"
          class="w-full flex items-center justify-between gap-3 px-5 py-4 rounded-[28px] transition-all duration-150 active:scale-[0.985] cursor-pointer text-left"
          :class="
            !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
              ? 'bg-primary-container text-on-primary-container shadow-elevation-1'
              : 'bg-surface-container-low text-on-surface hover:bg-surface-container-high'
          "
          @click="emit('selectScope', { categoryId: null, feedId: null })"
        >
          <div class="flex items-center gap-3.5 min-w-0">
            <span
              class="size-10 rounded-[14px] flex items-center justify-center shrink-0"
              :class="
                !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
                  ? 'bg-primary/15 text-on-primary-container'
                  : 'bg-secondary-container/70 text-on-secondary-container'
              "
            >
              <LuLayers class="size-5" />
            </span>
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

        <!-- Groups Section Header -->
        <div
          v-if="client.sidebar.categories.length"
          class="flex items-center justify-between px-2 pt-1"
        >
          <span class="text-label-large text-primary font-medium tracking-wide">订阅分组</span>
          <MdIconButton
            size="sm"
            :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
            @click="toggleAllGroups"
          >
            <LuChevronsUpDown v-if="allGroupsCollapsed" class="size-4" />
            <LuChevronsDownUp v-else class="size-4" />
          </MdIconButton>
        </div>

        <!-- MD3 Group Cards -->
        <div
          v-for="cat in client.sidebar.categories"
          :key="cat.id"
          class="rounded-[24px] bg-surface-container-low overflow-hidden transition-colors border border-outline-variant/20"
        >
          <!-- Group Header Row (long-press / right-click / hover menu -> GroupOptionSheet) -->
          <div
            class="group/cat flex items-center justify-between gap-2 pl-4 pr-2.5 py-3.5 cursor-pointer transition-colors"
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
            <span class="text-title-small font-semibold truncate flex-1">{{ cat.title }}</span>
            <div class="flex items-center gap-1 shrink-0">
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
                class="size-7 rounded-corner-full bg-surface-container-high/80 text-on-surface-variant flex items-center justify-center hover:brightness-95 transition cursor-pointer"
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
            class="px-2 pb-2.5 flex flex-col gap-0.5"
          >
            <div
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              role="button"
              tabindex="0"
              class="group/feed w-full flex items-center gap-2.5 pl-3 pr-2 py-2.5 rounded-[16px] text-left transition-all duration-150 active:scale-[0.985] cursor-pointer"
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
                class="size-6 rounded-[8px] object-cover shrink-0 bg-surface-container-high"
              />
              <span
                v-else
                class="size-6 rounded-[8px] bg-primary/12 text-primary text-[11px] font-semibold flex items-center justify-center shrink-0"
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
                class="px-1.5 min-w-5 h-5 inline-flex items-center justify-center rounded-corner-full text-label-small font-medium shrink-0"
                :class="
                  !settingsOpen && client.selectedFeedId === feed.id
                    ? 'bg-primary/15 text-on-secondary-container'
                    : 'bg-surface-container-highest/75 text-on-surface-variant'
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
          description="点击右下角按钮添加订阅源，或下拉刷新同步云端账户。"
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

    <!-- Mobile MD3 Floating Action Button (Add Subscription) -->
    <button
      v-if="client.activeAccount?.kind !== 'fever'"
      type="button"
      title="添加订阅"
      class="sm:hidden absolute right-4 bottom-4 z-30 size-14 rounded-[16px] bg-primary-container text-on-primary-container shadow-elevation-3 flex items-center justify-center active:scale-95 transition-transform cursor-pointer"
      @click="emit('openSubscribe')"
    >
      <LuPlus class="size-6" />
    </button>
  </aside>
</template>
