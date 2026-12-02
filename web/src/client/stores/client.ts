import { computed, ref, watch } from 'vue'
import { defineStore } from 'pinia'
import {
  activateSystemFontStyle,
  clientSystemFonts,
  findClientSystemFont,
  resolveSystemFontStack,
  setClientCustomFonts,
  setClientSystemFonts,
  systemFontFamilyName,
  uploadedFontFamilyName,
  uploadedFonts,
} from '@/theme/customFonts'
import type { CustomFontDto } from '@/types/api'
import {
  clientApi,
  type CachedEntryPageDto,
  type ClientAccountCacheDto,
  type ClientBootstrapDto,
  type ClientEntryDto,
  type ClientSidebarDto,
  type PublicAccountDto,
} from '../api'

export type FlowFilter = 'starred' | 'unread' | 'read' | 'all'
export type ReaderFontFamily = string
export type ReaderWidth = 'narrow' | 'normal' | 'wide'

export function resolveReaderFontFamily(fontFamily: string, activate = true): string {
  const raw = typeof fontFamily === 'string' ? fontFamily.trim() : ''
  if (!raw || raw === 'sans') {
    return 'var(--font-sans)'
  }
  if (raw === 'serif') {
    return 'Georgia, "Noto Serif SC", "Songti SC", serif'
  }
  if (raw === 'mono') {
    return '"JetBrains Mono", ui-monospace, monospace'
  }
  if (raw.startsWith('font:')) {
    const id = raw.slice(5).trim()
    if (!id) return 'var(--font-sans)'
    return `"${uploadedFontFamilyName(id)}", var(--font-sans)`
  }
  const escaped = raw.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
  const sys = findClientSystemFont(raw)
  if (sys && activate) {
    activateSystemFontStyle(raw)
    return `"${systemFontFamilyName(sys.id)}", "${escaped}", var(--font-sans)`
  }
  return `"${escaped}", var(--font-sans)`
}

export function buildReaderFontOptions(systemFonts: string[], current?: string) {
  const presets: { value: string; label: string; badge?: string; previewFont?: string }[] = [
    { value: 'sans', label: '无衬线', badge: '默认', previewFont: resolveReaderFontFamily('sans', false) },
    { value: 'serif', label: '衬线', badge: '预设', previewFont: resolveReaderFontFamily('serif', false) },
    { value: 'mono', label: '等宽', badge: '预设', previewFont: resolveReaderFontFamily('mono', false) },
  ]
  const seen = new Set(['sans', 'serif', 'mono'])
  const custom = uploadedFonts.value.map((f) => {
    const val = `font:${f.id}`
    seen.add(val)
    return {
      value: val,
      label: f.name,
      badge: f.format.toUpperCase(),
      previewFont: resolveReaderFontFamily(val, false),
    }
  })
  const extras = systemFonts
    .filter((f) => f && !seen.has(f))
    .map((f) => {
      seen.add(f)
      return {
        value: f,
        label: f,
      }
    })
  if (current && !seen.has(current)) {
    extras.unshift({
      value: current,
      label: current,
    })
  }
  return [...presets, ...custom, ...extras]
}

export function buildUiFontOptions(systemFonts: string[], current?: string) {
  const presets: { value: string; label: string; badge?: string; previewFont?: string }[] = [
    { value: '', label: '系统默认', badge: '默认', previewFont: resolveSystemFontStack() },
    { value: 'serif', label: '衬线', badge: '预设', previewFont: resolveReaderFontFamily('serif', false) },
    { value: 'mono', label: '等宽', badge: '预设', previewFont: resolveReaderFontFamily('mono', false) },
  ]
  const seen = new Set(['', 'serif', 'mono'])
  const custom = uploadedFonts.value.map((f) => {
    const val = `font:${f.id}`
    seen.add(val)
    return {
      value: val,
      label: f.name,
      badge: f.format.toUpperCase(),
      previewFont: resolveReaderFontFamily(val, false),
    }
  })
  const extras = systemFonts
    .filter((f) => f && !seen.has(f))
    .map((f) => {
      seen.add(f)
      return {
        value: f,
        label: f,
      }
    })
  if (current && !seen.has(current)) {
    extras.unshift({
      value: current,
      label: current,
    })
  }
  return [...presets, ...custom, ...extras]
}

