<script setup lang="ts">
import { computed, onBeforeUnmount, ref, toRef, watch } from 'vue'
import {
  LuArrowDown,
  LuArrowUp,
  LuArrowUpDown,
  LuCheck,
  LuCheckCheck,
  LuChevronDown,
  LuChevronRight,
  LuChevronUp,
  LuChevronsDownUp,
  LuChevronsUpDown,
  LuCircleDot,
  LuGripVertical,
  LuLayers,
  LuMoreVertical,
  LuPlus,
  LuRefreshCw,
  LuRss,
  LuSettings,
  LuStar,
} from 'vue-icons-plus/lu'
import { MdEmptyState } from '@/components/ui'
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
const sortListRef = ref<HTMLElement | null>(null)
const collapsedCats = ref<Record<string, boolean>>({})
const sortingGroups = ref(false)
const draggingCatId = ref<string | null>(null)
const dragFromIdx = ref(-1)
const dragOverIdx = ref(-1)
const dragFloatingY = ref(0)
const dragRowHeight = ref(48)
let dragGrabOffsetY = 0
let activeDragPointerId = -1
let activeDragClientY = 0
let dragMaxScrollTop = 0
let autoScrollRaf: number | null = null

const draggingCat = computed(() =>
  draggingCatId.value
    ? orderedCategories.value.find((c) => c.id === draggingCatId.value) ?? null
    : null,
)

function stopAutoScroll(): void {
  if (autoScrollRaf !== null) {
    cancelAnimationFrame(autoScrollRaf)
    autoScrollRaf = null
  }
}

function cleanupDragListeners(): void {
  window.removeEventListener('pointermove', onDragPointerMove)
  window.removeEventListener('pointerup', onDragPointerEnd)
  window.removeEventListener('pointercancel', onDragPointerEnd)
  window.removeEventListener('touchmove', onDragTouchMove)
  if (typeof document !== 'undefined') {
    document.body.style.cursor = ''
  }
}

function resetDragState(): void {
  stopAutoScroll()
  cleanupDragListeners()
  draggingCatId.value = null
  dragFromIdx.value = -1
  dragOverIdx.value = -1
  dragFloatingY.value = 0
  activeDragPointerId = -1
}

watch(
  () => client.activeAccountId,
  () => {
    resetDragState()
    sortingGroups.value = false
  },
)

onBeforeUnmount(() => {
  resetDragState()
})

const ptr = usePullToRefresh(scrollRef, toRef(props, 'refreshing'), () => emit('refresh'))

const orderedCategories = computed(() => client.orderedCategories)

const showStarredFiltered = computed(
  () => client.filter === 'starred' && Boolean(client.sidebar.has_starred_counts),
)

function feedCountForFilter(feed: ClientFeedDto): number {
  if (client.filter === 'unread') return feed.unread_count
  if (client.filter === 'starred') return feed.starred_count ?? 0
  if (client.filter === 'read') return feed.read_count ?? 0
  return feed.unread_count + (feed.read_count ?? 0)
}

function categoryCountForFilter(cat: ClientCategoryDto): number {
  if (client.filter === 'unread') return cat.unread_count
  if (client.filter === 'starred') return cat.starred_count ?? 0
  if (client.filter === 'read') return cat.read_count ?? 0
  return cat.unread_count + (cat.read_count ?? 0)
}

function feedsInCategory(catId: string): ClientFeedDto[] {
  const list = client.sidebar.feeds.filter((f) => f.category_id === catId)
  if (!sortingGroups.value && showStarredFiltered.value) {
    return list.filter((f) => (f.starred_count ?? 0) > 0)
  }
  return list
}

const visibleCategories = computed(() => {
  if (sortingGroups.value || !showStarredFiltered.value) {
    return orderedCategories.value
  }
  return orderedCategories.value.filter(
    (c) => (c.starred_count ?? 0) > 0 || feedsInCategory(c.id).length > 0,
  )
})

const allGroupsCollapsed = computed(
  () =>
    visibleCategories.value.length > 0 &&
    visibleCategories.value.every((c) => Boolean(collapsedCats.value[c.id])),
)

const totalAllCount = computed(
  () => client.sidebar.total_unread + (client.sidebar.total_read ?? 0),
)

