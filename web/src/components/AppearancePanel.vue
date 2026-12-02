<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuTrash2, LuUpload } from 'vue-icons-plus/lu'
import { Badge, Button, Card, Select, Separator, Switch } from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { THEME_ACCENTS, useThemeStore } from '@/stores/theme'
import { APP_ICON_PRESETS } from '@/theme/appIcons'
import {
  deleteServerFont,
  loadServerFonts,
  resolveUiFontStack,
  uploadedFonts,
  uploadServerFont,
} from '@/theme/customFonts'
import type { ThemeMode } from '@/theme/shadcn'

const { t, locale } = useI18n()
const theme = useThemeStore()
const auth = useAuthStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const uploadingFont = ref(false)
const fileInputRef = ref<HTMLInputElement | null>(null)

onMounted(() => {
  void loadServerFonts()
})

function syncPrefsToServer(): void {
  if (!auth.user) return
  void auth
    .updateMe({
      preferences: {
        ...auth.user.preferences,
        theme_mode: theme.mode,
        theme_seed: theme.accent,
        amoled_dark: false,
        language: String(locale.value),
        app_icon: theme.appIcon,
        ui_font: theme.uiFont,
        show_title_suffix: theme.showTitleSuffix,
      },
    })
    .catch(() => {})
}

const modeOptions = computed(() => [
  { value: 'system', label: t('settings.modeSystem') },
  { value: 'light', label: t('settings.modeLight') },
  { value: 'dark', label: t('settings.modeDark') },
])

const languageOptions = [
  { value: 'zh-CN', label: '简体中文' },
  { value: 'en-US', label: 'English' },
]

const appIconOptions = computed(() =>
  APP_ICON_PRESETS.map((preset) => ({
    value: preset.id,
    label: t(preset.labelKey),
    iconSrc: preset.src,
  })),
)

const accentOptions = computed(() =>
  THEME_ACCENTS.map((preset) => ({
    value: preset.id,
    label: t(preset.labelKey),
    colorSwatch: preset.swatch,
  })),
)

const uiFontOptions = computed(() => [
  {
    value: '',
    label: t('settings.appFontDefault'),
    previewFont: resolveUiFontStack('') ?? undefined,
  },
  {
    value: 'serif',
    label: t('settings.appFontSerif'),
    previewFont: resolveUiFontStack('serif') ?? undefined,
  },
  {
    value: 'mono',
    label: t('settings.appFontMono'),
    previewFont: resolveUiFontStack('mono') ?? undefined,
  },
  ...uploadedFonts.value.map((f) => ({
    value: `font:${f.id}`,
    label: f.name,
    badge: f.format.toUpperCase(),
    previewFont: resolveUiFontStack(`font:${f.id}`) ?? undefined,
  })),
])

function onModeChange(val: string): void {
  if (val === 'system' || val === 'light' || val === 'dark') {
    theme.setMode(val as ThemeMode)
    syncPrefsToServer()
  }
}

function onLocaleChange(val: string): void {
  if (val === 'zh-CN' || val === 'en-US') {
    locale.value = val
    theme.setLanguage(val)
    syncPrefsToServer()
  }
}

function onUiFontChange(val: string): void {
  theme.setUiFont(val)
  syncPrefsToServer()
}

function onNavLabelsToggle(checked: boolean): void {
  theme.setShowNavLabels(checked)
}

function onTitleSuffixToggle(checked: boolean): void {
  theme.setShowTitleSuffix(checked)
  syncPrefsToServer()
}

function onAppIconChange(id: string): void {
  theme.setAppIcon(id)
  syncPrefsToServer()
}

function onAccentChange(id: string): void {
  if (id) {
    theme.setAccent(id)
    syncPrefsToServer()
  }
}

function triggerFontUpload(): void {
  fileInputRef.value?.click()
}

