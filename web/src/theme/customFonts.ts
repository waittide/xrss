import { ref } from 'vue'
import { apiRequest, getStoredToken } from '@/api/http'
import type { CustomFontDto } from '@/types/api'

export interface ClientSystemFontDto {
  id: string
  name: string
  css_format: string
  url: string
}

export interface HostSystemFontFaceDto {
  slot: number
  family_index: number
  css_format: string
  variable: boolean
  weight?: number | null
}

const STYLE_ELEMENT_ID = 'xrss-custom-fonts-style'

export const uploadedFonts = ref<CustomFontDto[]>([])
export const clientSystemFonts = ref<ClientSystemFontDto[]>([])
export const hostSystemFonts = ref<HostSystemFontFaceDto[]>([])
const activeSystemFontNames = new Set<string>()
const loadedServerFonts = ref(false)

export const DEFAULT_SYSTEM_FONT_STACK =
  'system-ui, -apple-system, BlinkMacSystemFont, sans-serif'

const DEFAULT_SANS_FALLBACK =
  'system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Hiragino Sans GB", "Microsoft YaHei", sans-serif'

function sanitizeCssToken(raw: string): string {
  return raw
    .replace(/[\u0000-\u001F\u007F;{}<>\\"']/g, '')
    .trim()
    .slice(0, 64)
}

function buildHostSystemFontUrl(slot: number): string {
  const path = `/_app/fonts/host/${encodeURIComponent(String(slot))}`
  if (typeof window === 'undefined') return path
  const internals = (
    window as unknown as { __TAURI_INTERNALS__?: { invoke?: unknown } }
  ).__TAURI_INTERNALS__
  if (internals && typeof internals.invoke === 'function') {
    if (window.location.protocol === 'tauri:') {
      return `xrss://localhost${path}`
    }
    const proto = window.location.protocol === 'https:' ? 'https:' : 'http:'
    return `${proto}//xrss.localhost${path}`
  }
  const baseOrigin =
    window.location.origin && window.location.origin !== 'null' ? window.location.origin : ''
  return baseOrigin ? new URL(path, baseOrigin).href : path
}

export function setHostSystemFonts(faces?: readonly HostSystemFontFaceDto[] | null): void {
  if (!Array.isArray(faces) || faces.length === 0) return
  const normalized: HostSystemFontFaceDto[] = []
  for (const item of faces) {
    if (!item || typeof item !== 'object') continue
    if (typeof item.slot !== 'number' || !Number.isInteger(item.slot) || item.slot < 0) continue
    const familyIndex =
      typeof item.family_index === 'number' &&
      Number.isInteger(item.family_index) &&
      item.family_index >= 0
        ? item.family_index
        : 0
    normalized.push({
      slot: item.slot,
      family_index: familyIndex,
      css_format: sanitizeCssToken(item.css_format || '') || 'truetype',
      variable: Boolean(item.variable),
      weight:
        typeof item.weight === 'number' && Number.isFinite(item.weight) ? item.weight : null,
    })
  }
  if (normalized.length > 0) {
    hostSystemFonts.value = normalized
    syncCustomFontStyles()
  }
}

export function resolveSystemFontStack(): string {
  const hostFaces = hostSystemFonts.value
  if (hostFaces.length === 0) return DEFAULT_SYSTEM_FONT_STACK
  const seenFamilies = new Set<number>()
  const families: string[] = []
  for (const face of hostFaces) {
    if (seenFamilies.has(face.family_index)) continue
    seenFamilies.add(face.family_index)
    families.push(`"xrss-host-ui-${face.family_index}"`)
  }
  return families.length > 0
    ? `${families.join(', ')}, ${DEFAULT_SYSTEM_FONT_STACK}`
    : DEFAULT_SYSTEM_FONT_STACK
}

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

export function systemFontFamilyName(id: string): string {
  return `xrss-sys-${id}`
}

export function findClientSystemFont(name: string): ClientSystemFontDto | undefined {
  const trimmed = name.trim()
  if (!trimmed) return undefined
  return clientSystemFonts.value.find((f) => f.name === trimmed)
}

export function syncCustomFontStyles(): void {
  if (typeof document === 'undefined') return
  const rules: string[] = []

  for (const face of hostSystemFonts.value) {
    const safeUrl = buildHostSystemFontUrl(face.slot).replace(/["\\]/g, '')
    const cssFormat = sanitizeCssToken(face.css_format || '') || 'truetype'
    const weightRule = face.variable
      ? ' font-weight: 100 900;'
      : face.weight
        ? ` font-weight: ${face.weight};`
        : ''
    rules.push(
      `@font-face { font-family: "xrss-host-ui-${face.family_index}"; src: url("${safeUrl}") format("${cssFormat}");${weightRule} font-display: swap; }`,
    )
  }

  for (const f of uploadedFonts.value) {
    const fam = uploadedFontFamilyName(f.id)
    const fmt = formatCssToken(f.format)
    const srcUrl = f.url || `/api/v1/fonts/${encodeURIComponent(f.id)}/file`
    rules.push(
      `@font-face { font-family: "${fam}"; src: url("${srcUrl}") format("${fmt}"); font-display: swap; }`,
    )
  }

  for (const activeName of activeSystemFontNames) {
    const sys = findClientSystemFont(activeName)
    if (!sys) continue
    const fam = systemFontFamilyName(sys.id)
    rules.push(
      `@font-face { font-family: "${fam}"; src: url("${sys.url}") format("${sys.css_format}"); font-display: swap; }`,
    )
  }

  let styleEl = document.getElementById(STYLE_ELEMENT_ID) as HTMLStyleElement | null
  if (!rules.length) {
    styleEl?.remove()
    return
  }
  if (!styleEl) {
    styleEl = document.createElement('style')
    styleEl.id = STYLE_ELEMENT_ID
    document.head.appendChild(styleEl)
  }
  styleEl.textContent = rules.join('\n')
}

export function setClientSystemFonts(entries?: readonly ClientSystemFontDto[] | null): void {
  clientSystemFonts.value = Array.isArray(entries) ? [...entries] : []
  syncCustomFontStyles()
}

export function setClientCustomFonts(fonts?: readonly CustomFontDto[] | null): void {
  uploadedFonts.value = Array.isArray(fonts) ? [...fonts] : []
  syncCustomFontStyles()
}

export function activateSystemFontStyle(name: string | null | undefined): void {
  const trimmed = typeof name === 'string' ? name.trim() : ''
  if (
    !trimmed ||
    trimmed === 'default' ||
    trimmed === 'sans' ||
    trimmed === 'serif' ||
    trimmed === 'mono' ||
    trimmed.startsWith('font:')
  ) {
    return
  }
  if (!activeSystemFontNames.has(trimmed)) {
    activeSystemFontNames.add(trimmed)
    syncCustomFontStyles()
  } else if (findClientSystemFont(trimmed)) {
    syncCustomFontStyles()
  }
}

export function resolveUiFontStack(uiFont: string | null | undefined): string | null {
  const raw = typeof uiFont === 'string' ? uiFont.trim() : ''
  const hasHostFonts = hostSystemFonts.value.length > 0
  if (!raw || raw === 'default') {
    return hasHostFonts ? resolveSystemFontStack() : null
  }
  if (raw === 'serif') {
    return 'Georgia, "Noto Serif SC", "Songti SC", serif'
  }
  if (raw === 'mono') {
    return '"JetBrains Mono", ui-monospace, SFMono-Regular, Menlo, monospace'
  }
  const fallbackTail = hasHostFonts ? resolveSystemFontStack() : DEFAULT_SANS_FALLBACK
  if (raw.startsWith('font:')) {
    const id = raw.slice(5).trim()
    if (!id) return hasHostFonts ? resolveSystemFontStack() : null
    return `"${uploadedFontFamilyName(id)}", ${fallbackTail}`
  }
  const escaped = raw.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
  const sys = findClientSystemFont(raw)
  if (sys) {
    activateSystemFontStyle(raw)
    return `"${systemFontFamilyName(sys.id)}", "${escaped}", ${fallbackTail}`
  }
  return `"${escaped}", ${fallbackTail}`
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
  const added = (await resp.json()) as CustomFontDto
  uploadedFonts.value = [added, ...uploadedFonts.value.filter((f) => f.id !== added.id)]
  syncCustomFontStyles()
  return added
}

export async function deleteServerFont(fontId: string): Promise<void> {
  await apiRequest<void>(`/api/v1/fonts/${encodeURIComponent(fontId)}`, {
    method: 'DELETE',
  })
  uploadedFonts.value = uploadedFonts.value.filter((f) => f.id !== fontId)
  syncCustomFontStyles()
}
