import { computed, ref, watch } from 'vue'
import { defineStore } from 'pinia'
import {
  applyMd3Theme,
  DEFAULT_SEED_COLOR,
  normalizeThemeMode,
  resolveSeedColor,
  type ThemeMode,
} from '@/theme/md3'

export const SEED_PRESETS = [
  { name: 'Cobalt', hex: '#0b57d0' },
  { name: 'ReadYou Teal', hex: '#006a6a' },
  { name: 'Forest', hex: '#1b6d3f' },
  { name: 'Lavender', hex: '#6750a4' },
  { name: 'Terracotta', hex: '#a83c26' },
  { name: 'Amber', hex: '#8f5400' },
  { name: 'Rose', hex: '#9c3663' },
] as const

const STORAGE_KEY = 'xrss.preferences'

interface StoredThemePrefs {
  theme_mode?: ThemeMode
  theme_seed?: string
  amoled_dark?: boolean
  language?: string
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
}

export const useThemeStore = defineStore('theme', () => {
  const initial = readStored()
  const mode = ref<ThemeMode>(normalizeThemeMode(initial.theme_mode))
  const seed = ref<string>(resolveSeedColor(initial.theme_seed) ?? DEFAULT_SEED_COLOR)
  const amoledDark = ref<boolean>(Boolean(initial.amoled_dark))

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

  function applyNow(): void {
    applyMd3Theme(resolveSeedColor(seed.value), isDark.value, amoledDark.value)
  }

  watch([mode, seed, amoledDark, isDark], () => {
    applyNow()
    writeStored({
      theme_mode: mode.value,
      theme_seed: seed.value,
      amoled_dark: amoledDark.value,
    })
  }, { immediate: true })

  function setMode(next: ThemeMode): void {
    mode.value = normalizeThemeMode(next)
  }

  function setSeed(hex: string): void {
    seed.value = resolveSeedColor(hex) ?? DEFAULT_SEED_COLOR
  }

  function setAmoledDark(enabled: boolean): void {
    amoledDark.value = enabled
  }

  function setLanguage(lang: string): void {
    writeStored({ language: lang })
  }

  return {
    mode,
    seed,
    amoledDark,
    isDark,
    setMode,
    setSeed,
    setAmoledDark,
    setLanguage,
  }
})
