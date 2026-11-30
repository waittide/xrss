import { computed, ref, watch } from 'vue'
import { defineStore } from 'pinia'
import {
  clientApi,
  type ClientEntryDto,
  type ClientSidebarDto,
  type PublicAccountDto,
} from '../api'

export type FlowFilter = 'starred' | 'unread' | 'all'
export type ReaderFontFamily = 'sans' | 'serif' | 'mono'
export type ReaderWidth = 'narrow' | 'normal' | 'wide'

export interface ReaderPrefs {
  fontFamily: ReaderFontFamily
  fontSize: number
  lineHeight: number
  maxWidth: ReaderWidth
  bionicReading: boolean
  showThumbnails: boolean
  markReadOnOpen: boolean
}

const DEFAULT_READER_PREFS: ReaderPrefs = {
  fontFamily: 'sans',
  fontSize: 17,
  lineHeight: 1.8,
  maxWidth: 'normal',
  bionicReading: false,
  showThumbnails: true,
  markReadOnOpen: true,
}

const PREFS_KEY = 'xrss.reader_prefs'
const ACTIVE_ACC_KEY = 'xrss.active_account'

function loadReaderPrefs(): ReaderPrefs {
  try {
    const raw = JSON.parse(localStorage.getItem(PREFS_KEY) || '{}') as Partial<ReaderPrefs>
    return { ...DEFAULT_READER_PREFS, ...raw }
  } catch {
    return { ...DEFAULT_READER_PREFS }
  }
}

export const useClientStore = defineStore('xrss-client', () => {
  const accounts = ref<PublicAccountDto[]>([])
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

  watch(
    readerPrefs,
    (val) => {
      try {
        localStorage.setItem(PREFS_KEY, JSON.stringify(val))
      } catch {
        // ignore
      }
    },
    { deep: true },
  )

  const activeAccount = computed(
    () => accounts.value.find((a) => a.id === activeAccountId.value) ?? accounts.value[0] ?? null,
  )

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
    selectedCategoryId.value = null
    selectedFeedId.value = null
    selectedEntry.value = null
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
    loadingEntries.value = true
    try {
      const page = await clientApi.listEntries(activeAccountId.value, {
        status: filter.value === 'unread' ? 'unread' : undefined,
        starred: filter.value === 'starred' ? true : undefined,
        feed_id: selectedFeedId.value ?? undefined,
        category_id: selectedCategoryId.value ?? undefined,
        search: search.value.trim() || undefined,
        limit: 50,
        offset,
      })
      totalEntries.value = page.total
      if (append) {
        entries.value = [...entries.value, ...page.entries]
      } else {
        entries.value = page.entries
      }
    } finally {
      loadingEntries.value = false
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

  return {
    accounts,
    activeAccountId,
    activeAccount,
    sidebar,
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
  }
})