const bannerMeta = computed(() => {
  if (client.filter === 'starred') {
    const starTotal = client.sidebar.total_starred ?? 0
    return {
      title: '星标',
      desc: client.sidebar.has_starred_counts
        ? starTotal > 0
          ? `${starTotal} 篇星标`
          : '暂无星标文章'
        : '已收藏的文章',
      icon: LuStar,
    }
  }
  if (client.filter === 'read') {
    const readTotal = client.sidebar.total_read ?? 0
    return {
      title: '已读',
      desc: readTotal > 0 ? `${readTotal} 篇已读` : '暂无已读文章',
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
      totalAllCount.value > 0
        ? `${totalAllCount.value} 篇文章 · ${client.sidebar.feeds.length} 个订阅源`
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
  if (client.filter === 'starred') {
    const starTotal = client.sidebar.total_starred ?? 0
    return client.sidebar.has_starred_counts
      ? starTotal > 0
        ? `${starTotal} 篇星标`
        : '暂无星标文章'
      : '全部星标文章'
  }
  if (client.filter === 'read') {
    const readTotal = client.sidebar.total_read ?? 0
    return readTotal > 0 ? `${readTotal} 篇已读` : '暂无已读文章'
  }
  return totalAllCount.value > 0
    ? `${totalAllCount.value} 篇文章`
    : `${client.sidebar.feeds.length} 个订阅源`
})

function scrollToTop(): void {
  scrollRef.value?.scrollTo({ top: 0, behavior: 'smooth' })
}

function toggleAllGroups(): void {
  const nextCollapsed = !allGroupsCollapsed.value
  const map: Record<string, boolean> = {}
  for (const c of orderedCategories.value) {
    map[c.id] = nextCollapsed
  }
  collapsedCats.value = map
}

function toggleSortingGroups(): void {
  resetDragState()
  sortingGroups.value = !sortingGroups.value
}

function moveCategory(fromIdx: number, toIdx: number, persist = true): void {
  const list = orderedCategories.value.map((c) => c.id)
  if (fromIdx < 0 || toIdx < 0 || fromIdx >= list.length || toIdx >= list.length || fromIdx === toIdx) {
    return
  }
  const [moved] = list.splice(fromIdx, 1)
  if (!moved) return
  list.splice(toIdx, 0, moved)
  client.setCategoryOrder(list, persist)
}

function sortRowShiftY(idx: number): number {
  const from = dragFromIdx.value
  const over = dragOverIdx.value
  if (from < 0 || over < 0 || idx === from) return 0
  if (from < over && idx > from && idx <= over) {
    return -dragRowHeight.value
  }
  if (from > over && idx >= over && idx < from) {
    return dragRowHeight.value
  }
  return 0
}

function updateDragPosition(clientY: number): void {
  const listEl = sortListRef.value
  const count = orderedCategories.value.length
  if (!listEl || count <= 1 || dragFromIdx.value < 0) return
  const listRect = listEl.getBoundingClientRect()
  const rowH = dragRowHeight.value || 48
  const maxTop = Math.max(0, (count - 1) * rowH)
  const rawTop = clientY - listRect.top - dragGrabOffsetY
  const clampedTop = Math.max(0, Math.min(maxTop, rawTop))
  dragFloatingY.value = clampedTop
  dragOverIdx.value = Math.max(0, Math.min(count - 1, Math.round(clampedTop / rowH)))
}

function stepDragAutoScroll(): void {
  if (!draggingCatId.value || activeDragPointerId === -1) {
    autoScrollRaf = null
    return
  }
  const container = scrollRef.value
  if (container && dragMaxScrollTop > 0) {
    const rect = container.getBoundingClientRect()
    const edge = 56
    let speed = 0
    if (activeDragClientY < rect.top + edge && container.scrollTop > 0) {
      const ratio = Math.min(1, Math.max(0, (rect.top + edge - activeDragClientY) / edge))
      speed = -Math.ceil(3 + ratio * 10)
    } else if (
      activeDragClientY > rect.bottom - edge &&
      container.scrollTop < dragMaxScrollTop
    ) {
      const ratio = Math.min(1, Math.max(0, (activeDragClientY - (rect.bottom - edge)) / edge))
      speed = Math.ceil(3 + ratio * 10)
    }
    if (speed !== 0) {
      const target = Math.max(0, Math.min(dragMaxScrollTop, container.scrollTop + speed))
      if (target !== container.scrollTop) {
        container.scrollTop = target
        updateDragPosition(activeDragClientY)
      }
    }
  }
  autoScrollRaf = requestAnimationFrame(stepDragAutoScroll)
}

function onDragTouchMove(e: TouchEvent): void {
  if (activeDragPointerId !== -1) {
    e.preventDefault()
  }
}

function onDragPointerMove(e: PointerEvent): void {
  if (e.pointerId !== activeDragPointerId) return
  e.preventDefault()
  activeDragClientY = e.clientY
  updateDragPosition(e.clientY)
}

function onDragPointerEnd(e: PointerEvent): void {
  if (e.pointerId !== activeDragPointerId) return
  const from = dragFromIdx.value
  const to = dragOverIdx.value
  resetDragState()
  if (from >= 0 && to >= 0 && from !== to) {
    moveCategory(from, to, true)
  }
}

function onSortRowPointerDown(catId: string, idx: number, e: PointerEvent): void {
  if (!sortingGroups.value || orderedCategories.value.length <= 1) return
  if (e.pointerType === 'mouse' && e.button !== 0) return
  const target = e.target as HTMLElement | null
  if (target?.closest('[data-sort-actions]')) return
  const rowEl = e.currentTarget as HTMLElement | null
  const listEl = sortListRef.value
  if (!rowEl || !listEl) return

  e.preventDefault()
  e.stopPropagation()
  resetDragState()

  const container = scrollRef.value
  dragMaxScrollTop = container
    ? Math.max(0, container.scrollHeight - container.clientHeight)
    : 0
  const rowRect = rowEl.getBoundingClientRect()
  const listRect = listEl.getBoundingClientRect()
  dragRowHeight.value = rowRect.height || 48
  dragGrabOffsetY = e.clientY - rowRect.top
  draggingCatId.value = catId
  dragFromIdx.value = idx
  dragOverIdx.value = idx
  dragFloatingY.value = Math.max(0, rowRect.top - listRect.top)
  activeDragPointerId = e.pointerId
  activeDragClientY = e.clientY

  if (typeof document !== 'undefined') {
    document.body.style.cursor = 'grabbing'
  }
  window.addEventListener('pointermove', onDragPointerMove, { passive: false })
  window.addEventListener('pointerup', onDragPointerEnd)
  window.addEventListener('pointercancel', onDragPointerEnd)
  window.addEventListener('touchmove', onDragTouchMove, { passive: false })
  if (dragMaxScrollTop > 0) {
    autoScrollRaf = requestAnimationFrame(stepDragAutoScroll)
  }
}

function toggleCategoryCollapse(catId: string): void {
  collapsedCats.value[catId] = !collapsedCats.value[catId]
}

function feedInitial(title: string): string {
  const clean = title.trim()
  return clean ? clean.slice(0, 1).toUpperCase() : 'R'
}

const feedPress = useLongPress<ClientFeedDto>((feed) => emit('openFeedOptions', feed))
const groupPress = useLongPress<ClientCategoryDto>((cat) => emit('openGroupOptions', cat))

function onSelectGroup(cat: ClientCategoryDto): void {
  if (sortingGroups.value) return
  if (groupPress.shouldIgnoreClick()) return
  emit('selectScope', { categoryId: cat.id, feedId: null })
}

function onSelectFeed(feed: ClientFeedDto): void {
  if (sortingGroups.value) return
  if (feedPress.shouldIgnoreClick()) return
  emit('selectScope', { categoryId: null, feedId: feed.id })
}

function onScrollTouchStart(e: TouchEvent): void {
  if (sortingGroups.value) return
  ptr.onTouchStart(e)
}

function onScrollTouchMove(e: TouchEvent): void {
  if (sortingGroups.value) return
  ptr.onTouchMove(e)
}

function onScrollTouchEnd(): void {
  if (sortingGroups.value) return
  ptr.onTouchEnd()
}

function onScrollMouseDown(e: MouseEvent): void {
  if (sortingGroups.value) return
  ptr.onMouseDown(e)
}

function onScrollMouseMove(e: MouseEvent): void {
  if (sortingGroups.value) return
  ptr.onMouseMove(e)
}

function onScrollMouseUp(): void {
  if (sortingGroups.value) return
  ptr.onMouseUp()
}
</script>

<template>
  <aside class="feeds-pane">
    <!-- Compact (< 840px) ReadYou TopAppBar -->
    <header class="compact-header" @click="scrollToTop">
      <m3e-icon-button
        title="设置"
        aria-label="设置"
        :variant="settingsOpen ? 'tonal' : 'standard'"
        @click.stop="emit('toggleSettings')"
      >
        <LuSettings class="icon-md" />
      </m3e-icon-button>

      <m3e-icon-button
        v-if="client.activeAccount?.kind !== 'fever'"
        title="添加订阅"
        aria-label="添加订阅"
        @click.stop="emit('openSubscribe')"
      >
        <LuPlus class="icon-md" />
      </m3e-icon-button>
    </header>

    <!-- Expanded (>= 840px) Pane Header -->
    <header class="expanded-header">
      <button type="button" class="account-heading-btn" @click="emit('openAccounts')">
        <div class="md-title-medium heading-title">{{ bannerMeta.title }}</div>
        <div class="md-label-small heading-sub">
          {{ client.activeAccount?.name || 'XRSS' }}
        </div>
      </button>
      <m3e-icon-button
        title="刷新订阅"
        aria-label="刷新订阅"
        :disabled="refreshing"
        @click="emit('refresh')"
      >
        <LuRefreshCw class="icon-sm" :class="{ 'is-spinning': refreshing }" />
      </m3e-icon-button>
    </header>

    <!-- Pull-to-Refresh Scroll Body -->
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
        :class="{ 'is-dragging': Boolean(draggingCatId) }"
        :style="
          ptr.pullDistance.value > 0
            ? { transform: `translateY(${ptr.pullDistance.value * 0.45}px)` }
            : undefined
        "
        @touchstart.passive="onScrollTouchStart"
        @touchmove="onScrollTouchMove"
        @touchend="onScrollTouchEnd"
        @mousedown="onScrollMouseDown"
        @mousemove="onScrollMouseMove"
        @mouseup="onScrollMouseUp"
      >
        <div class="scroll-stack">
          <!-- Compact ReadYou DisplayText -->
          <button type="button" class="compact-account-btn" @click="emit('openAccounts')">
            <h1 class="md-display-small compact-account-name">
              {{ client.activeAccount?.name || 'Local' }}
            </h1>
          </button>

          <!-- Expressive Hero Banner / All Scope Card -->
          <button
            type="button"
            class="hero-banner"
            :class="{
              'is-selected': !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId,
            }"
            @click="emit('selectScope', { categoryId: null, feedId: null })"
          >
            <div class="hero-left">
              <span class="hero-icon-badge">
                <component :is="bannerMeta.icon" class="hero-icon" />
              </span>
              <div class="hero-text">
                <div class="md-title-large hero-title-compact">{{ bannerMeta.title }}</div>
                <div class="md-body-medium hero-desc-compact">{{ bannerMeta.desc }}</div>
                <div class="md-title-small hero-title-expanded">全部</div>
                <div class="md-body-small hero-desc-expanded">{{ desktopAllDesc }}</div>
              </div>
            </div>
            <LuChevronRight class="hero-chevron" />
          </button>

          <!-- Groups Section Header -->
          <div v-if="orderedCategories.length" class="groups-header">
            <span class="md-label-large groups-heading">订阅源</span>
            <div class="groups-actions">
              <m3e-button
                v-if="sortingGroups"
                variant="filled"
                size="extra-small"
                @click="toggleSortingGroups"
              >
                <LuCheck slot="icon" class="icon-xs" />
                完成
              </m3e-button>
              <template v-else>
                <m3e-icon-button
                  v-if="orderedCategories.length > 1"
                  size="small"
                  title="排序分组"
                  aria-label="排序分组"
                  @click="toggleSortingGroups"
                >
                  <LuArrowUpDown class="icon-sm is-primary" />
                </m3e-icon-button>
                <m3e-icon-button
                  size="small"
                  :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
                  :aria-label="allGroupsCollapsed ? '全部展开' : '全部折叠'"
                  @click="toggleAllGroups"
                >
                  <LuChevronsUpDown v-if="allGroupsCollapsed" class="icon-sm is-primary" />
                  <LuChevronsDownUp v-else class="icon-sm is-primary" />
                </m3e-icon-button>
              </template>
            </div>
          </div>

          <!-- Compact Sortable List with 1:1 Clamped Floating Drag Preview -->
          <div
            v-if="sortingGroups && orderedCategories.length"
            ref="sortListRef"
            class="sort-list"
          >
            <div
              v-for="(cat, catIdx) in orderedCategories"
              :key="cat.id"
              class="sort-row"
              :class="{
                'is-shifting': Boolean(draggingCatId),
                'is-ghost-slot': draggingCatId === cat.id,
                'is-grabbable': orderedCategories.length > 1,
              }"
              :style="
                draggingCatId && draggingCatId !== cat.id
                  ? { transform: `translateY(${sortRowShiftY(catIdx)}px)` }
                  : undefined
              "
              @pointerdown="onSortRowPointerDown(cat.id, catIdx, $event)"
              @touchmove.prevent
              @contextmenu.prevent
            >
              <div class="sort-row-left">
                <span class="grip-wrap" aria-hidden="true">
                  <LuGripVertical class="icon-sm" />
                </span>
                <span class="md-title-small sort-row-title">{{ cat.title }}</span>
              </div>

              <div data-sort-actions class="sort-row-actions">
                <m3e-icon-button
                  size="extra-small"
                  title="上移"
                  aria-label="上移"
                  :disabled="catIdx === 0"
                  @click.stop="moveCategory(catIdx, catIdx - 1)"
                >
                  <LuArrowUp class="icon-sm" />
                </m3e-icon-button>
                <m3e-icon-button
                  size="extra-small"
                  title="下移"
                  aria-label="下移"
                  :disabled="catIdx === orderedCategories.length - 1"
                  @click.stop="moveCategory(catIdx, catIdx + 1)"
                >
                  <LuArrowDown class="icon-sm" />
                </m3e-icon-button>
              </div>
            </div>

            <!-- 1:1 Clamped Floating Drag Preview -->
            <div
              v-if="draggingCat"
              class="sort-floating-row"
              :style="{
                height: `${dragRowHeight}px`,
                transform: `translateY(${dragFloatingY}px)`,
              }"
            >
              <div class="sort-row-left">
                <span class="grip-wrap is-primary" aria-hidden="true">
                  <LuGripVertical class="icon-sm" />
                </span>
                <span class="md-title-small sort-floating-title">{{ draggingCat.title }}</span>
              </div>
              <div class="sort-row-actions is-dimmed">
                <span class="sort-placeholder-btn"><LuArrowUp class="icon-sm" /></span>
                <span class="sort-placeholder-btn"><LuArrowDown class="icon-sm" /></span>
              </div>
            </div>
          </div>

          <!-- Group Cards with Feeds -->
          <template v-else>
            <MdEmptyState
              v-if="showStarredFiltered && visibleCategories.length === 0 && client.sidebar.feeds.length > 0"
              title="暂无星标文章"
              description="在阅读文章时点击星标，即可在此快速查看收藏内容。"
            >
              <template #icon><LuStar class="icon-lg" /></template>
            </MdEmptyState>

            <div v-for="cat in visibleCategories" :key="cat.id" class="group-card">
              <div
                class="group-header"
                :class="{
                  'is-selected':
                    !settingsOpen && client.selectedCategoryId === cat.id && !client.selectedFeedId,
                }"
                @pointerdown="groupPress.onPointerDown(cat, $event)"
                @pointermove="groupPress.onPointerMove($event)"
                @pointerup="groupPress.onPointerEnd()"
                @pointercancel="groupPress.onPointerEnd()"
                @pointerleave="groupPress.onPointerEnd()"
                @contextmenu="groupPress.onContextMenu(cat, $event)"
                @click="onSelectGroup(cat)"
              >
                <span class="group-title">{{ cat.title }}</span>
                <div class="group-header-right">
                  <button
                    type="button"
                    title="编辑分组"
                    aria-label="编辑分组"
                    class="hover-more-btn"
                    @click.stop="emit('openGroupOptions', cat)"
                  >
                    <LuMoreVertical class="icon-xs" />
                  </button>
                  <span v-if="categoryCountForFilter(cat) > 0" class="unread-pill md-label-small">
                    {{ categoryCountForFilter(cat) }}
                  </span>
                  <button
                    v-if="feedsInCategory(cat.id).length > 0"
                    type="button"
                    class="collapse-btn"
                    :title="collapsedCats[cat.id] ? '展开' : '折叠'"
                    @click.stop="toggleCategoryCollapse(cat.id)"
                  >
                    <LuChevronDown v-if="collapsedCats[cat.id]" class="icon-sm" />
                    <LuChevronUp v-else class="icon-sm" />
                  </button>
                </div>
              </div>

              <div
                v-if="!sortingGroups && !collapsedCats[cat.id] && feedsInCategory(cat.id).length"
                class="feed-list"
              >
                <div
                  v-for="feed in feedsInCategory(cat.id)"
                  :key="feed.id"
                  role="button"
                  tabindex="0"
                  class="feed-row"
                  :class="{ 'is-selected': !settingsOpen && client.selectedFeedId === feed.id }"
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
                    class="feed-favicon"
                  />
                  <span v-else class="feed-initial md-label-small">
                    {{ feedInitial(feed.title) }}
                  </span>
                  <span class="md-body-medium feed-title">{{ feed.title }}</span>
                  <button
                    type="button"
                    title="编辑订阅源"
                    aria-label="编辑订阅源"
                    class="hover-more-btn"
                    @click.stop="emit('openFeedOptions', feed)"
                  >
                    <LuMoreVertical class="icon-xs" />
                  </button>
                  <span
                    v-if="feedCountForFilter(feed) > 0"
                    class="unread-pill md-label-small"
                    :class="{ 'is-on-selected': !settingsOpen && client.selectedFeedId === feed.id }"
                  >
                    {{ feedCountForFilter(feed) }}
                  </span>
                </div>
              </div>
            </div>
          </template>

          <!-- Skeleton while loading -->
          <div
            v-if="client.loadingSidebar && client.sidebar.feeds.length === 0 && orderedCategories.length === 0"
            class="skeleton-stack"
            aria-busy="true"
          >
            <div v-for="n in 3" :key="n" class="skeleton-card">
              <div class="skel-bar skel-short" />
              <div class="skel-bar skel-long" />
              <div class="skel-bar skel-mid" />
            </div>
          </div>

          <MdEmptyState
            v-else-if="!client.loadingSidebar && client.sidebar.feeds.length === 0 && orderedCategories.length === 0"
            title="尚未添加订阅"
            description="点击右上角加号添加订阅源，或下拉刷新同步云端账户。"
          >
            <template #icon><LuRss class="icon-lg" /></template>
          </MdEmptyState>
        </div>
      </div>
    </div>
  </aside>
