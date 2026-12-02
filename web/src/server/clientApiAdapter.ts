import { apiRequest } from '@/api/http'
import {
  configureClientApi,
  type ClientCategoryDto,
  type ClientDiscoveredFeedDto,
  type ClientEntryDto,
  type ClientEntryPageDto,
  type ClientFeedDto,
  type ClientSidebarDto,
  type PublicAccountDto,
} from '@/client/api'
import { useAuthStore } from '@/stores/auth'
import { deleteServerFont, loadServerFonts, uploadServerFont } from '@/theme/customFonts'
import type { CategoryDto, DiscoveredFeedDto, EntryDto, EntryPageDto, FeedDto } from '@/types/api'

function mapEntry(e: EntryDto): ClientEntryDto {
  return {
    id: String(e.id),
    feed_id: String(e.feed_id),
    feed_title: e.feed.title,
    feed_icon_url: e.feed.icon_id ? `/api/v1/icons/${e.feed.icon_id}` : null,
    category_id: String(e.feed.category_id),
    category_title: e.feed.category_title,
    title: e.title,
    url: e.url,
    author: e.author,
    content: e.content,
    published_at: e.published_at,
    status: e.status,
    starred: e.starred,
    reading_time: e.reading_time,
  }
}

let installed = false

export function installServerClientApi(): void {
  if (installed) return
  installed = true

  configureClientApi({
    listSystemFonts: async () => ({ fonts: [], entries: [] }),
    listCustomFonts: async () => {
      const fonts = await loadServerFonts(true)
      return { fonts }
    },
    uploadCustomFont: (file, customName) => uploadServerFont(file, customName),
    deleteCustomFont: (id) => deleteServerFont(id),
    listAccounts: async (): Promise<PublicAccountDto[]> => {
      const auth = useAuthStore()
      const name = auth.user?.display_name?.trim() || auth.user?.username?.trim() || 'XRSS'
      const origin = typeof window !== 'undefined' ? window.location.origin : ''
      return [
        {
          id: 'server',
          name,
          kind: 'miniflux',
          base_url: origin,
          username: auth.user?.username ?? '',
          has_api_key: false,
          allow_insecure_tls: false,
        },
      ]
    },
    getSidebar: async (): Promise<ClientSidebarDto> => {
      const [cats, feeds] = await Promise.all([
        apiRequest<CategoryDto[]>('/api/v1/categories'),
        apiRequest<FeedDto[]>('/api/v1/feeds'),
      ])
      const mappedCats: ClientCategoryDto[] = cats.map((c) => ({
        id: String(c.id),
        title: c.title,
        unread_count: c.unread_count,
        read_count: c.read_count ?? 0,
        starred_count: c.starred_count ?? 0,
      }))
      const mappedFeeds: ClientFeedDto[] = feeds.map((f) => ({
        id: String(f.id),
        category_id: String(f.category_id),
        category_title: f.category_title,
        title: f.title,
        feed_url: f.feed_url,
        site_url: f.site_url,
        icon_url: f.icon_id ? `/api/v1/icons/${f.icon_id}` : null,
        unread_count: f.unread_count,
        read_count: f.read_count ?? 0,
        starred_count: f.starred_count ?? 0,
        crawler: f.crawler,
      }))
      const total_unread = mappedFeeds.reduce((sum, f) => sum + f.unread_count, 0)
      const total_read = mappedFeeds.reduce((sum, f) => sum + (f.read_count ?? 0), 0)
      const total_starred = mappedFeeds.reduce((sum, f) => sum + (f.starred_count ?? 0), 0)
      return {
        total_unread,
        total_read,
        total_starred,
        has_starred_counts: true,
        categories: mappedCats,
        feeds: mappedFeeds,
      }
    },
    listEntries: async (_accountId, query): Promise<ClientEntryPageDto> => {
      const page = await apiRequest<EntryPageDto>('/api/v1/entries', {
        query: {
          status: query.status,
          starred: query.starred ? 'true' : undefined,
          feed_id: query.feed_id,
          category_id: query.category_id,
          search: query.search,
          limit: query.limit,
          offset: query.offset,
        },
      })
      return {
        total: page.total,
        entries: page.entries.map(mapEntry),
      }
    },
    setEntryStatus: async (_accountId, entry_id, status) => {
      await apiRequest('/api/v1/entries', {
        method: 'PUT',
        body: { entry_ids: [Number(entry_id)], status },
      })
    },
    setEntryStar: async (_accountId, entry_id) => {
      await apiRequest(`/api/v1/entries/${encodeURIComponent(entry_id)}/bookmark`, {
        method: 'PUT',
      })
    },
    fetchFullContent: async (_accountId, entry_id) => {
      const updated = await apiRequest<EntryDto>(
        `/api/v1/entries/${encodeURIComponent(entry_id)}/fetch-content`,
        { method: 'POST' },
      )
      return { content: updated.content, reading_time: updated.reading_time }
    },
    markAllRead: async (_accountId, payload) => {
      if (payload.feed_id) {
        return apiRequest(`/api/v1/feeds/${encodeURIComponent(payload.feed_id)}/mark-all-as-read`, {
          method: 'PUT',
        })
      }
      if (payload.category_id) {
        return apiRequest(
          `/api/v1/categories/${encodeURIComponent(payload.category_id)}/mark-all-as-read`,
          { method: 'PUT' },
        )
      }
      return apiRequest('/api/v1/entries/mark-all-as-read', { method: 'PUT' })
    },
    refreshAccount: async () =>
      apiRequest('/api/v1/feeds/refresh', {
        method: 'PUT',
      }),
    discoverFeeds: async (_accountId, url): Promise<ClientDiscoveredFeedDto[]> => {
      const items = await apiRequest<DiscoveredFeedDto[]>('/api/v1/discover', {
        method: 'POST',
        body: { url },
      })
      return items.map((d) => ({
        url: d.url,
        title: d.title,
        feed_type: d.feed_type,
      }))
    },
    createFeed: async (_accountId, payload) =>
      apiRequest('/api/v1/feeds', {
        method: 'POST',
        body: {
          feed_url: payload.feed_url,
          category_id: payload.category_id ? Number(payload.category_id) : undefined,
          title: payload.title,
        },
      }),
    updateFeed: async (_accountId, feedId, payload) =>
      apiRequest(`/api/v1/feeds/${encodeURIComponent(feedId)}`, {
        method: 'PUT',
        body: {
          title: payload.title,
          feed_url: payload.feed_url,
          category_id: payload.category_id ? Number(payload.category_id) : undefined,
          crawler: payload.crawler,
        },
      }),
    refreshFeed: async (_accountId, feedId) =>
      apiRequest(`/api/v1/feeds/${encodeURIComponent(feedId)}/refresh`, {
        method: 'PUT',
      }),
    deleteFeed: async (_accountId, feedId) =>
      apiRequest<void>(`/api/v1/feeds/${encodeURIComponent(feedId)}`, {
        method: 'DELETE',
      }),
    createCategory: async (_accountId, title) => {
      const created = await apiRequest<CategoryDto>('/api/v1/categories', {
        method: 'POST',
        body: { title },
      })
      return { id: String(created.id), title: created.title }
    },
    updateCategory: async (_accountId, categoryId, title) =>
      apiRequest(`/api/v1/categories/${encodeURIComponent(categoryId)}`, {
        method: 'PUT',
        body: { title },
      }),
    deleteCategory: async (_accountId, categoryId) =>
      apiRequest<void>(`/api/v1/categories/${encodeURIComponent(categoryId)}`, {
        method: 'DELETE',
      }),
    exportOpml: async () => apiRequest<string>('/api/v1/opml/export'),
    importOpml: async (_accountId, xml) =>
      apiRequest<{ imported: number }>('/api/v1/opml/import', {
        method: 'POST',
        rawBody: xml,
        contentType: 'application/xml; charset=utf-8',
      }),
  })
}
