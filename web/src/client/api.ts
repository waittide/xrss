import type { ClientSystemFontDto, HostSystemFontFaceDto } from '@/theme/customFonts'
import type { CustomFontDto } from '@/types/api'

export type AccountKind = 'local' | 'miniflux' | 'fever' | 'google_reader'

export interface PublicAccountDto {
  id: string
  name: string
  kind: AccountKind
  base_url: string
  username: string
  has_api_key: boolean
  allow_insecure_tls: boolean
}

export interface ClientCategoryDto {
  id: string
  title: string
  unread_count: number
  read_count?: number
  starred_count?: number
}

export interface ClientFeedDto {
  id: string
  category_id: string
  category_title: string
  title: string
  feed_url: string
  site_url: string
  icon_url: string | null
  unread_count: number
  read_count?: number
  starred_count?: number
  crawler?: boolean
}

export interface ClientSidebarDto {
  total_unread: number
  total_read?: number
  total_starred?: number
  has_starred_counts?: boolean
  categories: ClientCategoryDto[]
  feeds: ClientFeedDto[]
}

export interface ClientEntryDto {
  id: string
  feed_id: string
  feed_title: string
  feed_icon_url: string | null
  category_id: string
  category_title: string
  title: string
  url: string
  author: string
  content: string
  published_at: string
  status: 'unread' | 'read' | 'removed'
  starred: boolean
  reading_time: number
}

export interface ClientEntryPageDto {
  total: number
  entries: ClientEntryDto[]
}

export interface CachedEntryPageDto {
  total: number
  entries: ClientEntryDto[]
  updated_at: number
}

export interface ClientBootstrapDto {
  status: string
  mode: string
  version: string
  host_system_fonts?: HostSystemFontFaceDto[]
  preferences: Record<string, unknown>
  app_icon: string
  accounts: PublicAccountDto[]
  active_account_id: string
  cached_sidebar: ClientSidebarDto | null
  cached_entries: Record<string, CachedEntryPageDto>
}

export interface ClientAccountCacheDto {
  sidebar: ClientSidebarDto | null
  entries: Record<string, CachedEntryPageDto>
}

export interface ClientDiscoveredFeedDto {
  url: string
  title: string
  feed_type: string
}

export interface AccountFormPayload {
  name: string
  kind: AccountKind
  base_url: string
  allow_insecure_tls: boolean
  api_key: string
  username: string
  password: string
}

const LAUNCH_TOKEN_KEY = 'xrss.launch_token'

