export type ThemeMode = 'system' | 'light' | 'dark'

export type ThemeAccentId =
  | 'neutral'
  | 'blue'
  | 'green'
  | 'violet'
  | 'orange'
  | 'rose'
  | 'amber'

export interface ThemeAccentPreset {
  id: ThemeAccentId
  name: string
  labelKey: string
  swatch: string
}

export const THEME_ACCENTS: readonly ThemeAccentPreset[] = [
  { id: 'neutral', name: '中性灰', labelKey: 'settings.accentNeutral', swatch: '#18181b' },
  { id: 'blue', name: '钴蓝', labelKey: 'settings.accentBlue', swatch: '#2563eb' },
  { id: 'green', name: '森绿', labelKey: 'settings.accentGreen', swatch: '#16a34a' },
  { id: 'violet', name: '紫韵', labelKey: 'settings.accentViolet', swatch: '#7c3aed' },
  { id: 'orange', name: '暖橙', labelKey: 'settings.accentOrange', swatch: '#ea580c' },
  { id: 'rose', name: '玫红', labelKey: 'settings.accentRose', swatch: '#e11d48' },
  { id: 'amber', name: '琥珀', labelKey: 'settings.accentAmber', swatch: '#d97706' },
] as const

export const DEFAULT_THEME_ACCENT: ThemeAccentId = 'neutral'

const LEGACY_HEX_TO_ACCENT: Record<string, ThemeAccentId> = {
  '#0b57d0': 'blue',
  '#006a6a': 'green',
  '#1b6d3f': 'green',
  '#6750a4': 'violet',
  '#a83c26': 'orange',
  '#8f5400': 'amber',
  '#9c3663': 'rose',
}

export function normalizeThemeMode(mode: unknown): ThemeMode {
  if (mode === 'light' || mode === 'dark' || mode === 'system') {
    return mode
  }
  return 'system'
}

export function resolveThemeAccent(raw: unknown): ThemeAccentId {
  if (typeof raw !== 'string') return DEFAULT_THEME_ACCENT
  const clean = raw.trim().toLowerCase()
  if (THEME_ACCENTS.some((a) => a.id === clean)) {
    return clean as ThemeAccentId
  }
  if (clean in LEGACY_HEX_TO_ACCENT) {
    return LEGACY_HEX_TO_ACCENT[clean]!
  }
  return DEFAULT_THEME_ACCENT
}

export function applyShadcnTheme(accent: ThemeAccentId, isDark: boolean): void {
  if (typeof document === 'undefined') return
  const root = document.documentElement
  root.classList.toggle('dark', isDark)
  root.dataset.theme = isDark ? 'dark' : 'light'
  root.dataset.accent = accent
  delete root.dataset.amoled
  root.style.colorScheme = isDark ? 'dark' : 'light'

  // Clear any legacy inline MD3 color overrides from earlier versions
  for (let i = root.style.length - 1; i >= 0; i--) {
    const prop = root.style[i]
    if (prop && prop.startsWith('--md-sys-color-')) {
      root.style.removeProperty(prop)
    }
  }

  const meta = document.querySelector<HTMLMetaElement>('meta[name="theme-color"]')
  if (meta) {
    meta.content = isDark ? '#09090b' : '#ffffff'
  }
}