</template>

<style scoped>
.feeds-pane {
  position: relative;
  display: flex;
  flex-direction: column;
  flex: 1;
  min-height: 0;
  width: 100%;
  flex-shrink: 0;
  background: var(--md-sys-color-surface);
  border-right: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  overflow: hidden;
  user-select: none;
}

@media (min-width: 840px) {
  .feeds-pane {
    flex: none;
    width: 100%;
    height: 100%;
    border-right: none;
  }
}

.compact-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  min-height: 3rem;
  padding: calc(0.375rem + var(--safe-area-top)) 0.5rem 0;
  background: var(--md-sys-color-surface);
  flex-shrink: 0;
}

@media (min-width: 840px) {
  .compact-header {
    display: none;
  }
}

.expanded-header {
  display: none;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  min-height: 3.5rem;
  padding: calc(0.5rem + var(--safe-area-top)) 1rem 0.25rem;
  flex-shrink: 0;
}

@media (min-width: 840px) {
  .expanded-header {
    display: flex;
  }
}

.account-heading-btn {
  text-align: left;
  min-width: 0;
  border: none;
  background: transparent;
  padding: 0;
  cursor: pointer;
  transition: opacity 150ms ease;
}

.account-heading-btn:hover {
  opacity: 0.8;
}

.heading-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 600;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.heading-sub {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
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
  padding: 0 1rem max(1.5rem, var(--safe-area-bottom));
  overscroll-behavior-y: contain;
}

