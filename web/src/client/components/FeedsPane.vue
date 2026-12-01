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
const sortingGroups = ref(false)
const draggingCatId = ref<string | null>(null)
const dropTargetCatId = ref<string | null>(null)
const dropPosition = ref<'before' | 'after'>('before')
let touchDragPointerId = -1
let touchDragClientY = 0
let dragMaxScrollTop = 0
let autoScrollRaf: number | null = null
const groupCardRefs = new Map<string, HTMLElement>()

function setGroupCardRef(catId: string, el: HTMLElement | null): void {
  if (el) groupCardRefs.set(catId, el)
  else groupCardRefs.delete(catId)
}

function stopAutoScroll(): void {
  if (autoScrollRaf !== null) {
    cancelAnimationFrame(autoScrollRaf)
    autoScrollRaf = null
  }
}

function cleanupTouchDragListeners(): void {
  window.removeEventListener('pointermove', onTouchDragPointerMove)
  window.removeEventListener('pointerup', onTouchDragPointerEnd)
  window.removeEventListener('pointercancel', onTouchDragPointerEnd)
  window.removeEventListener('touchmove', onTouchDragTouchMove)
}

function resetDragState(): void {
  stopAutoScroll()
  cleanupTouchDragListeners()
  draggingCatId.value = null
  dropTargetCatId.value = null
  dropPosition.value = 'before'
  touchDragPointerId = -1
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

const allGroupsCollapsed = computed(
  () =>
    orderedCategories.value.length > 0 &&
    orderedCategories.value.every((c) => Boolean(collapsedCats.value[c.id])),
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

function applyDropOrder(fromId: string, targetId: string, pos: 'before' | 'after'): void {
  if (fromId === targetId) return
  const current = orderedCategories.value.map((c) => c.id)
  const fromIdx = current.indexOf(fromId)
  if (fromIdx < 0) return
  const next = [...current]
  const [moved] = next.splice(fromIdx, 1)
  if (!moved) return
  let targetIdx = next.indexOf(targetId)
  if (targetIdx < 0) return
  if (pos === 'after') targetIdx += 1
  next.splice(targetIdx, 0, moved)
  if (next.every((id, idx) => id === current[idx])) return
  client.setCategoryOrder(next, true)
}

// Desktop HTML5 Drag & Drop (aligned with xmedia OnlineSourceCard)
function onCategoryDragStart(catId: string, ev: DragEvent): void {
  if (!sortingGroups.value || orderedCategories.value.length <= 1) {
    ev.preventDefault()
    return
  }
  draggingCatId.value = catId
  dropTargetCatId.value = null
  if (ev.dataTransfer) {
    ev.dataTransfer.effectAllowed = 'move'
    ev.dataTransfer.setData('text/plain', catId)
  }
}

function onCategoryDragOver(catId: string, ev: DragEvent): void {
  if (!sortingGroups.value || !draggingCatId.value || draggingCatId.value === catId) return
  ev.preventDefault()
  if (ev.dataTransfer) ev.dataTransfer.dropEffect = 'move'
  const el = ev.currentTarget as HTMLElement | null
  if (el) {
    const rect = el.getBoundingClientRect()
    dropPosition.value = ev.clientY < rect.top + rect.height / 2 ? 'before' : 'after'
  }
  dropTargetCatId.value = catId
}

function onCategoryDragLeave(catId: string, ev: DragEvent): void {
  const el = ev.currentTarget as HTMLElement | null
  if (el && ev.relatedTarget instanceof Node && el.contains(ev.relatedTarget)) return
  if (dropTargetCatId.value === catId) dropTargetCatId.value = null
}

function onCategoryDrop(targetCatId: string, ev: DragEvent): void {
  ev.preventDefault()
  const fromId = draggingCatId.value || ev.dataTransfer?.getData('text/plain') || null
  const pos = dropPosition.value
  resetDragState()
  if (!fromId || !sortingGroups.value) return
  applyDropOrder(fromId, targetCatId, pos)
}

// Touch / Pen fallback using the same insertion-indicator model (no floating translateY)
function updateTouchDropTarget(clientY: number): void {
  const fromId = draggingCatId.value
  if (!fromId) return
  const cats = orderedCategories.value
  let bestId: string | null = null
  let bestPos: 'before' | 'after' = 'before'
  let minDist = Number.POSITIVE_INFINITY

  for (const cat of cats) {
    const el = groupCardRefs.get(cat.id)
    if (!el) continue
    const rect = el.getBoundingClientRect()
    const mid = rect.top + rect.height / 2
    if (clientY >= rect.top - 8 && clientY <= rect.bottom + 8) {
      bestId = cat.id
      bestPos = clientY < mid ? 'before' : 'after'
      minDist = 0
      break
    }
    const dist = Math.abs(clientY - mid)
    if (dist < minDist) {
      minDist = dist
      bestId = cat.id
      bestPos = clientY < mid ? 'before' : 'after'
    }
  }

  if (!bestId || bestId === fromId) {
    dropTargetCatId.value = null
    return
  }
  dropTargetCatId.value = bestId
  dropPosition.value = bestPos
}

function stepTouchAutoScroll(): void {
  if (!draggingCatId.value || touchDragPointerId === -1) {
    autoScrollRaf = null
    return
  }
  const container = scrollRef.value
  if (container) {
    const rect = container.getBoundingClientRect()
    const edge = 64
    let speed = 0
    if (touchDragClientY < rect.top + edge && container.scrollTop > 0) {
      const ratio = Math.min(1, Math.max(0, (rect.top + edge - touchDragClientY) / edge))
      speed = -Math.ceil(3 + ratio * 11)
    } else if (
      touchDragClientY > rect.bottom - edge &&
      container.scrollTop < dragMaxScrollTop
    ) {
      const ratio = Math.min(1, Math.max(0, (touchDragClientY - (rect.bottom - edge)) / edge))
      speed = Math.ceil(3 + ratio * 11)
    }
    if (speed !== 0) {
      const target = Math.max(0, Math.min(dragMaxScrollTop, container.scrollTop + speed))
      if (target !== container.scrollTop) {
        container.scrollTop = target
        updateTouchDropTarget(touchDragClientY)
      }
    }
  }
  autoScrollRaf = requestAnimationFrame(stepTouchAutoScroll)
}

function onTouchDragTouchMove(e: TouchEvent): void {
  if (touchDragPointerId !== -1) {
    e.preventDefault()
  }
}

function onTouchDragPointerMove(e: PointerEvent): void {
  if (e.pointerId !== touchDragPointerId) return
  e.preventDefault()
  touchDragClientY = e.clientY
  updateTouchDropTarget(e.clientY)
}

function onTouchDragPointerEnd(e: PointerEvent): void {
  if (e.pointerId !== touchDragPointerId) return
  const fromId = draggingCatId.value
  const targetId = dropTargetCatId.value
  const pos = dropPosition.value
  resetDragState()
  if (fromId && targetId) {
    applyDropOrder(fromId, targetId, pos)
  }
}

function onDragHandlePointerDown(catId: string, e: PointerEvent): void {
  if (!sortingGroups.value || orderedCategories.value.length <= 1) return
  // Mouse uses native HTML5 draggable on the card (identical to xmedia).
  if (e.pointerType === 'mouse') return
  e.preventDefault()
  e.stopPropagation()
  resetDragState()
  const container = scrollRef.value
  dragMaxScrollTop = container
    ? Math.max(0, container.scrollHeight - container.clientHeight)
    : 0
  draggingCatId.value = catId
  touchDragPointerId = e.pointerId
  touchDragClientY = e.clientY
  window.addEventListener('pointermove', onTouchDragPointerMove, { passive: false })
  window.addEventListener('pointerup', onTouchDragPointerEnd)
  window.addEventListener('pointercancel', onTouchDragPointerEnd)
  window.addEventListener('touchmove', onTouchDragTouchMove, { passive: false })
  autoScrollRaf = requestAnimationFrame(stepTouchAutoScroll)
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
  <aside
    class="relative flex-1 min-h-0 md:flex-none flex-col w-full md:w-84 lg:w-96 shrink-0 bg-surface border-r border-outline-variant/25 overflow-hidden select-none"
  >
    <!-- Mobile / Tablet Portrait ReadYou TopAppBar (Left: Settings, Right: Add Subscription, Tap bar: Scroll to Top) -->
    <header
      class="flex md:hidden items-center justify-between min-h-12 px-2 pt-[calc(0.375rem+var(--safe-area-top))] pb-0 bg-surface shrink-0"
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

    <!-- Desktop / Tablet Landscape compact toolbar (Account/Filter heading + Refresh) -->
    <header
      class="hidden md:flex items-center justify-between gap-2 min-h-14 px-4 pt-[calc(0.5rem+var(--safe-area-top))] pb-1 shrink-0"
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
        class="h-full overflow-y-auto px-4 pt-0 md:pt-1 pb-[max(1.5rem,var(--safe-area-bottom))] overscroll-y-contain"
        :class="draggingCatId ? 'touch-none' : ''"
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
        <div class="flex flex-col gap-3.5">
        <!-- Compact ReadYou DisplayText (Account Name -> Tap to switch / rename account) -->
        <button
          type="button"
          class="md:hidden w-full text-left px-2 pt-1 pb-1 cursor-pointer active:opacity-70 transition-opacity"
          @click="emit('openAccounts')"
        >
          <h1 class="text-display-small font-normal text-on-surface truncate leading-tight">
            {{ client.activeAccount?.name || 'Local' }}
          </h1>
        </button>

        <!-- Expressive MD3 Hero Banner (Vibrant primary on compact; calm tonal card on expanded split-pane) -->
        <button
          type="button"
          class="w-full flex items-center justify-between gap-3 px-5 py-5 md:px-4 md:py-3.5 rounded-corner-xl-increased md:rounded-corner-xl transition-all duration-150 active:scale-[0.985] cursor-pointer text-left md:border"
          :class="
            !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
              ? 'bg-primary-container text-on-primary-container shadow-elevation-1 md:shadow-none md:bg-secondary-container/75 md:text-on-secondary-container md:border-transparent'
              : 'bg-primary-container text-on-primary-container md:bg-surface-container-low md:text-on-surface md:border-outline-variant/20 md:hover:bg-surface-container'
          "
          @click="emit('selectScope', { categoryId: null, feedId: null })"
        >
          <div class="flex items-center gap-4 md:gap-3 min-w-0">
            <span
              class="size-10 md:size-9 rounded-corner-md flex items-center justify-center shrink-0"
              :class="
                !settingsOpen && !client.selectedCategoryId && !client.selectedFeedId
                  ? 'bg-primary/15 text-on-primary-container md:bg-primary/15 md:text-primary'
                  : 'bg-primary/15 text-on-primary-container md:bg-surface-container-high md:text-on-surface-variant'
              "
            >
              <component :is="bannerMeta.icon" class="size-5 md:size-4.5" />
            </span>
            <div class="min-w-0">
              <div class="md:hidden text-title-large font-normal leading-tight">
                {{ bannerMeta.title }}
              </div>
              <div class="md:hidden text-body-medium opacity-80 mt-0.5 truncate">
                {{ bannerMeta.desc }}
              </div>
              <div class="hidden md:block text-title-small font-semibold leading-tight">
                全部
              </div>
              <div class="hidden md:block text-body-small opacity-75 mt-0.5 truncate">
                {{ desktopAllDesc }}
              </div>
            </div>
          </div>
          <LuChevronRight class="size-5 md:size-4 opacity-70 shrink-0" />
        </button>

        <!-- Groups Section Header -->
        <div
          v-if="orderedCategories.length"
          class="flex items-center justify-between h-10 px-2.5 mt-2 md:mt-1"
        >
          <span class="text-label-large text-primary font-medium tracking-wide">订阅源</span>
          <div class="flex items-center gap-1">
            <button
              v-if="sortingGroups"
              type="button"
              class="inline-flex items-center gap-1 h-8 px-3 rounded-corner-full bg-primary text-on-primary text-label-medium font-medium cursor-pointer hover:brightness-95 transition"
              @click="toggleSortingGroups"
            >
              <LuCheck class="size-3.5" />
              <span>完成</span>
            </button>
            <template v-else>
              <MdIconButton
                v-if="orderedCategories.length > 1"
                title="排序分组"
                @click="toggleSortingGroups"
              >
                <LuArrowUpDown class="size-4 text-primary" />
              </MdIconButton>
              <MdIconButton
                :title="allGroupsCollapsed ? '全部展开' : '全部折叠'"
                @click="toggleAllGroups"
              >
                <LuChevronsUpDown v-if="allGroupsCollapsed" class="size-4.5 text-primary" />
                <LuChevronsDownUp v-else class="size-4.5 text-primary" />
              </MdIconButton>
            </template>
          </div>
        </div>

        <!-- MD3 Group Cards (ReadYou GroupWithFeedsContainer) -->
        <div
          v-for="(cat, catIdx) in orderedCategories"
          :key="cat.id"
          :ref="(el) => setGroupCardRef(cat.id, el as HTMLElement | null)"
          :draggable="sortingGroups && orderedCategories.length > 1"
          class="relative"
          @dragstart="onCategoryDragStart(cat.id, $event)"
          @dragover="onCategoryDragOver(cat.id, $event)"
          @dragleave="onCategoryDragLeave(cat.id, $event)"
          @drop="onCategoryDrop(cat.id, $event)"
          @dragend="resetDragState"
        >
          <!-- MD3 Insertion Drop Indicator (aligned with xmedia OnlineSourceCard) -->
          <div
            v-if="sortingGroups && dropTargetCatId === cat.id && dropPosition === 'before'"
            class="pointer-events-none absolute -top-2 right-3 left-3 z-10 h-0.5 rounded-corner-full bg-primary"
          />
          <div
            v-if="sortingGroups && dropTargetCatId === cat.id && dropPosition === 'after'"
            class="pointer-events-none absolute right-3 -bottom-2 left-3 z-10 h-0.5 rounded-corner-full bg-primary"
          />

          <div
            class="rounded-corner-xl-increased md:rounded-corner-xl bg-surface-container-low overflow-hidden border transition-opacity duration-150"
            :class="[
              draggingCatId === cat.id
                ? 'opacity-40 bg-surface-container-high border-primary/40'
                : 'border-outline-variant/20',
              sortingGroups && orderedCategories.length > 1 ? 'cursor-grab active:cursor-grabbing' : '',
            ]"
          >
          <!-- Group Header Row -->
          <div
            class="group/cat flex items-center justify-between gap-2 pl-5 pr-3.5 md:pl-4 md:pr-2.5 py-4 md:py-3.5 transition-colors"
            :class="[
              sortingGroups ? 'pl-3! md:pl-3!' : 'cursor-pointer',
              !sortingGroups && !settingsOpen && client.selectedCategoryId === cat.id && !client.selectedFeedId
                ? 'bg-secondary-container/80 text-on-secondary-container'
                : 'text-on-surface hover:bg-on-surface/5',
            ]"
            @pointerdown="!sortingGroups && groupPress.onPointerDown(cat, $event)"
            @pointermove="!sortingGroups && groupPress.onPointerMove($event)"
            @pointerup="!sortingGroups && groupPress.onPointerEnd()"
            @pointercancel="!sortingGroups && groupPress.onPointerEnd()"
            @pointerleave="!sortingGroups && groupPress.onPointerEnd()"
            @contextmenu="!sortingGroups && groupPress.onContextMenu(cat, $event)"
            @click="onSelectGroup(cat)"
          >
            <button
              v-if="sortingGroups"
              type="button"
              title="拖动调整分组顺序"
              class="size-7 rounded-corner-full inline-flex items-center justify-center text-on-surface-variant hover:bg-on-surface/8 cursor-grab active:cursor-grabbing touch-none select-none shrink-0"
              @pointerdown="onDragHandlePointerDown(cat.id, $event)"
              @touchmove.prevent
              @contextmenu.prevent
            >
              <LuGripVertical class="size-4.5" />
            </button>
            <span class="text-title-medium md:text-title-small font-medium md:font-semibold truncate flex-1">
              {{ cat.title }}
            </span>
            <div v-if="sortingGroups" class="flex items-center gap-1 shrink-0" @mousedown.stop>
              <button
                type="button"
                title="上移"
                :disabled="catIdx === 0"
                class="size-7 rounded-corner-full inline-flex items-center justify-center text-on-surface-variant hover:bg-on-surface/10 disabled:opacity-35 disabled:pointer-events-none transition cursor-pointer"
                @click.stop="moveCategory(catIdx, catIdx - 1)"
              >
                <LuArrowUp class="size-4" />
              </button>
              <button
                type="button"
                title="下移"
                :disabled="catIdx === orderedCategories.length - 1"
                class="size-7 rounded-corner-full inline-flex items-center justify-center text-on-surface-variant hover:bg-on-surface/10 disabled:opacity-35 disabled:pointer-events-none transition cursor-pointer"
                @click.stop="moveCategory(catIdx, catIdx + 1)"
              >
                <LuArrowDown class="size-4" />
              </button>
            </div>
            <div v-else class="flex items-center gap-1.5 shrink-0">
              <button
                type="button"
                title="管理分组"
                class="hidden md:inline-flex size-7 rounded-corner-full items-center justify-center text-on-surface-variant opacity-0 group-hover/cat:opacity-100 hover:bg-on-surface/10 transition cursor-pointer"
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
                v-if="feedsInCategory(cat.id).length > 0"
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
            v-if="!sortingGroups && !collapsedCats[cat.id] && feedsInCategory(cat.id).length"
            class="px-2.5 md:px-2 pb-3 md:pb-2.5 flex flex-col gap-0.5"
          >
            <div
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              role="button"
              tabindex="0"
              class="group/feed w-full flex items-center gap-3 md:gap-2.5 pl-3 pr-2 py-2.5 rounded-corner-lg text-left transition-all duration-150 active:scale-[0.985] cursor-pointer"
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
                class="hidden md:inline-flex size-7 rounded-corner-full items-center justify-center text-on-surface-variant opacity-0 group-hover/feed:opacity-100 hover:bg-on-surface/10 transition cursor-pointer shrink-0"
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
        </div>

        <div
          v-if="client.loadingSidebar && client.sidebar.feeds.length === 0 && orderedCategories.length === 0"
          class="flex flex-col gap-3 pt-1"
          aria-busy="true"
        >
          <div
            v-for="n in 3"
            :key="n"
            class="rounded-corner-xl bg-surface-container-low border border-outline-variant/20 p-4 animate-pulse flex flex-col gap-2.5"
          >
            <div class="h-4 w-28 rounded-corner-full bg-surface-container-high" />
            <div class="h-3.5 w-4/5 rounded-corner-sm bg-surface-container-high/75" />
            <div class="h-3.5 w-3/5 rounded-corner-sm bg-surface-container-high/60" />
          </div>
        </div>

        <MdEmptyState
          v-else-if="!client.loadingSidebar && client.sidebar.feeds.length === 0 && orderedCategories.length === 0"
          title="尚未添加订阅"
          description="点击右上角加号添加订阅源，或下拉刷新同步云端账户。"
          class="py-10"
        >
          <template #icon><LuRss class="size-6" /></template>
        </MdEmptyState>
        </div>
      </div>
    </div>
  </aside>
</template>
