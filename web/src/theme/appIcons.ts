export type AppIconId = 'cobalt' | 'porcelain' | 'obsidian' | 'amber'

export interface AppIconPreset {
  id: AppIconId
  labelKey: string
  src: string
}

export const APP_ICON_PRESETS: readonly AppIconPreset[] = [
  { id: 'cobalt', labelKey: 'settings.iconCobalt', src: '/icons/cobalt.svg' },
  { id: 'porcelain', labelKey: 'settings.iconPorcelain', src: '/icons/porcelain.svg' },
  { id: 'obsidian', labelKey: 'settings.iconObsidian', src: '/icons/obsidian.svg' },
  { id: 'amber', labelKey: 'settings.iconAmber', src: '/icons/amber.svg' },
] as const

export const DEFAULT_APP_ICON: AppIconId = 'cobalt'

const VALID_ICON_IDS = new Set<string>(APP_ICON_PRESETS.map((p) => p.id))

export function normalizeAppIcon(raw: string | null | undefined): AppIconId {
  const key = typeof raw === 'string' ? raw.trim().toLowerCase() : ''
  return VALID_ICON_IDS.has(key) ? (key as AppIconId) : DEFAULT_APP_ICON
}

export function appIconUrl(id: AppIconId): string {
  return `/icons/${id}.svg`
}

export function applyDocumentFavicon(id: AppIconId): void {
  if (typeof document === 'undefined') return
  const href = appIconUrl(id)
  let link = document.querySelector<HTMLLinkElement>('link[rel="icon"]')
  if (!link) {
    link = document.createElement('link')
    link.rel = 'icon'
    link.type = 'image/svg+xml'
    document.head.appendChild(link)
  }
  if (link.getAttribute('href') !== href) {
    link.setAttribute('href', href)
  }
}