export interface ReaderPrefs {
  fontFamily: ReaderFontFamily
  fontSize: number
  lineHeight: number
  maxWidth: ReaderWidth
  imageBorderRadius: number
  bionicReading: boolean
  showThumbnails: boolean
  markReadOnOpen: boolean
}

const DEFAULT_READER_PREFS: ReaderPrefs = {
  fontFamily: 'sans',
  fontSize: 17,
  lineHeight: 1.8,
  maxWidth: 'normal',
  imageBorderRadius: 12,
  bionicReading: false,
  showThumbnails: true,
  markReadOnOpen: true,
}

const PREFS_KEY = 'xrss.reader_prefs'
const ACTIVE_ACC_KEY = 'xrss.active_account'
const CATEGORY_ORDERS_KEY = 'xrss.category_orders'
const SIDEBAR_CACHE_KEY = 'xrss.cache.sidebar.v1'
const ENTRIES_CACHE_KEY = 'xrss.cache.entries.v1'
const MAX_MEM_ENTRY_SCOPES = 48
const MAX_DISK_ENTRY_SCOPES = 16
const MAX_DISK_ENTRIES_PER_SCOPE = 50

interface CachedEntryPage {
  total: number
  entries: ClientEntryDto[]
  cachedAt: number
}

function emptySidebar(): ClientSidebarDto {
  return {
    total_unread: 0,
    total_read: 0,
    total_starred: 0,
    has_starred_counts: false,
    categories: [],
    feeds: [],
  }
}

function loadSidebarCacheMap(): Map<string, ClientSidebarDto> {
  const map = new Map<string, ClientSidebarDto>()
  try {
    const raw = JSON.parse(localStorage.getItem(SIDEBAR_CACHE_KEY) || '{}') as Record<
      string,
      ClientSidebarDto
    >
    for (const [k, v] of Object.entries(raw)) {
      if (v && Array.isArray(v.categories) && Array.isArray(v.feeds)) {
        map.set(k, v)
      }
    }
  } catch {
    // ignore storage errors
  }
  return map
}

function saveSidebarCacheMap(map: Map<string, ClientSidebarDto>): void {
  try {
    const obj: Record<string, ClientSidebarDto> = {}
    const keys = Array.from(map.keys()).slice(-8)
    for (const k of keys) {
      const val = map.get(k)
      if (val) obj[k] = val
    }
    localStorage.setItem(SIDEBAR_CACHE_KEY, JSON.stringify(obj))
  } catch {
    // ignore quota errors
  }
}

function loadEntriesCacheMap(): Map<string, CachedEntryPage> {
  const map = new Map<string, CachedEntryPage>()
  try {
    const raw = JSON.parse(localStorage.getItem(ENTRIES_CACHE_KEY) || '{}') as Record<
      string,
      CachedEntryPage
    >
    for (const [k, v] of Object.entries(raw)) {
      if (v && Array.isArray(v.entries) && typeof v.total === 'number') {
        map.set(k, v)
      }
    }
  } catch {
    // ignore storage errors
  }
  return map
}

function saveEntriesCacheMap(map: Map<string, CachedEntryPage>): void {
  try {
    // Persist only non-search scopes, newest first, capping entries per scope to stay within quota.
    const persistable = Array.from(map.entries())
      .filter(([key]) => key.endsWith('|'))
      .sort((a, b) => b[1].cachedAt - a[1].cachedAt)
      .slice(0, MAX_DISK_ENTRY_SCOPES)

    let limit = persistable.length
    while (limit > 0) {
      const obj: Record<string, CachedEntryPage> = {}
      for (let i = 0; i < limit; i++) {
        const [k, page] = persistable[i]!
        obj[k] = {
          total: page.total,
          cachedAt: page.cachedAt,
          entries: page.entries.slice(0, MAX_DISK_ENTRIES_PER_SCOPE),
        }
      }
      try {
        localStorage.setItem(ENTRIES_CACHE_KEY, JSON.stringify(obj))
        return
      } catch {
        // Quota exceeded: trim oldest scopes and retry
        limit = Math.floor(limit / 2)
      }
    }
  } catch {
    // ignore storage errors
  }
}

type CategoryOrderSyncFn = (order: string[]) => Promise<void> | void
let categoryOrderSyncFn: CategoryOrderSyncFn | null = null

export function registerCategoryOrderSync(fn: CategoryOrderSyncFn | null): void {
  categoryOrderSyncFn = fn
}

