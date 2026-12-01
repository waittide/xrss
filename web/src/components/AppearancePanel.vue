<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuCheck, LuTrash2, LuUpload } from 'vue-icons-plus/lu'
import {
  MdCard,
  MdColorPicker,
  MdIconButton,
  MdSelect,
  MdSwitch,
} from '@/components/ui'
import { useAuthStore } from '@/stores/auth'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { SEED_PRESETS, useThemeStore } from '@/stores/theme'
import { APP_ICON_PRESETS } from '@/theme/appIcons'
import {
  deleteServerFont,
  loadServerFonts,
  resolveUiFontStack,
  uploadedFonts,
  uploadServerFont,
} from '@/theme/customFonts'
import type { ThemeMode } from '@/theme/md3'

const { t, locale } = useI18n()
const theme = useThemeStore()
const auth = useAuthStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const uploadingFont = ref(false)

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
        theme_seed: theme.seed,
        amoled_dark: theme.amoledDark,
        language: String(locale.value),
        app_icon: theme.appIcon,
        ui_font: theme.uiFont,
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

function onAmoledChange(val: boolean): void {
  theme.setAmoledDark(val)
  syncPrefsToServer()
}

function onAppIconChange(id: string): void {
  theme.setAppIcon(id)
  syncPrefsToServer()
}

function onSeedChange(hex: string): void {
  if (hex) {
    theme.setSeed(hex)
    syncPrefsToServer()
  }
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
</script>

<template>
  <div class="flex flex-col gap-4">
    <!-- Mode, Language & App Font -->
    <MdCard variant="filled" padding="lg" class="flex flex-col gap-4">
      <div class="grid grid-cols-1 sm:grid-cols-3 gap-4">
        <MdSelect
          :model-value="theme.mode"
          :label="t('settings.themeMode')"
          :options="modeOptions"
          @update:model-value="onModeChange"
        />

        <MdSelect
          :model-value="String(locale)"
          :label="t('settings.language')"
          :options="languageOptions"
          @update:model-value="onLocaleChange"
        />

        <MdSelect
          :model-value="theme.uiFont"
          :label="t('settings.appFont')"
          searchable
          :search-placeholder="t('settings.searchFonts')"
          :options="uiFontOptions"
          @update:model-value="onUiFontChange"
        />
      </div>

      <MdSwitch
        :model-value="theme.amoledDark"
        :label="t('settings.amoledDark')"
        :description="t('settings.amoledHint')"
        @update:model-value="onAmoledChange"
      />

      <MdSwitch
        :model-value="theme.showNavLabels"
        :label="t('settings.showNavLabels')"
        :description="t('settings.showNavLabelsHint')"
        @update:model-value="theme.setShowNavLabels"
      />
    </MdCard>

    <!-- App Icon Picker -->
    <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
      <h3 class="text-title-medium text-on-surface">{{ t('settings.appIcon') }}</h3>
      <div class="grid grid-cols-2 sm:grid-cols-4 gap-3">
        <button
          v-for="preset in APP_ICON_PRESETS"
          :key="preset.id"
          type="button"
          class="flex items-center gap-3 p-3 rounded-corner-lg border transition-colors cursor-pointer text-left"
          :class="
            theme.appIcon === preset.id
              ? 'bg-secondary-container/75 border-primary text-on-secondary-container'
              : 'bg-surface-container-low border-outline-variant/40 text-on-surface hover:bg-surface-container-high'
          "
          @click="onAppIconChange(preset.id)"
        >
          <img
            :src="preset.src"
            :alt="t(preset.labelKey)"
            class="size-10 rounded-corner-md shrink-0 shadow-elevation-1"
          />
          <span class="text-label-large font-medium truncate flex-1">{{ t(preset.labelKey) }}</span>
          <LuCheck v-if="theme.appIcon === preset.id" class="size-4 text-primary shrink-0" />
        </button>
      </div>
    </MdCard>

    <!-- Dynamic Seed Color -->
    <MdCard variant="filled" padding="lg">
      <h3 class="text-title-medium text-on-surface mb-3">{{ t('settings.seedColor') }}</h3>
      <div class="flex flex-wrap items-center gap-3">
        <button
          v-for="preset in SEED_PRESETS"
          :key="preset.hex"
          type="button"
          :title="preset.name"
          class="size-11 rounded-corner-full flex items-center justify-center transition-transform hover:scale-105 cursor-pointer border-2"
          :class="
            theme.seed.toLowerCase() === preset.hex.toLowerCase()
              ? 'border-on-surface scale-105'
              : 'border-transparent'
          "
          :style="{ backgroundColor: preset.hex }"
          @click="onSeedChange(preset.hex)"
        >
          <LuCheck
            v-if="theme.seed.toLowerCase() === preset.hex.toLowerCase()"
            class="size-5 text-white"
          />
        </button>

        <MdColorPicker
          :model-value="theme.seed"
          :label="t('settings.customSeed')"
          @update:model-value="onSeedChange"
        />
      </div>
    </MdCard>

    <!-- Custom Server Fonts Management -->
    <MdCard v-if="auth.isAdmin || uploadedFonts.length" variant="filled" padding="lg" class="flex flex-col gap-3">
      <div class="flex flex-wrap items-center justify-between gap-2">
        <div>
          <h3 class="text-title-medium text-on-surface">{{ t('settings.customFonts') }}</h3>
          <p class="text-body-small text-on-surface-variant mt-0.5">{{ t('settings.fontHint') }}</p>
        </div>
        <label
          v-if="auth.isAdmin"
          class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-large hover:brightness-95 cursor-pointer shrink-0"
          :class="uploadingFont ? 'opacity-60 pointer-events-none' : ''"
        >
          <LuUpload class="size-4" />
          <span>{{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}</span>
          <input
            type="file"
            accept=".ttf,.otf,.woff,.woff2"
            class="hidden"
            @change="onFontFileSelected"
          />
        </label>
      </div>

      <div v-if="uploadedFonts.length" class="flex flex-col gap-2">
        <div
          v-for="f in uploadedFonts"
          :key="f.id"
          class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-low"
        >
          <div class="min-w-0">
            <div
              class="text-body-medium text-on-surface truncate"
              :style="{ fontFamily: resolveUiFontStack(`font:${f.id}`) ?? undefined }"
            >
              {{ f.name }}
            </div>
            <div class="text-label-small text-on-surface-variant truncate">
              {{ f.format.toUpperCase() }} · {{ Math.max(1, Math.round(f.size_bytes / 1024)) }} KB
            </div>
          </div>
          <MdIconButton
            v-if="auth.isAdmin"
            :title="t('common.delete')"
            @click="handleDeleteFont(f.id, f.name)"
          >
            <LuTrash2 class="size-4 text-error" />
          </MdIconButton>
        </div>
      </div>
    </MdCard>
  </div>
</template>
