<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuTrash2, LuUpload } from 'vue-icons-plus/lu'
import { MdColorPicker, MdSelect } from '@/components/ui'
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
        theme_seed: theme.seed,
        amoled_dark: theme.amoledDark,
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

const seedColorOptions = computed(() => {
  const presets = SEED_PRESETS.map((preset) => ({
    value: preset.hex,
    label: t(preset.labelKey),
    colorSwatch: preset.hex,
  }))
  const current = theme.seed.toLowerCase()
  const matched = presets.some((p) => p.value.toLowerCase() === current)
  if (!matched && theme.seed) {
    return [
      {
        value: theme.seed,
        label: `${t('settings.seedCustom')} (${theme.seed})`,
        colorSwatch: theme.seed,
      },
      ...presets,
    ]
  }
  return presets
})

const selectedSeedOptionValue = computed(() => {
  const current = theme.seed.toLowerCase()
  const match = SEED_PRESETS.find((p) => p.hex.toLowerCase() === current)
  return match ? match.hex : theme.seed
})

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

function onAmoledToggle(ev: Event): void {
  const checked = Boolean((ev.target as { checked?: boolean }).checked)
  theme.setAmoledDark(checked)
  syncPrefsToServer()
}

function onNavLabelsToggle(ev: Event): void {
  const checked = Boolean((ev.target as { checked?: boolean }).checked)
  theme.setShowNavLabels(checked)
}

function onTitleSuffixToggle(ev: Event): void {
  const checked = Boolean((ev.target as { checked?: boolean }).checked)
  theme.setShowTitleSuffix(checked)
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
</script>

<template>
  <div class="appearance-panel">
    <!-- Mode, Language, Font, Icon & Theme Color -->
    <m3e-card variant="filled" class="panel-card">
      <div slot="content" class="card-body">
        <div class="grid-3">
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

        <div class="grid-2">
          <MdSelect
            :model-value="theme.appIcon"
            :label="t('settings.appIcon')"
            :options="appIconOptions"
            @update:model-value="onAppIconChange"
          />

          <div class="seed-row">
            <MdSelect
              class="seed-select"
              :model-value="selectedSeedOptionValue"
              :label="t('settings.seedColor')"
              :options="seedColorOptions"
              @update:model-value="onSeedChange"
            />
            <MdColorPicker
              :model-value="theme.seed"
              :label="t('settings.customSeed')"
              @update:model-value="onSeedChange"
            />
          </div>
        </div>

        <m3e-divider />

        <div class="switches-stack">
          <label class="switch-row">
            <span class="switch-text">
              <span class="md-body-large switch-title">{{ t('settings.amoledDark') }}</span>
              <span class="md-body-small switch-desc">{{ t('settings.amoledHint') }}</span>
            </span>
            <m3e-switch
              icons="selected"
              :checked="theme.amoledDark"
              @change="onAmoledToggle"
            />
          </label>

          <label class="switch-row">
            <span class="switch-text">
              <span class="md-body-large switch-title">{{ t('settings.showNavLabels') }}</span>
              <span class="md-body-small switch-desc">{{ t('settings.showNavLabelsHint') }}</span>
            </span>
            <m3e-switch
              icons="selected"
              :checked="theme.showNavLabels"
              @change="onNavLabelsToggle"
            />
          </label>

          <label class="switch-row">
            <span class="switch-text">
              <span class="md-body-large switch-title">{{ t('settings.showTitleSuffix') }}</span>
              <span class="md-body-small switch-desc">{{ t('settings.showTitleSuffixHint') }}</span>
            </span>
            <m3e-switch
              icons="selected"
              :checked="theme.showTitleSuffix"
              @change="onTitleSuffixToggle"
            />
          </label>
        </div>
      </div>
    </m3e-card>

    <!-- Custom Server Fonts Management -->
    <m3e-card v-if="auth.isAdmin || uploadedFonts.length" variant="filled" class="panel-card">
      <div slot="content" class="card-body">
        <div class="fonts-header">
          <div>
            <h3 class="md-title-medium fonts-title">{{ t('settings.customFonts') }}</h3>
            <p class="md-body-small fonts-hint">{{ t('settings.fontHint') }}</p>
          </div>
          <template v-if="auth.isAdmin">
            <m3e-button
              variant="tonal"
              size="small"
              :disabled="uploadingFont"
              @click="triggerFontUpload"
            >
              <LuUpload slot="icon" class="icon-sm" />
              {{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}
            </m3e-button>
            <input
              ref="fileInputRef"
              type="file"
              accept="*/*"
              class="hidden-file"
              @change="onFontFileSelected"
            />
          </template>
        </div>

        <div v-if="uploadedFonts.length" class="fonts-list">
          <div v-for="f in uploadedFonts" :key="f.id" class="font-item">
            <div class="font-meta">
              <div
                class="md-body-medium font-name"
                :style="{ fontFamily: resolveUiFontStack(`font:${f.id}`) ?? undefined }"
              >
                {{ f.name }}
              </div>
              <div class="md-label-small font-info">
                {{ f.format.toUpperCase() }} · {{ Math.max(1, Math.round(f.size_bytes / 1024)) }} KB
              </div>
            </div>
            <m3e-icon-button
              v-if="auth.isAdmin"
              :title="t('common.delete')"
              :aria-label="t('common.delete')"
              @click="handleDeleteFont(f.id, f.name)"
            >
              <LuTrash2 class="icon-sm icon-danger" />
            </m3e-icon-button>
          </div>
        </div>
      </div>
    </m3e-card>
  </div>
</template>

<style scoped>
.appearance-panel {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.panel-card {
  width: 100%;
  --m3e-filled-card-container-color: var(--md-sys-color-surface-container-low);
}

.card-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding: 0.5rem;
}

.grid-3 {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
}

@media (min-width: 600px) {
  .grid-3 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

@media (min-width: 1200px) {
  .grid-3 {
    grid-template-columns: repeat(3, minmax(0, 1fr));
  }
}

.grid-2 {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
  align-items: center;
}

@media (min-width: 1200px) {
  .grid-2 {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.seed-row {
  display: flex;
  align-items: center;
  gap: 0.625rem;
  min-width: 0;
}

.seed-select {
  flex: 1;
  min-width: 0;
}

.switches-stack {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  cursor: pointer;
  user-select: none;
}

.switch-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.switch-title {
  color: var(--md-sys-color-on-surface);
}

.switch-desc {
  color: var(--md-sys-color-on-surface-variant);
}

.fonts-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.fonts-title {
  color: var(--md-sys-color-on-surface);
}

.fonts-hint {
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 0.125rem;
}

.hidden-file {
  display: none;
}

.fonts-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.font-item {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  padding: 0.625rem 0.875rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container);
}

.font-meta {
  min-width: 0;
  flex: 1;
}

.font-name {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.font-info {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.icon-sm {
  width: 1rem;
  height: 1rem;
}

.icon-danger {
  color: var(--md-sys-color-error);
}
</style>