function loadCategoryOrders(): Record<string, string[]> {
  try {
    const raw = JSON.parse(localStorage.getItem(CATEGORY_ORDERS_KEY) || '{}') as Record<
      string,
      unknown
    >
    const out: Record<string, string[]> = {}
    for (const [k, v] of Object.entries(raw)) {
      if (Array.isArray(v)) {
        out[k] = v.filter((x): x is string => typeof x === 'string' && x.trim().length > 0)
      }
    }
    return out
  } catch {
    return {}
  }
}

function saveCategoryOrders(orders: Record<string, string[]>): void {
  try {
    localStorage.setItem(CATEGORY_ORDERS_KEY, JSON.stringify(orders))
  } catch {
    // ignore
  }
}

function loadReaderPrefs(): ReaderPrefs {
  try {
    const raw = JSON.parse(localStorage.getItem(PREFS_KEY) || '{}') as Partial<ReaderPrefs>
    const merged = { ...DEFAULT_READER_PREFS, ...raw }
    const radius = Number(merged.imageBorderRadius)
    merged.imageBorderRadius = Number.isFinite(radius)
      ? Math.max(0, Math.min(32, Math.round(radius)))
      : DEFAULT_READER_PREFS.imageBorderRadius
    return merged
  } catch {
    return { ...DEFAULT_READER_PREFS }
  }
}