@media (min-width: 840px) {
  .scroll-body {
    padding-top: 0.25rem;
  }
}

.scroll-body.is-dragging {
  touch-action: none;
}

.scroll-stack {
  display: flex;
  flex-direction: column;
  gap: 0.875rem;
}

.compact-account-btn {
  width: 100%;
  text-align: left;
  padding: 0.25rem 0.5rem;
  border: none;
  background: transparent;
  cursor: pointer;
}

@media (min-width: 840px) {
  .compact-account-btn {
    display: none;
  }
}

.compact-account-name {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hero-banner {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 1.25rem;
  border-radius: var(--md-sys-shape-corner-extra-large-increased);
  border: 1px solid transparent;
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
  box-shadow: var(--md-sys-elevation-1);
  text-align: left;
  cursor: pointer;
  transition: transform 150ms ease, background-color 150ms ease;
}

.hero-banner:active {
  transform: scale(0.985);
}

@media (min-width: 840px) {
  .hero-banner {
    padding: 0.875rem 1rem;
    border-radius: var(--md-sys-shape-corner-extra-large);
    box-shadow: none;
    background: var(--md-sys-color-surface-container-low);
    color: var(--md-sys-color-on-surface);
    border-color: color-mix(in srgb, var(--md-sys-color-outline-variant) 22%, transparent);
  }

  .hero-banner:hover {
    background: var(--md-sys-color-surface-container);
  }

  .hero-banner.is-selected {
    background: color-mix(in srgb, var(--md-sys-color-secondary-container) 78%, transparent);
    color: var(--md-sys-color-on-secondary-container);
    border-color: transparent;
  }
}

.hero-left {
  display: flex;
  align-items: center;
  gap: 1rem;
  min-width: 0;
}

@media (min-width: 840px) {
  .hero-left {
    gap: 0.75rem;
  }
}

.hero-icon-badge {
  width: 2.5rem;
  height: 2.5rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: color-mix(in srgb, var(--md-sys-color-primary) 15%, transparent);
  color: var(--md-sys-color-on-primary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

@media (min-width: 840px) {
  .hero-icon-badge {
    width: 2.25rem;
    height: 2.25rem;
    background: var(--md-sys-color-surface-container-high);
    color: var(--md-sys-color-on-surface-variant);
  }

  .hero-banner.is-selected .hero-icon-badge {
    background: color-mix(in srgb, var(--md-sys-color-primary) 15%, transparent);
    color: var(--md-sys-color-primary);
  }
}

.hero-icon {
  width: 1.25rem;
  height: 1.25rem;
}

.hero-text {
  min-width: 0;
}

.hero-desc-compact {
  opacity: 0.8;
  margin-top: 0.125rem;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.hero-title-expanded,
.hero-desc-expanded {
  display: none;
}

@media (min-width: 840px) {
  .hero-title-compact,
  .hero-desc-compact {
    display: none;
  }

  .hero-title-expanded {
    display: block;
    font-weight: 600;
  }

  .hero-desc-expanded {
    display: block;
    opacity: 0.75;
    margin-top: 0.125rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
}

.hero-chevron {
  width: 1.25rem;
  height: 1.25rem;
  opacity: 0.7;
  flex-shrink: 0;
}

.groups-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  height: 2.5rem;
  padding-inline: 0.5rem;
  margin-top: 0.25rem;
}

.groups-heading {
  color: var(--md-sys-color-primary);
  letter-spacing: 0.025em;
}

.groups-actions {
  display: flex;
  align-items: center;
  gap: 0.25rem;
}

/* Compact 1:1 Clamped Sortable List */
.sort-list {
  position: relative;
  border-radius: var(--md-sys-shape-corner-extra-large);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 28%, transparent);
  overflow: hidden;
}

.sort-row {
  position: relative;
  display: flex;
  height: 3rem;
  align-items: center;
  justify-content: space-between;
  gap: 0.625rem;
  padding-inline: 0.75rem;
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 20%, transparent);
  user-select: none;
  touch-action: none;
  transition: background-color 150ms ease;
}

.sort-row:last-of-type {
  border-bottom: none;
}

.sort-row:hover {
  background: var(--md-sys-color-surface-container);
}

.sort-row.is-shifting {
  transition: transform 150ms var(--md-sys-motion-easing-standard);
}

.sort-row.is-ghost-slot {
  opacity: 0;
  pointer-events: none;
}

.sort-row.is-grabbable {
  cursor: grab;
}

.sort-row.is-grabbable:active {
  cursor: grabbing;
}

.sort-row-left {
  display: flex;
  min-width: 0;
  flex: 1;
  align-items: center;
  gap: 0.625rem;
}

.grip-wrap {
  display: flex;
  width: 1.25rem;
  height: 1.75rem;
  flex-shrink: 0;
  align-items: center;
  justify-content: center;
  color: var(--md-sys-color-on-surface-variant);
}

.sort-row-title,
.sort-floating-title {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}

.sort-floating-title {
  font-weight: 600;
}

.sort-row-actions {
  display: flex;
  align-items: center;
  gap: 0.25rem;
  flex-shrink: 0;
}

.sort-row-actions.is-dimmed {
  opacity: 0.45;
}

.sort-floating-row {
  pointer-events: none;
  position: absolute;
  inset-inline: 0;
  top: 0;
  z-index: 20;
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.625rem;
  padding-inline: 0.75rem;
  background: var(--md-sys-color-surface-container);
  color: var(--md-sys-color-on-surface);
  box-shadow: var(--md-sys-elevation-2);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-primary) 45%, transparent);
  border-radius: var(--md-sys-shape-corner-medium);
}

