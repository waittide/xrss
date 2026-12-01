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
  const sidebar = ref<ClientSidebarDto>({ total_unread: 0, categories: [], feeds: [] })
  const entries = ref<ClientEntryDto[]>([])
  const totalEntries = ref(0)
  const selectedEntry = ref<ClientEntryDto | null>(null)

  const filter = ref<FlowFilter>('unread')
  const selectedCategoryId = ref<string | null>(null)
  const selectedFeedId = ref<string | null>(null)
  const search = ref('')

  const loadingSidebar = ref(false)
  const loadingEntries = ref(false)
  const refreshing = ref(false)
  const fetchingContent = ref(false)

  const readerPrefs = ref<ReaderPrefs>(loadReaderPrefs())
  const categoryOrders = ref<Record<string, string[]>>(loadCategoryOrders())
  let nativePrefsEnabled = false
  let hydratingPrefs = false
  let entriesRequestSeq = 0
  let lastEntriesScopeKey = ''

  function currentEntriesScopeKey(): string {
    return `${activeAccountId.value}|${filter.value}|${selectedCategoryId.value ?? ''}|${selectedFeedId.value ?? ''}|${search.value.trim()}`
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

  async function init(): Promise<void> {
    accounts.value = await clientApi.listAccounts()
    if (!accounts.value.some((a) => a.id === activeAccountId.value)) {
      activeAccountId.value = accounts.value[0]?.id ?? 'local'
    }
    await Promise.all([loadSidebar(), loadEntries()])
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
    entries.value = []
    totalEntries.value = 0
    lastEntriesScopeKey = ''
    await Promise.all([loadSidebar(), loadEntries()])
  }

  async function loadSidebar(): Promise<void> {
    loadingSidebar.value = true
    try {
      sidebar.value = await clientApi.getSidebar(activeAccountId.value)
    } finally {
      loadingSidebar.value = false
    }
  }

  async function loadEntries(offset = 0, append = false): Promise<void> {
    const reqId = ++entriesRequestSeq
    const scopeKey = currentEntriesScopeKey()
    if (!append && scopeKey !== lastEntriesScopeKey) {
      entries.value = []
      totalEntries.value = 0
      lastEntriesScopeKey = scopeKey
    }
    loadingEntries.value = true
    try {
      const page = await clientApi.listEntries(activeAccountId.value, {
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
    await clientApi.setEntryStatus(activeAccountId.value, entry.id, status)
    entry.status = status
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = { ...entry, status }
    }
    void loadSidebar()
  }

  async function toggleStar(entry: ClientEntryDto): Promise<void> {
    const next = !entry.starred
    await clientApi.setEntryStar(activeAccountId.value, entry.id, next)
    entry.starred = next
    if (selectedEntry.value?.id === entry.id) {
      selectedEntry.value = { ...entry, starred: next }
    }
  }

  async function fetchFullContent(entry: ClientEntryDto): Promise<void> {
    fetchingContent.value = true
    try {
      const res = await clientApi.fetchFullContent(activeAccountId.value, entry.id, entry.url)
      entry.content = res.content
      entry.reading_time = res.reading_time
      if (selectedEntry.value?.id === entry.id) {
        selectedEntry.value = { ...entry, content: res.content, reading_time: res.reading_time }
      }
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
    refreshing,
    fetchingContent,
    readerPrefs,
    init,
    selectAccount,
    loadSidebar,
    loadEntries,
    openEntry,
    setStatus,
    toggleStar,
    fetchFullContent,
    markCurrentScopeRead,
    refreshCurrentAccount,
    reloadAccounts,
    isAccountNameTaken,
    renameAccount,
  }
})