export const useClientStore = defineStore('xrss-client', () => {
  const accounts = ref<PublicAccountDto[]>([])
  const systemFonts = ref<string[]>([])
  const activeAccountId = ref<string>(
    (() => {
      try {
        return localStorage.getItem(ACTIVE_ACC_KEY) || 'local'
      } catch {
        return 'local'
      }
    })(),
  )
  const sidebarCache = loadSidebarCacheMap()
  const entriesCache = loadEntriesCacheMap()

  const initialSidebar = sidebarCache.get(activeAccountId.value) ?? emptySidebar()
  const initialScopeKey = `${activeAccountId.value}|unread|||`
  const initialEntryPage = entriesCache.get(initialScopeKey)
  const sidebar = ref<ClientSidebarDto>(initialSidebar)
  const entries = ref<ClientEntryDto[]>(initialEntryPage?.entries ?? [])
  const totalEntries = ref(initialEntryPage?.total ?? 0)
  const selectedEntry = ref<ClientEntryDto | null>(null)

  const filter = ref<FlowFilter>('unread')
  const selectedCategoryId = ref<string | null>(null)
  const selectedFeedId = ref<string | null>(null)
  const search = ref('')

  const loadingSidebar = ref(false)
  const loadingEntries = ref(false)
  const syncing = ref(false)
  const refreshing = ref(false)
  const fetchingContent = ref(false)

  const readerPrefs = ref<ReaderPrefs>(loadReaderPrefs())
  const categoryOrders = ref<Record<string, string[]>>(loadCategoryOrders())
  let nativePrefsEnabled = false
  let hydratingPrefs = false
  let sidebarRequestSeq = 0
  let entriesRequestSeq = 0
  let lastEntriesScopeKey = initialEntryPage ? initialScopeKey : ''

  function currentEntriesScopeKey(): string {
    return `${activeAccountId.value}|${filter.value}|${selectedCategoryId.value ?? ''}|${selectedFeedId.value ?? ''}|${search.value.trim()}`
  }

  function writeEntriesCache(scopeKey: string, total: number, list: ClientEntryDto[]): void {
    // Refresh insertion order for LRU eviction
    entriesCache.delete(scopeKey)
    entriesCache.set(scopeKey, {
      total,
      entries: list,
      cachedAt: Date.now(),
    })
    while (entriesCache.size > MAX_MEM_ENTRY_SCOPES) {
      const oldestKey = entriesCache.keys().next().value
      if (!oldestKey) break
      entriesCache.delete(oldestKey)
    }
    saveEntriesCacheMap(entriesCache)
  }

  function entryMatchesFilter(entry: ClientEntryDto, f: FlowFilter): boolean {
    if (f === 'unread') return entry.status === 'unread'
    if (f === 'read') return entry.status === 'read'
    if (f === 'starred') return entry.starred
    return entry.status !== 'removed'
  }

  function patchCachedEntry(
    accountId: string,
    entryId: string,
    updater: (e: ClientEntryDto) => ClientEntryDto,
  ): void {
    const prefix = `${accountId}|`
    let touched = false
    for (const [key, page] of entriesCache.entries()) {
      if (!key.startsWith(prefix)) continue
      const idx = page.entries.findIndex((e) => e.id === entryId)
      if (idx === -1) continue
      const updated = updater(page.entries[idx]!)
      const scopeFilter = key.split('|')[1] as FlowFilter | undefined
      if (scopeFilter && !entryMatchesFilter(updated, scopeFilter)) {
        const nextEntries = page.entries.slice()
        nextEntries.splice(idx, 1)
        page.entries = nextEntries
        page.total = Math.max(0, page.total - 1)
      } else {
        const nextEntries = page.entries.slice()
        nextEntries[idx] = updated
        page.entries = nextEntries
      }
      touched = true
    }
    if (touched) {
      saveEntriesCacheMap(entriesCache)
    }
  }

  function pruneCurrentFilterEntries(): void {
    const f = filter.value
    if (f === 'all') return
    const prevLen = entries.value.length
    const kept = entries.value.filter((e) => entryMatchesFilter(e, f))
    const removed = prevLen - kept.length
    if (removed > 0) {
      entries.value = kept
      totalEntries.value = Math.max(kept.length, totalEntries.value - removed)
      const scopeKey = currentEntriesScopeKey()
      if (lastEntriesScopeKey === scopeKey) {
        writeEntriesCache(scopeKey, totalEntries.value, kept)
      }
    }
  }

  function applyOptimisticUnreadDelta(feedId: string, categoryId: string, delta: number): void {
    if (delta === 0) return
    const cur = sidebar.value
    const nextFeeds = cur.feeds.map((f) =>
      f.id === feedId
        ? {
            ...f,
            unread_count: Math.max(0, f.unread_count + delta),
            read_count: Math.max(0, (f.read_count ?? 0) - delta),
          }
        : f,
    )
    const nextCats = cur.categories.map((c) =>
      c.id === categoryId
        ? {
            ...c,
            unread_count: Math.max(0, c.unread_count + delta),
            read_count: Math.max(0, (c.read_count ?? 0) - delta),
          }
        : c,
    )
    const nextSidebar: ClientSidebarDto = {
      ...cur,
      total_unread: Math.max(0, cur.total_unread + delta),
      total_read: Math.max(0, (cur.total_read ?? 0) - delta),
      categories: nextCats,
      feeds: nextFeeds,
    }
    sidebar.value = nextSidebar
    sidebarCache.set(activeAccountId.value, nextSidebar)
    saveSidebarCacheMap(sidebarCache)
  }

  function applyOptimisticStarDelta(feedId: string, categoryId: string, delta: number): void {
    if (delta === 0) return
    const cur = sidebar.value
    const nextFeeds = cur.feeds.map((f) =>
      f.id === feedId
        ? { ...f, starred_count: Math.max(0, (f.starred_count ?? 0) + delta) }
        : f,
    )
    const nextCats = cur.categories.map((c) =>
      c.id === categoryId
        ? { ...c, starred_count: Math.max(0, (c.starred_count ?? 0) + delta) }
        : c,
    )
    const nextSidebar: ClientSidebarDto = {
      ...cur,
      total_starred: Math.max(0, (cur.total_starred ?? 0) + delta),
      categories: nextCats,
      feeds: nextFeeds,
    }
    sidebar.value = nextSidebar
    sidebarCache.set(activeAccountId.value, nextSidebar)
    saveSidebarCacheMap(sidebarCache)
  }

  watch(
    readerPrefs,
    (val) => {
      try {
        localStorage.setItem(PREFS_KEY, JSON.stringify(val))
      } catch {
        // ignore
      }
      if (nativePrefsEnabled && !hydratingPrefs) {
        void clientApi.putPreferences({ reader_prefs: val }).catch(() => {})
      }
    },
    { deep: true },
  )

  watch(
    [() => readerPrefs.value.fontFamily, clientSystemFonts],
    () => {
      activateSystemFontStyle(readerPrefs.value.fontFamily)
    },
    { immediate: true },
  )

  function hydrateClientPreferences(prefs: Record<string, unknown>): void {
    hydratingPrefs = true
    try {
      if (typeof prefs.active_account_id === 'string' && prefs.active_account_id.trim()) {
        activeAccountId.value = prefs.active_account_id.trim()
        try {
          localStorage.setItem(ACTIVE_ACC_KEY, activeAccountId.value)
        } catch {
          // ignore
        }
      }
      if (prefs.reader_prefs && typeof prefs.reader_prefs === 'object') {
        const merged: ReaderPrefs = {
          ...DEFAULT_READER_PREFS,
          ...(prefs.reader_prefs as Partial<ReaderPrefs>),
        }
        readerPrefs.value = merged
        try {
          localStorage.setItem(PREFS_KEY, JSON.stringify(merged))
        } catch {
          // ignore
        }
      }
      if (prefs.category_orders && typeof prefs.category_orders === 'object') {
        const next: Record<string, string[]> = { ...categoryOrders.value }
        for (const [accId, list] of Object.entries(
          prefs.category_orders as Record<string, unknown>,
        )) {
          if (Array.isArray(list)) {
            next[accId] = list.filter(
              (x): x is string => typeof x === 'string' && x.trim().length > 0,
            )
          }
        }
        categoryOrders.value = next
        saveCategoryOrders(next)
      }
    } finally {
      hydratingPrefs = false
    }
  }

  function hydrateCategoryOrder(accountId: string, order: string[]): void {
    const clean = Array.from(
      new Set(order.map((id) => id.trim()).filter((id) => id.length > 0)),
    )
    const next = { ...categoryOrders.value, [accountId]: clean }
    categoryOrders.value = next
    saveCategoryOrders(next)
  }

  const orderedCategories = computed(() => {
    const cats = sidebar.value.categories
    const order = categoryOrders.value[activeAccountId.value]
    if (!order || order.length === 0) return cats
    const rank = new Map<string, number>()
    order.forEach((id, idx) => rank.set(id, idx))
    return [...cats].sort((a, b) => {
      const ra = rank.get(a.id)
      const rb = rank.get(b.id)
      if (ra !== undefined && rb !== undefined) return ra - rb
      if (ra !== undefined) return -1
      if (rb !== undefined) return 1
      return 0
    })
  })

  function setCategoryOrder(ids: string[], persist = true): void {
    const clean = Array.from(
      new Set(ids.map((id) => id.trim()).filter((id) => id.length > 0)),
    )
    const next = { ...categoryOrders.value, [activeAccountId.value]: clean }
    categoryOrders.value = next
    if (!persist) return
    saveCategoryOrders(next)
    if (nativePrefsEnabled && !hydratingPrefs) {
      void clientApi.putPreferences({ category_orders: next }).catch(() => {})
    }
    if (categoryOrderSyncFn) {
      void Promise.resolve(categoryOrderSyncFn(clean)).catch(() => {})
    }
  }

  function enableNativePrefsSync(): void {
    nativePrefsEnabled = true
  }

  const activeAccount = computed(
    () => accounts.value.find((a) => a.id === activeAccountId.value) ?? accounts.value[0] ?? null,
  )

  async function loadSystemFonts(): Promise<void> {
    try {
      const res = await clientApi.listSystemFonts()
      systemFonts.value = Array.isArray(res.fonts) ? res.fonts : []
      setClientSystemFonts(res.entries)
    } catch {
      // ignore if unavailable
    }
  }

  async function loadCustomFonts(): Promise<void> {
    try {
      const res = await clientApi.listCustomFonts()
      setClientCustomFonts(res.fonts)
    } catch {
      // ignore if unavailable
    }
  }

  async function uploadCustomFont(file: File, customName?: string): Promise<CustomFontDto> {
    const added = await clientApi.uploadCustomFont(file, customName)
    setClientCustomFonts([added, ...uploadedFonts.value.filter((f) => f.id !== added.id)])
    return added
  }

  async function deleteCustomFont(fontId: string): Promise<void> {
    await clientApi.deleteCustomFont(fontId)
    setClientCustomFonts(uploadedFonts.value.filter((f) => f.id !== fontId))
  }

  function applyAccountDiskCache(
    accountId: string,
    cachedSidebar: ClientSidebarDto | null | undefined,
    cachedEntries: Record<string, CachedEntryPageDto> | null | undefined,
  ): void {
    if (cachedSidebar) {
      sidebarCache.set(accountId, cachedSidebar)
      saveSidebarCacheMap(sidebarCache)
      if (accountId === activeAccountId.value) {
        sidebar.value = cachedSidebar
      }
    }
    if (cachedEntries && typeof cachedEntries === 'object') {
      let entriesTouched = false
      for (const [rawKey, page] of Object.entries(cachedEntries)) {
        if (!page || !Array.isArray(page.entries)) continue
        const fullKey = `${accountId}|${rawKey}|`
        entriesCache.delete(fullKey)
        entriesCache.set(fullKey, {
          total: typeof page.total === 'number' ? page.total : page.entries.length,
          entries: page.entries,
          cachedAt: typeof page.updated_at === 'number' && page.updated_at > 0 ? page.updated_at : Date.now(),
        })
        entriesTouched = true
      }
      if (entriesTouched) {
        while (entriesCache.size > MAX_MEM_ENTRY_SCOPES) {
          const oldestKey = entriesCache.keys().next().value
          if (!oldestKey) break
          entriesCache.delete(oldestKey)
        }
        saveEntriesCacheMap(entriesCache)
      }
    }
    if (accountId === activeAccountId.value) {
      const scopeKey = currentEntriesScopeKey()
      const page = entriesCache.get(scopeKey)
      if (page) {
        entries.value = page.entries
        totalEntries.value = page.total
        lastEntriesScopeKey = scopeKey
      }
    }
  }

  function hydrateFromBootstrap(boot: ClientBootstrapDto): void {
    if (Array.isArray(boot.accounts)) {
      accounts.value = boot.accounts
    }
    if (boot.active_account_id && accounts.value.some((a) => a.id === boot.active_account_id)) {
      activeAccountId.value = boot.active_account_id
      try {
        localStorage.setItem(ACTIVE_ACC_KEY, activeAccountId.value)
      } catch {
        // ignore
      }
    } else if (!accounts.value.some((a) => a.id === activeAccountId.value)) {
      activeAccountId.value = accounts.value[0]?.id ?? 'local'
    }

    const activeId = activeAccountId.value
    if (boot.cached_sidebar) {
      applyAccountDiskCache(activeId, boot.cached_sidebar, boot.cached_entries)
    } else {
      const localMemSidebar = sidebarCache.get(activeId)
      if (localMemSidebar) {
        sidebar.value = localMemSidebar
      }
      if (boot.cached_entries && Object.keys(boot.cached_entries).length > 0) {
        applyAccountDiskCache(activeId, null, boot.cached_entries)
      } else {
        const scopeKey = currentEntriesScopeKey()
        const memPage = entriesCache.get(scopeKey)
        if (memPage) {
          entries.value = memPage.entries
          totalEntries.value = memPage.total
          lastEntriesScopeKey = scopeKey
        }
      }
    }
  }

  function hydrateFromAccountCache(accountId: string, cache: ClientAccountCacheDto): void {
    applyAccountDiskCache(accountId, cache.sidebar, cache.entries)
  }

  async function syncActiveAccount(): Promise<void> {
    syncing.value = true
    try {
      const results = await Promise.allSettled([loadSidebar(), loadEntries()])
      const firstErr = results.find((r) => r.status === 'rejected') as
        | PromiseRejectedResult
        | undefined
      if (firstErr) {
        throw firstErr.reason
      }
    } finally {
      syncing.value = false
    }
  }

  async function init(): Promise<void> {
    accounts.value = await clientApi.listAccounts()
    if (!accounts.value.some((a) => a.id === activeAccountId.value)) {
      activeAccountId.value = accounts.value[0]?.id ?? 'local'
    }
    const cachedSidebar = sidebarCache.get(activeAccountId.value)
    if (cachedSidebar && sidebar.value.feeds.length === 0 && sidebar.value.categories.length === 0) {
      sidebar.value = cachedSidebar
    }
    const scopeKey = currentEntriesScopeKey()
    const cachedPage = entriesCache.get(scopeKey)
    if (cachedPage && entries.value.length === 0) {
      entries.value = cachedPage.entries
      totalEntries.value = cachedPage.total
      lastEntriesScopeKey = scopeKey
    }
    await syncActiveAccount()
  }

  async function selectAccount(id: string): Promise<void> {
    activeAccountId.value = id
    try {
      localStorage.setItem(ACTIVE_ACC_KEY, id)
    } catch {
      // ignore
    }
    if (nativePrefsEnabled) {
      void clientApi.putPreferences({ active_account_id: id }).catch(() => {})
    }
    selectedCategoryId.value = null
    selectedFeedId.value = null
    selectedEntry.value = null

    const memSidebar = sidebarCache.get(id)
    sidebar.value = memSidebar ?? emptySidebar()
    const nextScopeKey = currentEntriesScopeKey()
    const cachedPage = entriesCache.get(nextScopeKey)
    if (cachedPage) {
      entries.value = cachedPage.entries
      totalEntries.value = cachedPage.total
      lastEntriesScopeKey = nextScopeKey
    } else {
      entries.value = []
      totalEntries.value = 0
      lastEntriesScopeKey = ''
    }

    if (!memSidebar || !cachedPage) {
      try {
        const diskCache = await clientApi.getAccountCache(id)
        if (activeAccountId.value === id) {
          hydrateFromAccountCache(id, diskCache)
        }
      } catch {
        // ignore if server adapter or no disk cache
      }
    }

    await syncActiveAccount()
  }

  async function loadSidebar(): Promise<void> {
    const reqId = ++sidebarRequestSeq
    const accountId = activeAccountId.value
    if (sidebar.value.feeds.length === 0 && sidebar.value.categories.length === 0) {
      const cached = sidebarCache.get(accountId)
      if (cached) {
        sidebar.value = cached
      }
    }
    loadingSidebar.value = true
    try {
      const fresh = await clientApi.getSidebar(accountId)
      if (reqId !== sidebarRequestSeq || accountId !== activeAccountId.value) return
      sidebar.value = fresh
      sidebarCache.set(accountId, fresh)
      saveSidebarCacheMap(sidebarCache)
    } finally {
      if (reqId === sidebarRequestSeq) {
        loadingSidebar.value = false
      }
    }
  }

  async function loadEntries(offset = 0, append = false): Promise<void> {
    const reqId = ++entriesRequestSeq
    const accountId = activeAccountId.value
    const scopeKey = currentEntriesScopeKey()
    if (!append) {
      const cached = entriesCache.get(scopeKey)
      if (cached) {
        entries.value = cached.entries
        totalEntries.value = cached.total
        lastEntriesScopeKey = scopeKey
      } else if (scopeKey !== lastEntriesScopeKey) {
        entries.value = []
        totalEntries.value = 0
        lastEntriesScopeKey = scopeKey
      }
    }
    loadingEntries.value = true
    try {
      const page = await clientApi.listEntries(accountId, {
        status:
          filter.value === 'unread'
            ? 'unread'
            : filter.value === 'read'
              ? 'read'
              : undefined,
        starred: filter.value === 'starred' ? true : undefined,
        feed_id: selectedFeedId.value ?? undefined,
        category_id: selectedCategoryId.value ?? undefined,
        search: search.value.trim() || undefined,
        limit: 50,
        offset,
      })
      if (reqId !== entriesRequestSeq) return
      totalEntries.value = page.total
      if (append) {
        entries.value = [...entries.value, ...page.entries]
      } else {
        entries.value = page.entries
      }
      lastEntriesScopeKey = scopeKey
      writeEntriesCache(scopeKey, page.total, entries.value)
    } finally {
      if (reqId === entriesRequestSeq) {
        loadingEntries.value = false
      }
    }
  }

  async function openEntry(entry: ClientEntryDto): Promise<void> {
    selectedEntry.value = entry
    if (readerPrefs.value.markReadOnOpen && entry.status === 'unread') {
      await setStatus(entry, 'read')
    }
  }

  async function setStatus(entry: ClientEntryDto, status: 'read' | 'unread'): Promise<void> {
    const prevStatus = entry.status
    if (prevStatus === status) return
    const accountId = activeAccountId.value
    const delta = status === 'read' ? -1 : 1

    entry.status = status
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = { ...entry, status }
    }
    patchCachedEntry(accountId, entry.id, (item) => ({ ...item, status }))
    applyOptimisticUnreadDelta(entry.feed_id, entry.category_id, delta)

    try {
      await clientApi.setEntryStatus(accountId, entry.id, status)
      void loadSidebar()
    } catch (err) {
      entry.status = prevStatus
      if (selectedEntry.value?.id === entry.id) {
        selectedEntry.value = { ...entry, status: prevStatus }
      }
      patchCachedEntry(accountId, entry.id, (item) => ({ ...item, status: prevStatus }))
      applyOptimisticUnreadDelta(entry.feed_id, entry.category_id, -delta)
      throw err
    }
  }

  async function toggleStar(entry: ClientEntryDto): Promise<void> {
    const prev = entry.starred
    const next = !prev
    const accountId = activeAccountId.value
    const delta = next ? 1 : -1

    entry.starred = next
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = { ...entry, starred: next }
    }
    patchCachedEntry(accountId, entry.id, (item) => ({ ...item, starred: next }))
    applyOptimisticStarDelta(entry.feed_id, entry.category_id, delta)

    try {
      await clientApi.setEntryStar(accountId, entry.id, next)
      void loadSidebar()
    } catch (err) {
      entry.starred = prev
      if (selectedEntry.value?.id === entry.id) {
        selectedEntry.value = { ...entry, starred: prev }
      }
      patchCachedEntry(accountId, entry.id, (item) => ({ ...item, starred: prev }))
      applyOptimisticStarDelta(entry.feed_id, entry.category_id, -delta)
      throw err
    }
  }

  async function fetchFullContent(entry: ClientEntryDto): Promise<void> {
    fetchingContent.value = true
    const accountId = activeAccountId.value
    try {
      const res = await clientApi.fetchFullContent(accountId, entry.id, entry.url)
      entry.content = res.content
      entry.reading_time = res.reading_time
      if (selectedEntry.value?.id === entry.id) {
        selectedEntry.value = { ...entry, content: res.content, reading_time: res.reading_time }
      }
      patchCachedEntry(accountId, entry.id, (item) => ({
        ...item,
        content: res.content,
        reading_time: res.reading_time,
      }))
    } finally {
      fetchingContent.value = false
    }
  }

  async function markCurrentScopeRead(): Promise<void> {
    await clientApi.markAllRead(activeAccountId.value, {
      feed_id: selectedFeedId.value ?? undefined,
      category_id: selectedCategoryId.value ?? undefined,
    })
    for (const e of entries.value) {
      if (e.status === 'unread') e.status = 'read'
    }
    await Promise.all([loadSidebar(), loadEntries()])
  }

  async function refreshCurrentAccount(): Promise<void> {
    refreshing.value = true
    try {
      await clientApi.refreshAccount(activeAccountId.value)
      await Promise.all([loadSidebar(), loadEntries()])
    } finally {
      refreshing.value = false
    }
  }

  async function invalidateAccountCache(): Promise<void> {
    const accountId = activeAccountId.value
    const prefix = `${accountId}|`
    for (const key of Array.from(entriesCache.keys())) {
      if (key.startsWith(prefix)) {
        entriesCache.delete(key)
      }
    }
    saveEntriesCacheMap(entriesCache)
    sidebarCache.delete(accountId)
    saveSidebarCacheMap(sidebarCache)
    await loadSidebar()
  }

  async function reloadAccounts(): Promise<void> {
    accounts.value = await clientApi.listAccounts()
  }

  function isAccountNameTaken(name: string, excludeId?: string): boolean {
    const needle = name.trim().toLowerCase()
    if (!needle) return false
    return accounts.value.some(
      (a) => a.id !== excludeId && a.name.trim().toLowerCase() === needle,
    )
  }

  async function renameAccount(id: string, name: string): Promise<PublicAccountDto> {
    const updated = await clientApi.updateAccount(id, { name: name.trim() })
    accounts.value = accounts.value.map((a) => (a.id === updated.id ? updated : a))
    return updated
  }

  return {
    accounts,
    systemFonts,
    loadSystemFonts,
    loadCustomFonts,
    uploadCustomFont,
    deleteCustomFont,
    hydrateClientPreferences,
    hydrateCategoryOrder,
    setCategoryOrder,
    enableNativePrefsSync,
    activeAccountId,
    activeAccount,
    sidebar,
    orderedCategories,
    entries,
    totalEntries,
    selectedEntry,
    filter,
    selectedCategoryId,
    selectedFeedId,
    search,
    loadingSidebar,
    loadingEntries,
    syncing,
    refreshing,
    fetchingContent,
    readerPrefs,
    hydrateFromBootstrap,
    hydrateFromAccountCache,
    syncActiveAccount,
    init,
    selectAccount,
    loadSidebar,
    loadEntries,
    openEntry,
    setStatus,
    toggleStar,
    pruneCurrentFilterEntries,
    fetchFullContent,
    markCurrentScopeRead,
    refreshCurrentAccount,
    invalidateAccountCache,
    reloadAccounts,
    isAccountNameTaken,
    renameAccount,
  }
})