.sort-placeholder-btn {
  width: 1.75rem;
  height: 1.75rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  color: var(--md-sys-color-on-surface-variant);
}

/* Group Cards */
.group-card {
  border-radius: var(--md-sys-shape-corner-extra-large-increased);
  background: var(--md-sys-color-surface-container-low);
  overflow: hidden;
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 22%, transparent);
}

@media (min-width: 840px) {
  .group-card {
    border-radius: var(--md-sys-shape-corner-extra-large);
  }
}

.group-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.9rem 0.875rem 0.9rem 1.25rem;
  color: var(--md-sys-color-on-surface);
  cursor: pointer;
  transition: background-color 150ms ease;
}

@media (min-width: 840px) {
  .group-header {
    padding: 0.8rem 0.625rem 0.8rem 1rem;
  }
}

.group-header:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 5%, transparent);
}

.group-header.is-selected {
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 80%, transparent);
  color: var(--md-sys-color-on-secondary-container);
}

.group-title {
  font-size: 1rem;
  line-height: 1.4;
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  flex: 1;
}

@media (min-width: 840px) {
  .group-title {
    font-size: 0.875rem;
    font-weight: 600;
  }
}

.group-header-right {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  flex-shrink: 0;
}

.hover-more-btn {
  display: none;
  width: 1.75rem;
  height: 1.75rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-full);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  align-items: center;
  justify-content: center;
  opacity: 0;
  cursor: pointer;
  transition: opacity 150ms ease, background-color 150ms ease;
}

