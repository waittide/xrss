import { computed, ref } from 'vue'
import { defineStore } from 'pinia'
import { apiRequest } from '@/api/http'
import type {
  CategoryDto,
  DiscoveredFeedDto,
  EntryDto,
  EntryPageDto,
  EntryStatus,
  FeedDto,
  RefreshSummaryDto,
} from '@/types/api'

export const useRssStore = defineStore('rss', () => {
  const categories = ref<CategoryDto[]>([])
  const feeds = ref<FeedDto[]>([])
  const entries = ref<EntryDto[]>([])
  const totalEntries = ref(0)
  const loadingEntries = ref(false)
  const refreshing = ref(false)

  const totalUnread = computed(() =>
    feeds.value.reduce((acc, f) => acc + (f.unread_count || 0), 0),
  )

  async function loadCategoriesAndFeeds(): Promise<void> {
    const [cats, fds] = await Promise.all([
      apiRequest<CategoryDto[]>('/api/v1/categories'),
      apiRequest<FeedDto[]>('/api/v1/feeds'),
    ])
    categories.value = cats
    feeds.value = fds
  }

  async function loadEntries(params: {
    status?: EntryStatus
    starred?: boolean
    feed_id?: number
    category_id?: number
    search?: string
    limit?: number
    offset?: number
    append?: boolean
    proxy_media?: boolean
  }): Promise<void> {
    loadingEntries.value = true
    try {
      const page = await apiRequest<EntryPageDto>('/api/v1/entries', {
        query: {
          status: params.status,
          starred: params.starred,
          feed_id: params.feed_id,
          category_id: params.category_id,
          search: params.search,
          limit: params.limit ?? 50,
          offset: params.offset ?? 0,
          proxy_media: params.proxy_media ? 'true' : undefined,
        },
      })
      totalEntries.value = page.total
      if (params.append) {
        entries.value = [...entries.value, ...page.entries]
      } else {
        entries.value = page.entries
      }
    } finally {
      loadingEntries.value = false
    }
  }

  async function discover(url: string): Promise<DiscoveredFeedDto[]> {
    return apiRequest<DiscoveredFeedDto[]>('/api/v1/discover', {
      method: 'POST',
      body: { url },
    })
  }

  async function createFeed(payload: {
    feed_url: string
    category_id?: number
    title?: string
    crawler?: boolean
  }): Promise<FeedDto> {
    const feed = await apiRequest<FeedDto>('/api/v1/feeds', {
      method: 'POST',
      body: payload,
    })
    await loadCategoriesAndFeeds()
    return feed
  }

  async function updateFeed(feedId: number, payload: Record<string, unknown>): Promise<FeedDto> {
    const feed = await apiRequest<FeedDto>(`/api/v1/feeds/${feedId}`, {
      method: 'PUT',
      body: payload,
    })
    await loadCategoriesAndFeeds()
    return feed
  }

  async function deleteFeed(feedId: number): Promise<void> {
    await apiRequest<void>(`/api/v1/feeds/${feedId}`, { method: 'DELETE' })
    await loadCategoriesAndFeeds()
  }

  async function refreshAllFeeds(): Promise<RefreshSummaryDto> {
    refreshing.value = true
    try {
      const summary = await apiRequest<RefreshSummaryDto>('/api/v1/feeds/refresh', {
        method: 'PUT',
      })
      await loadCategoriesAndFeeds()
      return summary
    } finally {
      refreshing.value = false
    }
  }

  async function refreshFeed(feedId: number): Promise<{ new_entries: number }> {
    const res = await apiRequest<{ new_entries: number }>(`/api/v1/feeds/${feedId}/refresh`, {
      method: 'PUT',
    })
    await loadCategoriesAndFeeds()
    return res
  }

  async function setEntriesStatus(entryIds: number[], status: EntryStatus): Promise<void> {
    if (!entryIds.length) return
    await apiRequest('/api/v1/entries', {
      method: 'PUT',
      body: { entry_ids: entryIds, status },
    })
    for (const entry of entries.value) {
      if (entryIds.includes(entry.id)) {
        entry.status = status
      }
    }
    await loadCategoriesAndFeeds()
  }

  async function toggleStarred(entryId: number): Promise<EntryDto> {
    const updated = await apiRequest<EntryDto>(`/api/v1/entries/${entryId}/bookmark`, {
      method: 'PUT',
    })
    const idx = entries.value.findIndex((e) => e.id === entryId)
    if (idx !== -1) {
      entries.value[idx] = updated
    }
    return updated
  }

  async function fetchEntryContent(entryId: number, proxyMedia = false): Promise<EntryDto> {
    const updated = await apiRequest<EntryDto>(`/api/v1/entries/${entryId}/fetch-content`, {
      method: 'POST',
      query: { proxy_media: proxyMedia ? 'true' : undefined },
    })
    const idx = entries.value.findIndex((e) => e.id === entryId)
    if (idx !== -1) {
      entries.value[idx] = updated
    }
    return updated
  }

  async function markAllRead(opts?: { feedId?: number; categoryId?: number }): Promise<void> {
    if (opts?.feedId) {
      await apiRequest(`/api/v1/feeds/${opts.feedId}/mark-all-as-read`, { method: 'PUT' })
    } else if (opts?.categoryId) {
      await apiRequest(`/api/v1/categories/${opts.categoryId}/mark-all-as-read`, { method: 'PUT' })
    } else {
      await apiRequest('/api/v1/entries/mark-all-as-read', { method: 'PUT' })
    }
    for (const entry of entries.value) {
      if (entry.status === 'unread') {
        entry.status = 'read'
      }
    }
    await loadCategoriesAndFeeds()
  }

  async function flushHistory(): Promise<number> {
    const res = await apiRequest<{ removed: number }>('/api/v1/flush-history', {
      method: 'PUT',
    })
    await loadCategoriesAndFeeds()
    return res.removed
  }

  async function createCategory(title: string, hideGlobally = false): Promise<void> {
    await apiRequest('/api/v1/categories', {
      method: 'POST',
      body: { title, hide_globally: hideGlobally },
    })
    await loadCategoriesAndFeeds()
  }

  async function updateCategory(
    id: number,
    payload: { title?: string; hide_globally?: boolean },
  ): Promise<void> {
    await apiRequest(`/api/v1/categories/${id}`, {
      method: 'PUT',
      body: payload,
    })
    await loadCategoriesAndFeeds()
  }

  async function deleteCategory(id: number): Promise<void> {
    await apiRequest(`/api/v1/categories/${id}`, { method: 'DELETE' })
    await loadCategoriesAndFeeds()
  }

  async function importOpml(xml: string): Promise<number> {
    const res = await apiRequest<{ imported: number }>('/api/v1/opml/import', {
      method: 'POST',
      rawBody: xml,
      contentType: 'application/xml; charset=utf-8',
    })
    await loadCategoriesAndFeeds()
    return res.imported
  }

  async function exportOpml(): Promise<string> {
    return apiRequest<string>('/api/v1/opml/export')
  }

  return {
    categories,
    feeds,
    entries,
    totalEntries,
    loadingEntries,
    refreshing,
    totalUnread,
    loadCategoriesAndFeeds,
    loadEntries,
    discover,
    createFeed,
    updateFeed,
    deleteFeed,
    refreshAllFeeds,
    refreshFeed,
    setEntriesStatus,
    toggleStarred,
    fetchEntryContent,
    markAllRead,
    flushHistory,
    createCategory,
    updateCategory,
    deleteCategory,
    importOpml,
    exportOpml,
  }
})
