import { ref } from 'vue'
import { apiRequest, getStoredToken } from '@/api/http'
import type { CustomFontDto } from '@/types/api'

const STYLE_ELEMENT_ID = 'xrss-custom-fonts-style'

export const uploadedFonts = ref<CustomFontDto[]>([])
const loadedServerFonts = ref(false)

const DEFAULT_SANS_FALLBACK =
  'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif'

function formatCssToken(fmt: CustomFontDto['format']): string {
  switch (fmt) {
    case 'woff2':
      return 'woff2'
    case 'woff':
      return 'woff'
    case 'otf':
      return 'opentype'
    default:
      return 'truetype'
  }
}

export function uploadedFontFamilyName(id: string): string {
  return `xrss-font-${id}`
}

export function syncCustomFontStyles(): void {
  if (typeof document === 'undefined') return
  let styleEl = document.getElementById(STYLE_ELEMENT_ID) as HTMLStyleElement | null
  if (!uploadedFonts.value.length) {
    styleEl?.remove()
    return
  }
  if (!styleEl) {
    styleEl = document.createElement('style')
    styleEl.id = STYLE_ELEMENT_ID
    document.head.appendChild(styleEl)
  }
  const rules = uploadedFonts.value.map((f) => {
    const fam = uploadedFontFamilyName(f.id)
    const fmt = formatCssToken(f.format)
    return `@font-face { font-family: "${fam}"; src: url("/api/v1/fonts/${encodeURIComponent(f.id)}/file") format("${fmt}"); font-display: swap; }`
  })
  styleEl.textContent = rules.join('\n')
}

export function resolveUiFontStack(uiFont: string | null | undefined): string | null {
  const raw = typeof uiFont === 'string' ? uiFont.trim() : ''
  if (!raw || raw === 'default') return null
  if (raw === 'serif') {
    return 'Georgia, "Noto Serif SC", "Songti SC", serif'
  }
  if (raw === 'mono') {
    return '"JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace'
  }
  if (raw.startsWith('font:')) {
    const id = raw.slice(5).trim()
    if (!id) return null
    return `"${uploadedFontFamilyName(id)}", ${DEFAULT_SANS_FALLBACK}`
  }
  const escaped = raw.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
  return `"${escaped}", ${DEFAULT_SANS_FALLBACK}`
}

export async function loadServerFonts(force = false): Promise<CustomFontDto[]> {
  if (loadedServerFonts.value && !force) return uploadedFonts.value
  try {
    const res = await apiRequest<{ fonts: CustomFontDto[] }>('/api/v1/fonts')
    uploadedFonts.value = Array.isArray(res.fonts) ? res.fonts : []
    loadedServerFonts.value = true
    syncCustomFontStyles()
  } catch {
    // ignore if unauthenticated or running in client mode
  }
  return uploadedFonts.value
}

export async function uploadServerFont(file: File, customName?: string): Promise<CustomFontDto> {
  const form = new FormData()
  form.append('file', file)
  if (customName && customName.trim()) {
    form.append('name', customName.trim())
  }
  const headers: Record<string, string> = {}
  const token = getStoredToken()
  if (token) {
    headers.Authorization = `Bearer ${token}`
  }
  const resp = await fetch('/api/v1/fonts', {
    method: 'POST',
    credentials: 'include',
    headers,
    body: form,
  })
  if (!resp.ok) {
    let msg = `HTTP ${resp.status}`
    try {
      const data = (await resp.json()) as { error_message?: string }
      if (data.error_message) msg = data.error_message
    } catch {
      // ignore
    }
    throw new Error(msg)
  }
  const created = (await resp.json()) as CustomFontDto
  uploadedFonts.value = [...uploadedFonts.value, created]
  syncCustomFontStyles()
  return created
}

export async function deleteServerFont(id: string): Promise<void> {
  await apiRequest<void>(`/api/v1/fonts/${encodeURIComponent(id)}`, { method: 'DELETE' })
  uploadedFonts.value = uploadedFonts.value.filter((f) => f.id !== id)
  syncCustomFontStyles()
}