@media (min-width: 840px) {
  .hover-more-btn {
    display: inline-flex;
  }

  .group-header:hover .hover-more-btn,
  .feed-row:hover .hover-more-btn {
    opacity: 1;
  }

  .hover-more-btn:hover {
    background: color-mix(in srgb, var(--md-sys-color-on-surface) 10%, transparent);
  }
}

.collapse-btn {
  width: 1.75rem;
  height: 1.75rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
  transition: background-color 150ms ease;
}

.collapse-btn:hover {
  background: var(--md-sys-color-surface-container-highest);
}

.feed-list {
  padding: 0 0.625rem 0.75rem;
  display: flex;
  flex-direction: column;
  gap: 0.125rem;
}

@media (min-width: 840px) {
  .feed-list {
    padding: 0 0.5rem 0.625rem;
  }
}

.feed-row {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 0.75rem;
  padding: 0.625rem 0.5rem 0.625rem 0.75rem;
  border-radius: var(--md-sys-shape-corner-large);
  text-align: left;
  color: var(--md-sys-color-on-surface-variant);
  cursor: pointer;
  transition: background-color 150ms ease, transform 150ms ease;
}

.feed-row:active {
  transform: scale(0.985);
}

.feed-row:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 5%, transparent);
}

.feed-row.is-selected {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
  font-weight: 500;
}

