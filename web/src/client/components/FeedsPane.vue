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
import { Button, EmptyState } from '@/components/ui'
import type { ClientCategoryDto, ClientFeedDto } from '../api'
import { useLongPress } from '../composables/useLongPress'
import { usePullToRefresh } from '../composables/usePullToRefresh'
import { useClientStore } from '../stores/client'
import PullRefreshIndicator from './PullRefreshIndicator.vue'

const props = defineProps<{
  settingsOpen: boolean
  refreshing: boolean
  syncing?: boolean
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
const dragRowHeight = ref(44)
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
  if (
    fromIdx < 0 ||
    toIdx < 0 ||
    fromIdx >= list.length ||
    toIdx >= list.length ||
    fromIdx === toIdx
  ) {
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
  const rowH = dragRowHeight.value || 44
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
  dragRowHeight.value = rowRect.height || 44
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
  <aside class="relative flex h-full min-h-0 w-full flex-1 flex-col overflow-hidden bg-background text-foreground select-none">
    <!-- Compact (< 840px) Top Bar -->
    <header
      class="flex md:hidden shrink-0 items-center justify-between px-2 pt-[calc(0.375rem+var(--safe-area-top))] pb-1"
      @click="scrollToTop"
    >
      <Button
        :variant="settingsOpen ? 'secondary' : 'ghost'"
        size="icon-sm"
        title="设置"
        aria-label="设置"
        @click.stop="emit('toggleSettings')"
      >
        <LuSettings class="size-4.5" />
      </Button>

      <Button
        v-if="client.activeAccount?.kind !== 'fever'"
        variant="ghost"
        size="icon-sm"
        title="添加订阅"
        aria-label="添加订阅"
        @click.stop="emit('openSubscribe')"
      >
        <LuPlus class="size-4.5" />
      </Button>
    </header>

    <!-- Expanded (>= 840px) Header -->
    <header
      class="hidden md:flex shrink-0 items-center justify-between gap-2 border-b border-border px-3.5 pt-[calc(0.5rem+var(--safe-area-top))] pb-2.5"
    >
      <button
        type="button"
        class="min-w-0 text-left transition-opacity hover:opacity-80 cursor-pointer"
        @click="emit('openAccounts')"
      >
        <div class="truncate text-sm font-semibold text-foreground">{{ bannerMeta.title }}</div>
        <div class="truncate text-xs text-muted-foreground">
          {{ client.activeAccount?.name || 'XRSS' }}
        </div>
      </button>

      <Button
        variant="ghost"
        size="icon-sm"
        title="刷新订阅"
        aria-label="刷新订阅"
        :disabled="refreshing"
        @click="emit('refresh')"
      >
        <LuRefreshCw class="size-4" :class="refreshing || syncing ? 'animate-spin' : ''" />
      </Button>
    </header>

    <!-- Pull-to-Refresh Scroll Body -->
    <div class="relative flex-1 min-h-0 overflow-hidden">
      <PullRefreshIndicator
        :pull-distance="ptr.pullDistance.value"
        :progress="ptr.progress.value"
        :ready="ptr.readyToRelease.value"
        :refreshing="refreshing"
      />

      <div
        ref="scrollRef"
        class="h-full overflow-y-auto px-3.5 md:px-3 pb-[max(1.5rem,var(--safe-area-bottom))] overscroll-y-contain"
        :class="draggingCatId ? 'overflow-y-hidden' : ''"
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
        <div class="flex flex-col gap-3 pt-2 md:pt-3">
          <!-- Compact Account Display Heading -->
          <button
            type="button"
            class="md:hidden w-fit text-left px-1 pt-1 transition-opacity hover:opacity-80 cursor-pointer"
            @click="emit('openAccounts')"
          >
            <h1 class="text-2xl font-bold tracking-tight text-foreground truncate">
              {{ client.activeAccount?.name || 'Local' }}
            </h1>
          </button>

          <!-- Hero Scope Card -->
          <button
            type="button"
            class="hero-banner flex w-full items-center justify-between gap-3 rounded-xl border p-3.5 md:p-3 text-left transition-colors cursor-pointer"
            :class="
              !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
                ? 'border-primary/30 bg-accent text-accent-foreground'
                : 'border-border bg-card text-card-foreground hover:bg-accent/60'
            "
            @click="emit('selectScope', { categoryId: null, feedId: null })"
          >
            <div class="flex items-center gap-3 min-w-0">
              <span class="flex size-9 shrink-0 items-center justify-center rounded-lg bg-primary/12 text-primary">
                <component :is="bannerMeta.icon" class="size-4.5" />
              </span>
              <div class="min-w-0">
                <div class="hero-title-compact md:hidden text-base font-semibold leading-tight text-foreground">
                  {{ bannerMeta.title }}
                </div>
                <div class="hero-desc-compact md:hidden text-xs text-muted-foreground mt-0.5">
                  {{ bannerMeta.desc }}
                </div>
                <div class="hidden md:block text-sm font-semibold leading-tight text-foreground">
                  全部
                </div>
                <div class="hidden md:block text-xs text-muted-foreground mt-0.5">
                  {{ desktopAllDesc }}
                </div>
              </div>
            </div>
            <LuChevronRight class="size-4 shrink-0 text-muted-foreground" />
          </button>

          <!-- Groups Header -->
          <div v-if="orderedCategories.length" class="flex items-center justify-between px-1 pt-1">
            <span class="text-xs font-semibold uppercase tracking-wider text-muted-foreground">
              订阅源
            </span>
            <div class="flex items-center gap-1">
              <Button
                v-if="sortingGroups"
                size="sm"
                class="h-7 px-2.5 text-xs"
                @click="toggleSortingGroups"
              >
                <LuCheck class="size-3.5" />
                完成
              </Button>
              <template v-else>
                <Button
                  v-if="orderedCategories.length > 1"
                  variant="ghost"
                  size="icon-xs"
                  title="排序分组"
                  aria-label="排序分组"
                  @click="toggleSortingGroups"
                >
                  <LuArrowUpDown class="size-3.5 text-muted-foreground" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
                  :aria-label="allGroupsCollapsed ? '全部展开' : '全部折叠'"
                  @click="toggleAllGroups"
                >
                  <LuChevronsUpDown v-if="allGroupsCollapsed" class="size-3.5 text-muted-foreground" />
                  <LuChevronsDownUp v-else class="size-3.5 text-muted-foreground" />
                </Button>
              </template>
            </div>
          </div>

          <!-- Sortable Group List (1:1 Clamped Floating Drag Preview) -->
          <div
            v-if="sortingGroups && orderedCategories.length"
            ref="sortListRef"
            class="relative rounded-xl border border-border bg-card overflow-hidden"
          >
            <div
              v-for="(cat, catIdx) in orderedCategories"
              :key="cat.id"
              class="flex h-11 items-center justify-between gap-2 border-b border-border/60 px-3 last:border-b-0 touch-none"
              :class="[
                draggingCatId ? 'transition-transform duration-150' : '',
                draggingCatId === cat.id ? 'opacity-25' : '',
                orderedCategories.length > 1 ? 'cursor-grab' : '',
              ]"
              :style="
                draggingCatId && draggingCatId !== cat.id
                  ? { transform: `translateY(${sortRowShiftY(catIdx)}px)` }
                  : undefined
              "
              @pointerdown="onSortRowPointerDown(cat.id, catIdx, $event)"
              @touchmove.prevent
              @contextmenu.prevent
            >
              <div class="flex items-center gap-2 min-w-0">
                <LuGripVertical class="size-4 shrink-0 text-muted-foreground" aria-hidden="true" />
                <span class="truncate text-sm font-medium text-foreground">{{ cat.title }}</span>
              </div>

              <div data-sort-actions class="flex items-center gap-0.5 shrink-0">
                <Button
                  variant="ghost"
                  size="icon-xs"
                  title="上移"
                  aria-label="上移"
                  :disabled="catIdx === 0"
                  @click.stop="moveCategory(catIdx, catIdx - 1)"
                >
                  <LuArrowUp class="size-3.5" />
                </Button>
                <Button
                  variant="ghost"
                  size="icon-xs"
                  title="下移"
                  aria-label="下移"
                  :disabled="catIdx === orderedCategories.length - 1"
                  @click.stop="moveCategory(catIdx, catIdx + 1)"
                >
                  <LuArrowDown class="size-3.5" />
                </Button>
              </div>
            </div>

            <!-- 1:1 Clamped Floating Drag Row -->
            <div
              v-if="draggingCat"
              class="pointer-events-none absolute inset-x-0 top-0 z-20 flex items-center justify-between gap-2 rounded-lg border border-primary/40 bg-popover px-3 shadow-md"
              :style="{
                height: `${dragRowHeight}px`,
                transform: `translateY(${dragFloatingY}px)`,
              }"
            >
              <div class="flex items-center gap-2 min-w-0">
                <LuGripVertical class="size-4 shrink-0 text-primary" aria-hidden="true" />
                <span class="truncate text-sm font-semibold text-foreground">
                  {{ draggingCat.title }}
                </span>
              </div>
              <div class="flex items-center gap-0.5 opacity-40">
                <span class="inline-flex size-7 items-center justify-center">
                  <LuArrowUp class="size-3.5" />
                </span>
                <span class="inline-flex size-7 items-center justify-center">
                  <LuArrowDown class="size-3.5" />
                </span>
              </div>
            </div>
          </div>

          <!-- Group Cards with Feeds -->
          <template v-else>
            <EmptyState
              v-if="showStarredFiltered && visibleCategories.length === 0 && client.sidebar.feeds.length > 0"
              title="暂无星标文章"
              description="在阅读文章时点击星标，即可在此快速查看收藏内容。"
            >
              <template #icon><LuStar class="size-6" /></template>
            </EmptyState>

            <div
              v-for="cat in visibleCategories"
              :key="cat.id"
              class="rounded-xl border border-border bg-card overflow-hidden"
            >
              <div
                class="group flex items-center justify-between gap-2 px-3 py-2.5 transition-colors cursor-pointer"
                :class="
                  !settingsOpen && client.selectedCategoryId === cat.id && !client.selectedFeedId
                    ? 'bg-accent text-accent-foreground'
                    : 'hover:bg-accent/50'
                "
                @pointerdown="groupPress.onPointerDown(cat, $event)"
                @pointermove="groupPress.onPointerMove($event)"
                @pointerup="groupPress.onPointerEnd()"
                @pointercancel="groupPress.onPointerEnd()"
                @pointerleave="groupPress.onPointerEnd()"
                @contextmenu="groupPress.onContextMenu(cat, $event)"
                @click="onSelectGroup(cat)"
              >
                <span class="truncate text-sm font-semibold text-foreground flex-1">
                  {{ cat.title }}
                </span>

                <div class="flex items-center gap-1 shrink-0">
                  <button
                    type="button"
                    title="编辑分组"
                    aria-label="编辑分组"
                    class="hidden md:inline-flex size-6 items-center justify-center rounded-md text-muted-foreground opacity-0 transition-opacity group-hover:opacity-100 hover:bg-accent hover:text-foreground cursor-pointer"
                    @click.stop="emit('openGroupOptions', cat)"
                  >
                    <LuMoreVertical class="size-3.5" />
                  </button>
                  <span
                    v-if="categoryCountForFilter(cat) > 0"
                    class="unread-pill inline-flex h-5 min-w-5 items-center justify-center rounded-full bg-secondary px-1.5 text-[11px] font-medium text-secondary-foreground tabular-nums"
                  >
                    {{ categoryCountForFilter(cat) }}
                  </span>
                  <button
                    v-if="feedsInCategory(cat.id).length > 0"
                    type="button"
                    class="inline-flex size-6 items-center justify-center rounded-md text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
                    :title="collapsedCats[cat.id] ? '展开' : '折叠'"
                    @click.stop="toggleCategoryCollapse(cat.id)"
                  >
                    <LuChevronDown v-if="collapsedCats[cat.id]" class="size-3.5" />
                    <LuChevronUp v-else class="size-3.5" />
                  </button>
                </div>
              </div>

              <div
                v-if="!sortingGroups && !collapsedCats[cat.id] && feedsInCategory(cat.id).length"
                class="flex flex-col gap-0.5 border-t border-border/60 p-1.5"
              >
                <div
                  v-for="feed in feedsInCategory(cat.id)"
                  :key="feed.id"
                  role="button"
                  tabindex="0"
                  class="group/feed flex w-full items-center gap-2.5 rounded-lg px-2 py-1.5 text-left transition-colors cursor-pointer"
                  :class="
                    !settingsOpen && client.selectedFeedId === feed.id
                      ? 'bg-accent text-accent-foreground font-medium'
                      : 'text-muted-foreground hover:bg-accent/50 hover:text-foreground'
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
                    class="size-5 shrink-0 rounded-sm bg-muted object-cover"
                  />
                  <span
                    v-else
                    class="flex size-5 shrink-0 items-center justify-center rounded-sm bg-primary/10 text-[11px] font-semibold text-primary"
                  >
                    {{ feedInitial(feed.title) }}
                  </span>
                  <span class="flex-1 min-w-0 truncate text-sm text-foreground">
                    {{ feed.title }}
                  </span>
                  <button
                    type="button"
                    title="编辑订阅源"
                    aria-label="编辑订阅源"
                    class="hidden md:inline-flex size-6 items-center justify-center rounded-md text-muted-foreground opacity-0 transition-opacity group-hover/feed:opacity-100 hover:bg-accent hover:text-foreground cursor-pointer"
                    @click.stop="emit('openFeedOptions', feed)"
                  >
                    <LuMoreVertical class="size-3.5" />
                  </button>
                  <span
                    v-if="feedCountForFilter(feed) > 0"
                    class="unread-pill inline-flex h-5 min-w-5 items-center justify-center rounded-full px-1.5 text-[11px] font-medium tabular-nums"
                    :class="
                      !settingsOpen && client.selectedFeedId === feed.id
                        ? 'bg-primary/15 text-primary'
                        : 'bg-secondary text-secondary-foreground'
                    "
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
            class="flex flex-col gap-2.5 pt-1"
            aria-busy="true"
          >
            <div
              v-for="n in 3"
              :key="n"
              class="flex flex-col gap-2 rounded-xl border border-border bg-card p-3.5 animate-pulse"
            >
              <div class="h-4 w-24 rounded-full bg-muted" />
              <div class="h-3 w-4/5 rounded bg-muted/80" />
              <div class="h-3 w-3/5 rounded bg-muted/60" />
            </div>
          </div>

          <EmptyState
            v-else-if="!client.loadingSidebar && client.sidebar.feeds.length === 0 && orderedCategories.length === 0"
            title="尚未添加订阅"
            description="点击右上角加号添加订阅源，或下拉刷新同步云端账户。"
          >
            <template #icon><LuRss class="size-6" /></template>
          </EmptyState>
        </div>
      </div>
    </div>
  </aside>
</template>
