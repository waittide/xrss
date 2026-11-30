export class ApiError extends Error {
  status: number

  constructor(status: number, message: string) {
    super(message)
    this.status = status
  }
}

const TOKEN_STORAGE_KEY = 'xrss.auth_token'

export function getStoredToken(): string | null {
  try {
    return localStorage.getItem(TOKEN_STORAGE_KEY)
  } catch {
    return null
  }
}

export function setStoredToken(token: string | null): void {
  try {
    if (token) {
      localStorage.setItem(TOKEN_STORAGE_KEY, token)
    } else {
      localStorage.removeItem(TOKEN_STORAGE_KEY)
    }
  } catch {
    // ignore
  }
}

interface RequestOptions {
  method?: string
  body?: unknown
  rawBody?: string
  contentType?: string
  query?: Record<string, string | number | boolean | undefined | null>
}

export async function apiRequest<T>(path: string, opts: RequestOptions = {}): Promise<T> {
  let url = path
  if (opts.query) {
    const params = new URLSearchParams()
    for (const [k, v] of Object.entries(opts.query)) {
      if (v !== undefined && v !== null && v !== '') {
        params.set(k, String(v))
      }
    }
    const qs = params.toString()
    if (qs) {
      url += (url.includes('?') ? '&' : '?') + qs
    }
  }

  const headers: Record<string, string> = {}
  const token = getStoredToken()
  if (token) {
    headers.Authorization = `Bearer ${token}`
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
    credentials: 'same-origin',
  })

  if (res.status === 204) {
    return undefined as T
  }

  const ct = res.headers.get('content-type') ?? ''
  if (!res.ok) {
    let msg = `HTTP ${res.status}`
    try {
      if (ct.includes('application/json')) {
        const data = (await res.json()) as { error_message?: string; message?: string }
        msg = data.error_message || data.message || msg
      } else {
        const text = await res.text()
        if (text.trim()) msg = text.trim()
      }
    } catch {
      // keep fallback status message
    }
    throw new ApiError(res.status, msg)
  }

  if (ct.includes('application/json')) {
    return (await res.json()) as T
  }
  return (await res.text()) as unknown as T
}