export function captureLaunchTokenFromHash(): void {
  if (typeof window === 'undefined') return
  const hash = window.location.hash
  const match = hash.match(/#_app_boot=([a-zA-Z0-9_-]+)/)
  if (match && match[1]) {
    try {
      sessionStorage.setItem(LAUNCH_TOKEN_KEY, match[1])
    } catch {
      // ignore
    }
    const cleanUrl = window.location.pathname + window.location.search
    window.history.replaceState(null, '', cleanUrl)
  }
}

function getLaunchToken(): string | null {
  try {
    return sessionStorage.getItem(LAUNCH_TOKEN_KEY)
  } catch {
    return null
  }
}

async function clientFetch<T>(
  path: string,
  opts: {
    method?: string
    body?: unknown
    rawBody?: string
    contentType?: string
    query?: Record<string, string | number | boolean | undefined | null>
  } = {},
): Promise<T> {
  let url = path
  if (opts.query) {
    const params = new URLSearchParams()
    for (const [k, v] of Object.entries(opts.query)) {
      if (v !== undefined && v !== null && v !== '') {
        params.set(k, String(v))
      }
    }
    const qs = params.toString()
    if (qs) url += (url.includes('?') ? '&' : '?') + qs
  }

  const headers: Record<string, string> = {}
  const token = getLaunchToken()
  if (token) {
    headers['X-Xrss-Launch-Token'] = token
  }

  let body: BodyInit | undefined
  if (opts.rawBody !== undefined) {
    headers['Content-Type'] = opts.contentType ?? 'application/xml; charset=utf-8'
    body = opts.rawBody
  } else if (opts.body !== undefined) {
    headers['Content-Type'] = 'application/json'
    body = JSON.stringify(opts.body)
  }

  const res = await fetch(url, {
    method: opts.method ?? 'GET',
    headers,
    body,
  })
  if (res.status === 204) return undefined as T

  const ct = res.headers.get('content-type') ?? ''
  if (!res.ok) {
    let msg = `HTTP ${res.status}`
    try {
      if (ct.includes('application/json')) {
        const data = (await res.json()) as { error_message?: string }
        msg = data.error_message || msg
      } else {
        const txt = await res.text()
        if (txt.trim()) msg = txt.trim()
      }
    } catch {
      // keep fallback
    }
    throw new Error(msg)
  }

  if (ct.includes('application/json')) {
    return (await res.json()) as T
  }
  return (await res.text()) as unknown as T
}

export const clientApi = {
  getHealth: () =>
    clientFetch<{
      status: string
      mode: string
      version: string
      host_system_fonts?: HostSystemFontFaceDto[]
    }>('/_app/api/health'),
  getBootstrap: () => clientFetch<ClientBootstrapDto>('/_app/api/bootstrap'),
  getAccountCache: (accountId: string) =>
    clientFetch<ClientAccountCacheDto>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/cache`,
    ),
  getPreferences: () => clientFetch<Record<string, unknown>>('/_app/api/preferences'),
  putPreferences: (patch: Record<string, unknown>) =>
    clientFetch<Record<string, unknown>>('/_app/api/preferences', {
      method: 'PUT',
      body: patch,
    }),
  listSystemFonts: () =>
    clientFetch<{ fonts: string[]; entries?: ClientSystemFontDto[] }>('/_app/api/system-fonts'),
  listCustomFonts: () => clientFetch<{ fonts: CustomFontDto[] }>('/_app/api/custom-fonts'),
  uploadCustomFont: async (file: File, customName?: string): Promise<CustomFontDto> => {
    const form = new FormData()
    form.append('file', file)
    if (customName && customName.trim()) {
      form.append('name', customName.trim())
    }
    const headers: Record<string, string> = {}
    const token = getLaunchToken()
    if (token) {
      headers['X-Xrss-Launch-Token'] = token
    }
    const res = await fetch('/_app/api/custom-fonts', {
      method: 'POST',
      headers,
      body: form,
    })
    if (!res.ok) {
      let msg = `HTTP ${res.status}`
      try {
        const data = (await res.json()) as { error_message?: string }
        if (data.error_message) msg = data.error_message
      } catch {
        // ignore
      }
      throw new Error(msg)
    }
    return (await res.json()) as CustomFontDto
  },
  deleteCustomFont: (id: string) =>
    clientFetch<void>(`/_app/api/custom-fonts/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    }),
  getAppIcon: () => clientFetch<{ icon: string; supported: string[] }>('/_app/api/app-icon'),
  setAppIcon: (icon: string) =>
    clientFetch<{ icon: string }>('/_app/api/app-icon', {
      method: 'PUT',
      body: { icon },
    }),
  listAccounts: () => clientFetch<PublicAccountDto[]>('/_app/api/accounts'),
  testAccount: (payload: AccountFormPayload) =>
    clientFetch<{ ok: boolean; message: string }>('/_app/api/accounts/test', {
      method: 'POST',
      body: payload,
    }),
  addAccount: (payload: AccountFormPayload) =>
    clientFetch<PublicAccountDto>('/_app/api/accounts', {
      method: 'POST',
      body: payload,
    }),
  updateAccount: (id: string, payload: { name: string }) =>
    clientFetch<PublicAccountDto>(`/_app/api/accounts/${encodeURIComponent(id)}`, {
      method: 'PUT',
      body: payload,
    }),
  deleteAccount: (id: string) =>
    clientFetch<void>(`/_app/api/accounts/${encodeURIComponent(id)}`, {
      method: 'DELETE',
    }),
  getSidebar: (accountId: string) =>
    clientFetch<ClientSidebarDto>(`/_app/api/accounts/${encodeURIComponent(accountId)}/sidebar`),
  listEntries: (
    accountId: string,
    query: {
      status?: string
      starred?: boolean
      feed_id?: string
      category_id?: string
      search?: string
      limit?: number
      offset?: number
    },
  ) =>
    clientFetch<ClientEntryPageDto>(`/_app/api/accounts/${encodeURIComponent(accountId)}/entries`, {
      query,
    }),
  setEntryStatus: (accountId: string, entry_id: string, status: 'read' | 'unread') =>
    clientFetch<void>(`/_app/api/accounts/${encodeURIComponent(accountId)}/entries/status`, {
      method: 'POST',
      body: { entry_id, status },
    }),
  setEntryStar: (accountId: string, entry_id: string, starred: boolean) =>
    clientFetch<void>(`/_app/api/accounts/${encodeURIComponent(accountId)}/entries/star`, {
      method: 'POST',
      body: { entry_id, starred },
    }),
  fetchFullContent: (accountId: string, entry_id: string, url: string) =>
    clientFetch<{ content: string; reading_time: number }>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/entries/fetch-content`,
      {
        method: 'POST',
        body: { entry_id, url },
      },
    ),
  markAllRead: (accountId: string, payload: { feed_id?: string; category_id?: string }) =>
    clientFetch<unknown>(`/_app/api/accounts/${encodeURIComponent(accountId)}/mark-all-read`, {
      method: 'POST',
      body: payload,
    }),
  refreshAccount: (accountId: string) =>
    clientFetch<unknown>(`/_app/api/accounts/${encodeURIComponent(accountId)}/refresh`, {
      method: 'POST',
    }),
  discoverFeeds: (accountId: string, url: string) =>
    clientFetch<ClientDiscoveredFeedDto[]>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/discover`,
      {
        method: 'POST',
        body: { url },
      },
    ),
  createFeed: (
    accountId: string,
    payload: { feed_url: string; category_id?: string; title?: string },
  ) =>
    clientFetch<unknown>(`/_app/api/accounts/${encodeURIComponent(accountId)}/feeds`, {
      method: 'POST',
      body: payload,
    }),
  updateFeed: (
    accountId: string,
    feedId: string,
    payload: {
      title?: string
      feed_url?: string
      category_id?: string
      old_category_id?: string
      crawler?: boolean
    },
  ) =>
    clientFetch<unknown>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/feeds/${encodeURIComponent(feedId)}`,
      { method: 'PUT', body: payload },
    ),
  refreshFeed: (accountId: string, feedId: string) =>
    clientFetch<unknown>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/feeds/${encodeURIComponent(feedId)}/refresh`,
      { method: 'POST' },
    ),
  deleteFeed: (accountId: string, feedId: string) =>
    clientFetch<void>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/feeds/${encodeURIComponent(feedId)}`,
      { method: 'DELETE' },
    ),
  createCategory: (accountId: string, title: string) =>
    clientFetch<{ id: string; title: string }>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/categories`,
      { method: 'POST', body: { title } },
    ),
  updateCategory: (accountId: string, categoryId: string, title: string) =>
    clientFetch<unknown>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/categories/${encodeURIComponent(categoryId)}`,
      { method: 'PUT', body: { title } },
    ),
  deleteCategory: (accountId: string, categoryId: string) =>
    clientFetch<void>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/categories/${encodeURIComponent(categoryId)}`,
      { method: 'DELETE' },
    ),
  exportOpml: (accountId: string) =>
    clientFetch<string>(`/_app/api/accounts/${encodeURIComponent(accountId)}/opml/export`),
  importOpml: (accountId: string, xml: string) =>
    clientFetch<{ imported: number }>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/opml/import`,
      { method: 'POST', rawBody: xml },
    ),
}

export type ClientApi = typeof clientApi

export function configureClientApi(overrides: Partial<ClientApi>): void {
  Object.assign(clientApi, overrides)
}
