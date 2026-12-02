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

interface TauriInternals {
  invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>
}

interface IpcApiResponse {
  status: number
  content_type: string
  body: string
}

const LAUNCH_TOKEN_KEY = 'xrss.launch_token'

function getTauriInternals(): TauriInternals | null {
  if (typeof window === 'undefined') return null
  const internals = (window as unknown as { __TAURI_INTERNALS__?: TauriInternals })
    .__TAURI_INTERNALS__
  if (internals && typeof internals.invoke === 'function') {
    return internals
  }
  return null
}

export function isTauriRuntime(): boolean {
  return getTauriInternals() !== null
}

/**
 * Resolves gateway-relative `/_app/...` asset paths (icons, fonts) to the
 * in-process `xrss` custom URI scheme when running inside Tauri, or keeps them
 * relative when running over HTTP (`--headless-gateway` / Vite dev).
 */
export function resolveClientAssetUrl(url: string | null | undefined): string {
  if (!url) return ''
  if (!url.startsWith('/_app/')) return url
  if (!isTauriRuntime() || typeof window === 'undefined') return url
  if (window.location.protocol === 'tauri:') {
    return `xrss://localhost${url}`
  }
  const proto = window.location.protocol === 'https:' ? 'https:' : 'http:'
  return `${proto}//xrss.localhost${url}`
}

function mapSidebarAssets(sb: ClientSidebarDto): ClientSidebarDto {
  if (!isTauriRuntime()) return sb
  return {
    ...sb,
    feeds: sb.feeds.map((f) => ({
      ...f,
      icon_url: f.icon_url ? resolveClientAssetUrl(f.icon_url) : null,
    })),
  }
}

function mapEntryAssets(e: ClientEntryDto): ClientEntryDto {
  if (!isTauriRuntime()) return e
  return {
    ...e,
    feed_icon_url: e.feed_icon_url ? resolveClientAssetUrl(e.feed_icon_url) : null,
  }
}

function mapEntryPageAssets(page: ClientEntryPageDto): ClientEntryPageDto {
  if (!isTauriRuntime()) return page
  return {
    ...page,
    entries: page.entries.map(mapEntryAssets),
  }
}

function mapCachedEntriesAssets(
  entriesMap: Record<string, CachedEntryPageDto> | null | undefined,
): Record<string, CachedEntryPageDto> {
  if (!entriesMap || typeof entriesMap !== 'object') return {}
  if (!isTauriRuntime()) return entriesMap
  const out: Record<string, CachedEntryPageDto> = {}
  for (const [k, page] of Object.entries(entriesMap)) {
    out[k] = {
      ...page,
      entries: Array.isArray(page.entries) ? page.entries.map(mapEntryAssets) : [],
    }
  }
  return out
}

