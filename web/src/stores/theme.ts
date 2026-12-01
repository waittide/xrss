import { computed, ref, watch } from 'vue'
import { defineStore } from 'pinia'
import {
  appIconUrl,
  applyDocumentFavicon,
  normalizeAppIcon,
  type AppIconId,
} from '@/theme/appIcons'
import {
  activateSystemFontStyle,
  clientSystemFonts,
  hostSystemFonts,
  resolveUiFontStack,
  uploadedFonts,
} from '@/theme/customFonts'
import {
  applyMd3Theme,
  DEFAULT_SEED_COLOR,
  normalizeThemeMode,
  resolveSeedColor,
  type ThemeMode,
} from '@/theme/md3'

export const SEED_PRESETS = [
  { name: '钴蓝', labelKey: 'settings.seedCobalt', hex: '#0b57d0' },
  { name: '青黛', labelKey: 'settings.seedTeal', hex: '#006a6a' },
  { name: '森绿', labelKey: 'settings.seedForest', hex: '#1b6d3f' },
  { name: '紫韵', labelKey: 'settings.seedViolet', hex: '#6750a4' },
  { name: '陶红', labelKey: 'settings.seedTerracotta', hex: '#a83c26' },
  { name: '琥珀', labelKey: 'settings.seedAmber', hex: '#8f5400' },
  { name: '玫红', labelKey: 'settings.seedRose', hex: '#9c3663' },
] as const

const STORAGE_KEY = 'xrss.preferences'

export interface StoredThemePrefs {
  theme_mode?: ThemeMode
  theme_seed?: string
  amoled_dark?: boolean
  app_icon?: AppIconId
  ui_font?: string
  show_nav_labels?: boolean
  show_title_suffix?: boolean
  language?: string
}

type NativeIconSyncFn = (icon: AppIconId) => Promise<void> | void
type NativePrefsSyncFn = (patch: Partial<StoredThemePrefs>) => Promise<void> | void

let nativeIconSync: NativeIconSyncFn | null = null
let nativePrefsSync: NativePrefsSyncFn | null = null
let hydrating = false

export function registerNativeIconSync(fn: NativeIconSyncFn | null): void {
  nativeIconSync = fn
}

export function registerNativePrefsSync(fn: NativePrefsSyncFn | null): void {
  nativePrefsSync = fn
}

function readStored(): StoredThemePrefs {
  try {
    return JSON.parse(localStorage.getItem(STORAGE_KEY) || '{}') as StoredThemePrefs
  } catch {
    return {}
  }
}

function writeStored(patch: StoredThemePrefs): void {
  try {
    const current = readStored()
    localStorage.setItem(STORAGE_KEY, JSON.stringify({ ...current, ...patch }))
  } catch {
    // ignore
  }
  if (!hydrating && nativePrefsSync) {
    void Promise.resolve(nativePrefsSync(patch)).catch(() => {})
  }
}