.feed-favicon {
  width: 1.5rem;
  height: 1.5rem;
  border-radius: var(--md-sys-shape-corner-small);
  object-fit: cover;
  flex-shrink: 0;
  background: var(--md-sys-color-surface-container-high);
}

.feed-initial {
  width: 1.5rem;
  height: 1.5rem;
  border-radius: var(--md-sys-shape-corner-small);
  background: color-mix(in srgb, var(--md-sys-color-primary) 12%, transparent);
  color: var(--md-sys-color-primary);
  font-weight: 600;
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.feed-title {
  flex: 1;
  min-width: 0;
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.unread-pill {
  padding-inline: 0.5rem;
  min-width: 1.25rem;
  height: 1.25rem;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-on-surface-variant);
  font-weight: 500;
  flex-shrink: 0;
}

.unread-pill.is-on-selected {
  background: color-mix(in srgb, var(--md-sys-color-primary) 15%, transparent);
  color: var(--md-sys-color-on-secondary-container);
}

.skeleton-stack {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  padding-top: 0.25rem;
}

.skeleton-card {
  border-radius: var(--md-sys-shape-corner-extra-large);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 20%, transparent);
  padding: 1rem;
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
  animation: xrss-pulse 1.5s ease-in-out infinite;
}

.skel-bar {
  height: 0.875rem;
  border-radius: var(--md-sys-shape-corner-small);
  background: var(--md-sys-color-surface-container-high);
}

.skel-short { width: 7rem; height: 1rem; border-radius: 9999px; }
.skel-long { width: 80%; opacity: 0.8; }
.skel-mid { width: 60%; opacity: 0.6; }

@keyframes xrss-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.5; }
}

.is-primary { color: var(--md-sys-color-primary); }
.is-spinning { animation: xrss-spin 0.8s linear infinite; }
@keyframes xrss-spin { to { transform: rotate(360deg); } }

.icon-xs { width: 0.875rem; height: 0.875rem; }
.icon-sm { width: 1rem; height: 1rem; }
.icon-md { width: 1.25rem; height: 1.25rem; }
.icon-lg { width: 1.5rem; height: 1.5rem; }
</style>