function arrayBufferToBase64(buf: ArrayBuffer): string {
  const bytes = new Uint8Array(buf)
  const chunkSize = 0x8000
  let binary = ''
  for (let i = 0; i < bytes.length; i += chunkSize) {
    const slice = bytes.subarray(i, Math.min(i + chunkSize, bytes.length))
    binary += String.fromCharCode(...slice)
  }
  return btoa(binary)
}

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

  let bodyStr: string | undefined
  let contentType: string | undefined
  if (opts.rawBody !== undefined) {
    contentType = opts.contentType ?? 'application/xml; charset=utf-8'
    bodyStr = opts.rawBody
  } else if (opts.body !== undefined) {
    contentType = 'application/json'
    bodyStr = JSON.stringify(opts.body)
  }

  const tauri = getTauriInternals()
  if (tauri) {
    const resp = await tauri.invoke<IpcApiResponse>('xrss_api', {
      req: {
        method: opts.method ?? 'GET',
        path: url,
        body: bodyStr ?? null,
        content_type: contentType ?? null,
      },
    })
    if (resp.status === 204) return undefined as T
    const ct = resp.content_type ?? ''
    if (resp.status < 200 || resp.status >= 300) {
      let msg = `HTTP ${resp.status}`
      try {
        if (ct.includes('application/json')) {
          const data = JSON.parse(resp.body) as { error_message?: string }
          msg = data.error_message || msg
        } else if (resp.body.trim()) {
          msg = resp.body.trim()
        }
      } catch {
        // keep fallback
      }
      throw new Error(msg)
    }
    if (ct.includes('application/json')) {
      return JSON.parse(resp.body) as T
    }
    return resp.body as unknown as T
  }

  const headers: Record<string, string> = {}
  const token = getLaunchToken()
  if (token) {
    headers['X-Xrss-Launch-Token'] = token
  }
  if (contentType) {
    headers['Content-Type'] = contentType
  }

  const res = await fetch(url, {
    method: opts.method ?? 'GET',
    headers,
    body: bodyStr,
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
  getBootstrap: async (): Promise<ClientBootstrapDto> => {
    const boot = await clientFetch<ClientBootstrapDto>('/_app/api/bootstrap')
    return {
      ...boot,
      cached_sidebar: boot.cached_sidebar ? mapSidebarAssets(boot.cached_sidebar) : null,
      cached_entries: mapCachedEntriesAssets(boot.cached_entries),
    }
  },
  getAccountCache: async (accountId: string): Promise<ClientAccountCacheDto> => {
    const cache = await clientFetch<ClientAccountCacheDto>(
      `/_app/api/accounts/${encodeURIComponent(accountId)}/cache`,
    )
    return {
      sidebar: cache.sidebar ? mapSidebarAssets(cache.sidebar) : null,
      entries: mapCachedEntriesAssets(cache.entries),
    }
  },
  getPreferences: () => clientFetch<Record<string, unknown>>('/_app/api/preferences'),
  putPreferences: (patch: Record<string, unknown>) =>
    clientFetch<Record<string, unknown>>('/_app/api/preferences', {
      method: 'PUT',
      body: patch,
    }),
  listSystemFonts: async () => {
    const res = await clientFetch<{ fonts: string[]; entries?: ClientSystemFontDto[] }>(
      '/_app/api/system-fonts',
    )
    if (!isTauriRuntime() || !Array.isArray(res.entries)) return res
    return {
      ...res,
      entries: res.entries.map((entry) => ({
        ...entry,
        url: resolveClientAssetUrl(entry.url),
      })),
    }
  },
  listCustomFonts: async () => {
    const res = await clientFetch<{ fonts: CustomFontDto[] }>('/_app/api/custom-fonts')
    if (!isTauriRuntime() || !Array.isArray(res.fonts)) return res
    return {
      fonts: res.fonts.map((f) => ({
        ...f,
        url: f.url ? resolveClientAssetUrl(f.url) : f.url,
      })),
    }
  },
  uploadCustomFont: async (file: File, customName?: string): Promise<CustomFontDto> => {
    if (isTauriRuntime()) {
      const buf = await file.arrayBuffer()
      const data_base64 = arrayBufferToBase64(buf)
      const added = await clientFetch<CustomFontDto>('/_app/api/custom-fonts/base64', {
        method: 'POST',
        body: {
          filename: file.name || 'font.ttf',
          name: customName?.trim() || undefined,
          data_base64,
        },
      })
      return {
        ...added,
        url: added.url ? resolveClientAssetUrl(added.url) : added.url,
      }
    }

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
  getSidebar: async (accountId: string) =>
    mapSidebarAssets(
      await clientFetch<ClientSidebarDto>(
        `/_app/api/accounts/${encodeURIComponent(accountId)}/sidebar`,
      ),
    ),
  listEntries: async (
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
    mapEntryPageAssets(
      await clientFetch<ClientEntryPageDto>(
        `/_app/api/accounts/${encodeURIComponent(accountId)}/entries`,
        { query },
      ),
    ),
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
