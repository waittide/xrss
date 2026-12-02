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
  applyShadcnTheme,
  DEFAULT_THEME_ACCENT,
  normalizeThemeMode,
  resolveThemeAccent,
  THEME_ACCENTS,
  type ThemeAccentId,
  type ThemeMode,
} from '@/theme/shadcn'

export { THEME_ACCENTS }

const STORAGE_KEY = 'xrss.preferences'

export interface StoredThemePrefs {
  theme_mode?: ThemeMode
  theme_seed?: string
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
  const accent = ref<ThemeAccentId>(resolveThemeAccent(initial.theme_seed))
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
    applyShadcnTheme(accent.value, isDark.value)
  }

  function applyUiFontNow(): void {
    if (typeof document === 'undefined') return
    activateSystemFontStyle(uiFont.value)
    const stack = resolveUiFontStack(uiFont.value)
    if (stack) {
      document.documentElement.style.setProperty('--app-font-sans', stack)
    } else {
      document.documentElement.style.removeProperty('--app-font-sans')
    }
  }

  watch(
    [mode, accent, isDark],
    () => {
      applyThemeNow()
      writeStored({
        theme_mode: mode.value,
        theme_seed: accent.value,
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
        accent.value = resolveThemeAccent(prefs.theme_seed)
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
            theme_seed: accent.value,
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

  function setAccent(next: string): void {
    accent.value = resolveThemeAccent(next) ?? DEFAULT_THEME_ACCENT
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
    accent,
    seed: accent,
    appIcon,
    appIconSrc,
    uiFont,
    showNavLabels,
    showTitleSuffix,
    isDark,
    hydratePreferences,
    setMode,
    setAccent,
    setSeed: setAccent,
    setAppIcon,
    setUiFont,
    setShowNavLabels,
    setShowTitleSuffix,
    setLanguage,
  }
})