export const useThemeStore = defineStore('theme', () => {
  const initial = readStored()
  const mode = ref<ThemeMode>(normalizeThemeMode(initial.theme_mode))
  const seed = ref<string>(resolveSeedColor(initial.theme_seed) ?? DEFAULT_SEED_COLOR)
  const amoledDark = ref<boolean>(Boolean(initial.amoled_dark))
  const appIcon = ref<AppIconId>(normalizeAppIcon(initial.app_icon))
  const uiFont = ref<string>(typeof initial.ui_font === 'string' ? initial.ui_font : '')
  const showNavLabels = ref<boolean>(initial.show_nav_labels !== false)
  const showTitleSuffix = ref<boolean>(initial.show_title_suffix !== false)

  const media =
    typeof window !== 'undefined' ? window.matchMedia('(prefers-color-scheme: dark)') : null
  const systemDark = ref<boolean>(media ? media.matches : false)

  if (media) {
    const onChange = (ev: MediaQueryListEvent) => {
      systemDark.value = ev.matches
    }
    media.addEventListener('change', onChange)
  }

  const isDark = computed(() => {
    if (mode.value === 'dark') return true
    if (mode.value === 'light') return false
    return systemDark.value
  })

  const appIconSrc = computed(() => appIconUrl(appIcon.value))

  function applyThemeNow(): void {
    applyMd3Theme(resolveSeedColor(seed.value), isDark.value, amoledDark.value)
  }

  function applyUiFontNow(): void {
    if (typeof document === 'undefined') return
    activateSystemFontStyle(uiFont.value)
    const stack = resolveUiFontStack(uiFont.value)
    if (stack) {
      document.documentElement.style.setProperty('--font-sans', stack)
    } else {
      document.documentElement.style.removeProperty('--font-sans')
    }
  }

  watch(
    [mode, seed, amoledDark, isDark],
    () => {
      applyThemeNow()
      writeStored({
        theme_mode: mode.value,
        theme_seed: seed.value,
        amoled_dark: amoledDark.value,
      })
    },
    { immediate: true },
  )

  watch(
    appIcon,
    (next) => {
      applyDocumentFavicon(next)
      writeStored({ app_icon: next })
    },
    { immediate: true },
  )

  watch(
    [uiFont, uploadedFonts, clientSystemFonts, hostSystemFonts],
    () => {
      applyUiFontNow()
    },
    { immediate: true },
  )

  watch(uiFont, (next) => {
    writeStored({ ui_font: next })
  })

  watch(showNavLabels, (next) => {
    writeStored({ show_nav_labels: next })
  })

  watch(showTitleSuffix, (next) => {
    writeStored({ show_title_suffix: next })
  })

  function hydratePreferences(prefs: Partial<StoredThemePrefs>): void {
    hydrating = true
    try {
      if (prefs.theme_mode !== undefined) {
        mode.value = normalizeThemeMode(prefs.theme_mode)
      }
      if (prefs.theme_seed !== undefined) {
        seed.value = resolveSeedColor(prefs.theme_seed) ?? DEFAULT_SEED_COLOR
      }
      if (typeof prefs.amoled_dark === 'boolean') {
        amoledDark.value = prefs.amoled_dark
      }
      if (prefs.app_icon !== undefined) {
        appIcon.value = normalizeAppIcon(prefs.app_icon)
      }
      if (typeof prefs.ui_font === 'string') {
        uiFont.value = prefs.ui_font.trim()
      }
      if (typeof prefs.show_nav_labels === 'boolean') {
        showNavLabels.value = prefs.show_nav_labels
      }
      if (typeof prefs.show_title_suffix === 'boolean') {
        showTitleSuffix.value = prefs.show_title_suffix
      }
      applyThemeNow()
      applyDocumentFavicon(appIcon.value)
      applyUiFontNow()
      try {
        const current = readStored()
        localStorage.setItem(
          STORAGE_KEY,
          JSON.stringify({
            ...current,
            theme_mode: mode.value,
            theme_seed: seed.value,
            amoled_dark: amoledDark.value,
            app_icon: appIcon.value,
            ui_font: uiFont.value,
            show_nav_labels: showNavLabels.value,
            show_title_suffix: showTitleSuffix.value,
            ...(typeof prefs.language === 'string' ? { language: prefs.language } : {}),
          }),
        )
      } catch {
        // ignore
      }
    } finally {
      hydrating = false
    }
  }

  function setMode(next: ThemeMode): void {
    mode.value = normalizeThemeMode(next)
  }

  function setSeed(hex: string): void {
    seed.value = resolveSeedColor(hex) ?? DEFAULT_SEED_COLOR
  }

  function setAmoledDark(enabled: boolean): void {
    amoledDark.value = enabled
  }

  function setAppIcon(next: string, syncNative = true): void {
    const normalized = normalizeAppIcon(next)
    appIcon.value = normalized
    if (syncNative && nativeIconSync) {
      void Promise.resolve(nativeIconSync(normalized)).catch(() => {})
    }
  }

  function setUiFont(next: string): void {
    uiFont.value = next.trim()
  }

  function setShowNavLabels(enabled: boolean): void {
    showNavLabels.value = enabled
  }

  function setShowTitleSuffix(enabled: boolean): void {
    showTitleSuffix.value = enabled
  }

  function setLanguage(lang: string): void {
    writeStored({ language: lang })
  }

  return {
    mode,
    seed,
    amoledDark,
    appIcon,
    appIconSrc,
    uiFont,
    showNavLabels,
    showTitleSuffix,
    isDark,
    hydratePreferences,
    setMode,
    setSeed,
    setAmoledDark,
    setAppIcon,
    setUiFont,
    setShowNavLabels,
    setShowTitleSuffix,
    setLanguage,
  }
})