async function onFontFileSelected(ev: Event): Promise<void> {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  uploadingFont.value = true
  try {
    const added = await uploadServerFont(file)
    theme.setUiFont(`font:${added.id}`)
    syncPrefsToServer()
    snackbar.show(t('settings.fontUploaded'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    uploadingFont.value = false
  }
}

async function handleDeleteFont(id: string, name: string): Promise<void> {
  const ok = await confirm.ask({
    title: t('common.delete'),
    message: `确定删除字体「${name}」吗？`,
    confirmText: t('common.delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await deleteServerFont(id)
    if (theme.uiFont === `font:${id}`) {
      theme.setUiFont('')
      syncPrefsToServer()
    }
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

function formatBytes(n: number): string {
  if (n < 1024) return `${n} B`
  if (n < 1024 * 1024) return `${(n / 1024).toFixed(1)} KB`
  return `${(n / (1024 * 1024)).toFixed(2)} MB`
}
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Core Appearance Settings -->
    <Card class="p-5 flex flex-col gap-5">
      <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
        <Select
          :model-value="theme.mode"
          :label="t('settings.themeMode')"
          :options="modeOptions"
          @update:model-value="onModeChange"
        />
        <Select
          :model-value="String(locale)"
          :label="t('settings.language')"
          :options="languageOptions"
          @update:model-value="onLocaleChange"
        />
        <Select
          :model-value="theme.uiFont"
          :label="t('settings.appFont')"
          searchable
          :search-placeholder="t('settings.searchFonts')"
          :options="uiFontOptions"
          @update:model-value="onUiFontChange"
        />
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
        <Select
          :model-value="theme.appIcon"
          :label="t('settings.appIcon')"
          :options="appIconOptions"
          @update:model-value="onAppIconChange"
        />
        <Select
          :model-value="theme.accent"
          :label="t('settings.seedColor')"
          :options="accentOptions"
          @update:model-value="onAccentChange"
        />
      </div>

      <Separator />

      <div class="flex flex-col gap-4">
        <div class="flex items-center justify-between gap-4">
          <div class="flex flex-col gap-0.5 min-w-0">
            <span class="text-sm font-medium text-foreground">{{ t('settings.showNavLabels') }}</span>
            <span class="text-xs text-muted-foreground">{{ t('settings.showNavLabelsHint') }}</span>
          </div>
          <Switch :model-value="theme.showNavLabels" @update:model-value="onNavLabelsToggle" />
        </div>

        <div class="flex items-center justify-between gap-4">
          <div class="flex flex-col gap-0.5 min-w-0">
            <span class="text-sm font-medium text-foreground">{{ t('settings.showTitleSuffix') }}</span>
            <span class="text-xs text-muted-foreground">{{ t('settings.showTitleSuffixHint') }}</span>
          </div>
          <Switch :model-value="theme.showTitleSuffix" @update:model-value="onTitleSuffixToggle" />
        </div>
      </div>
    </Card>

    <!-- Custom Fonts Card -->
    <Card class="p-5 flex flex-col gap-4">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <div class="min-w-0">
          <div class="text-sm font-semibold text-foreground">{{ t('settings.customFonts') }}</div>
          <div class="text-xs text-muted-foreground mt-0.5">{{ t('settings.customFontsHint') }}</div>
        </div>
        <Button variant="secondary" size="sm" :disabled="uploadingFont" @click="triggerFontUpload">
          <LuUpload class="size-3.5" />
          {{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}
        </Button>
        <input
          ref="fileInputRef"
          type="file"
          accept=".ttf,.otf,.woff,.woff2"
          class="hidden"
          @change="onFontFileSelected"
        />
      </div>

      <div v-if="uploadedFonts.length" class="flex flex-col gap-2">
        <div
          v-for="f in uploadedFonts"
          :key="f.id"
          class="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/40 px-3.5 py-2.5"
        >
          <div class="min-w-0 flex-1">
            <div
              class="text-sm font-medium text-foreground truncate"
              :style="{ fontFamily: resolveUiFontStack(`font:${f.id}`) ?? undefined }"
            >
              {{ f.name }}
            </div>
            <div class="flex items-center gap-1.5 mt-1">
              <Badge variant="outline" class="text-[10px] px-1.5 py-0">
                {{ f.format.toUpperCase() }}
              </Badge>
              <span class="text-xs text-muted-foreground">{{ formatBytes(f.size_bytes) }}</span>
            </div>
          </div>
          <Button
            variant="ghost"
            size="icon-sm"
            :title="t('common.delete')"
            :aria-label="t('common.delete')"
            @click="handleDeleteFont(f.id, f.name)"
          >
            <LuTrash2 class="size-4 text-destructive" />
          </Button>
        </div>
      </div>
    </Card>
  </div>
</template>
