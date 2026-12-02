<script setup lang="ts">
import { computed, ref, type Component } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  LuArrowLeft,
  LuCheck,
  LuChevronRight,
  LuInfo,
  LuPalette,
  LuPencil,
  LuPlus,
  LuTrash2,
  LuType,
  LuUpload,
  LuUsers,
} from 'vue-icons-plus/lu'
import { MdColorPicker, MdSelect, MdTextField } from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { SEED_PRESETS, useThemeStore } from '@/stores/theme'
import { APP_ICON_PRESETS } from '@/theme/appIcons'
import { uploadedFonts } from '@/theme/customFonts'
import type { ThemeMode } from '@/theme/md3'
import { clientApi, type PublicAccountDto } from '../api'
import {
  buildReaderFontOptions,
  buildUiFontOptions,
  resolveReaderFontFamily,
  useClientStore,
  type ReaderFontFamily,
  type ReaderWidth,
} from '../stores/client'
import { applyBionicReading } from '../utils/reading'

const props = withDefaults(
  defineProps<{
    inDetail?: boolean
  }>(),
  {
    inDetail: false,
  },
)

const emit = defineEmits<{
  back: []
  addAccount: []
  'update:inDetail': [value: boolean]
}>()

const { t, locale } = useI18n()
const client = useClientStore()
const theme = useThemeStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

type SettingsSection = 'appearance' | 'reading' | 'users' | 'about'

interface SectionDef {
  id: SettingsSection
  labelKey: string
  icon: Component
}

const SECTIONS: SectionDef[] = [
  { id: 'appearance', labelKey: 'settings.tabAppearance', icon: LuPalette },
  { id: 'reading', labelKey: 'settings.tabReading', icon: LuType },
  { id: 'users', labelKey: 'settings.tabUsers', icon: LuUsers },
  { id: 'about', labelKey: 'settings.tabOverview', icon: LuInfo },
]

const activeSection = ref<SettingsSection>('appearance')
const mobileInDetail = computed({
  get: () => props.inDetail,
  set: (v: boolean) => emit('update:inDetail', v),
})
const isScrolled = ref(false)
const uiFontFileRef = ref<HTMLInputElement | null>(null)
const readingFontFileRef = ref<HTMLInputElement | null>(null)

const activeSectionDef = computed(
  () => SECTIONS.find((s) => s.id === activeSection.value) ?? SECTIONS[0]!,
)

function onContentScroll(ev: Event): void {
  const el = ev.target as HTMLElement | null
  if (!el || typeof el.scrollTop !== 'number') return
  isScrolled.value = el.scrollTop > 4
}

function selectSection(id: SettingsSection): void {
  activeSection.value = id
  mobileInDetail.value = true
  isScrolled.value = false
}

function handleHeaderBack(): void {
  const isStacked =
    typeof window !== 'undefined' && window.matchMedia('(max-width: 839.98px)').matches
  if (isStacked && mobileInDetail.value) {
    mobileInDetail.value = false
    isScrolled.value = false
    return
  }
  emit('back')
}

const uploadingFont = ref(false)
const renamingAccount = ref<PublicAccountDto | null>(null)
const renameDraft = ref('')
const savingRename = ref(false)

const renameDraftError = computed(() => {
  if (!renamingAccount.value) return ''
  const trimmed = renameDraft.value.trim()
  if (!trimmed) return '账户名称不能为空'
  if (trimmed.length > 60) return '账户名称不能超过 60 个字符'
  if (client.isAccountNameTaken(trimmed, renamingAccount.value.id)) {
    return `账户名称「${trimmed}」已存在`
  }
  return ''
})

function openRenameAccount(acc: PublicAccountDto): void {
  renamingAccount.value = acc
  renameDraft.value = acc.name
}

async function submitRenameAccount(): Promise<void> {
  if (!renamingAccount.value || renameDraftError.value) return
  savingRename.value = true
  try {
    const updated = await client.renameAccount(renamingAccount.value.id, renameDraft.value)
    snackbar.show(`已重命名为「${updated.name}」`)
    renamingAccount.value = null
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingRename.value = false
  }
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

const uiFontOptions = computed(() => buildUiFontOptions(client.systemFonts))
const fontOptions = computed(() => buildReaderFontOptions(client.systemFonts))

const widthOptions = [
  { value: 'narrow', label: '紧凑 (600px)' },
  { value: 'normal', label: '标准 (720px)' },
  { value: 'wide', label: '宽幅 (880px)' },
]

const previewStyle = computed(() => ({
  fontFamily: resolveReaderFontFamily(client.readerPrefs.fontFamily),
  fontSize: `${client.readerPrefs.fontSize}px`,
  lineHeight: String(client.readerPrefs.lineHeight),
}))

const previewBodyHtml = computed(() => {
  const sample =
    '<p>Material Design 3 emphasizes calm typography, comfortable spacing, and clear hierarchy for effortless long-form reading. 良好的排版与行距能让每日信息流阅读更加专注与愉悦。</p>'
  return client.readerPrefs.bionicReading ? applyBionicReading(sample) : sample
})

function onModeChange(val: string): void {
  if (val === 'system' || val === 'light' || val === 'dark') {
    theme.setMode(val as ThemeMode)
  }
}

function onLocaleChange(val: string): void {
  if (val === 'zh-CN' || val === 'en-US') {
    locale.value = val
    theme.setLanguage(val)
  }
}

function onSelectAppIcon(id: string): void {
  theme.setAppIcon(id)
  const labelKey = APP_ICON_PRESETS.find((p) => p.id === id)?.labelKey
  const label = labelKey ? t(labelKey) : id
  snackbar.show(`已切换应用图标为「${label}」（移动端退至后台后生效）`)
}

function readSliderNum(ev: Event, fallback: number): number {
  const v = Number((ev.target as { value?: number }).value)
  return Number.isFinite(v) ? v : fallback
}

function readChecked(ev: Event): boolean {
  return Boolean((ev.target as { checked?: boolean }).checked)
}

async function onFontFileSelected(ev: Event, target: 'ui' | 'reading' = 'ui'): Promise<void> {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  uploadingFont.value = true
  try {
    const added = await client.uploadCustomFont(file)
    const token = `font:${added.id}`
    if (target === 'reading') {
      client.readerPrefs.fontFamily = token
      snackbar.show(`已导入并设为正文字体：${added.name}`)
    } else {
      theme.setUiFont(token)
      snackbar.show(`已导入并设为界面字体：${added.name}`)
    }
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
    await client.deleteCustomFont(id)
    if (theme.uiFont === `font:${id}`) {
      theme.setUiFont('')
    }
    if (client.readerPrefs.fontFamily === `font:${id}`) {
      client.readerPrefs.fontFamily = 'sans'
    }
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function selectAccount(acc: PublicAccountDto): Promise<void> {
  if (client.activeAccountId === acc.id) return
  try {
    await client.selectAccount(acc.id)
    snackbar.show(`已切换至「${acc.name}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function removeAccount(acc: PublicAccountDto): Promise<void> {
  const ok = await confirm.ask({
    title: '移除账户',
    message: `确定要移除同步账户「${acc.name}」吗？`,
    confirmText: '移除',
    danger: true,
  })
  if (!ok) return
  try {
    await clientApi.deleteAccount(acc.id)
    await client.reloadAccounts()
    if (client.activeAccountId === acc.id) {
      await client.selectAccount('local')
    }
    snackbar.show('账户已移除')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}
</script>

<template>
  <section class="settings-page">
    <header class="compact-header" :class="{ 'is-scrolled': isScrolled }">
      <div class="compact-header-inner">
        <m3e-icon-button
          :title="t('common.back')"
          :aria-label="t('common.back')"
          @click="handleHeaderBack"
        >
          <LuArrowLeft class="icon-md" />
        </m3e-icon-button>
        <span class="md-title-large compact-title">
          {{ mobileInDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
        </span>
      </div>
    </header>

    <div class="settings-scroll" @scroll.capture="onContentScroll">
      <div class="settings-container">
        <div class="settings-layout">
          <!-- Left List Navigation -->
          <nav
            :aria-label="t('settings.title')"
            class="settings-nav"
            :class="{ 'is-hidden-compact': mobileInDetail }"
          >
            <!-- Compact list -->
            <div class="compact-nav-list">
              <button
                v-for="item in SECTIONS"
                :key="`mobile-${item.id}`"
                type="button"
                class="compact-nav-row"
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="icon-md is-primary" aria-hidden="true" />
                <span class="md-body-large nav-label">{{ t(item.labelKey) }}</span>
                <LuChevronRight class="icon-sm nav-arrow" aria-hidden="true" />
              </button>
            </div>

            <!-- Expanded pill list -->
            <div class="expanded-nav-list">
              <button
                v-for="item in SECTIONS"
                :key="item.id"
                type="button"
                :aria-current="activeSection === item.id ? 'page' : undefined"
                class="expanded-nav-btn md-label-large"
                :class="{ 'is-active': activeSection === item.id }"
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="icon-sm" />
                <span class="nav-label">{{ t(item.labelKey) }}</span>
              </button>
            </div>
          </nav>

          <!-- Right Detail Pane -->
          <div class="settings-detail" :class="{ 'is-visible-compact': mobileInDetail }">
            <!-- 1. Appearance -->
            <template v-if="activeSection === 'appearance'">
              <m3e-card variant="filled" class="settings-card">
                <div slot="content" class="card-stack">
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
                      @update:model-value="theme.setUiFont"
                    />
                  </div>

                  <div class="grid-2">
                    <MdSelect
                      :model-value="theme.appIcon"
                      :label="t('settings.appIcon')"
                      :options="appIconOptions"
                      @update:model-value="onSelectAppIcon"
                    />
                    <div class="seed-row">
                      <MdSelect
                        class="flex-1"
                        :model-value="selectedSeedOptionValue"
                        :label="t('settings.seedColor')"
                        :options="seedColorOptions"
                        @update:model-value="(hex) => hex && theme.setSeed(hex)"
                      />
                      <MdColorPicker
                        :model-value="theme.seed"
                        :label="t('settings.customSeed')"
                        @update:model-value="(hex) => hex && theme.setSeed(hex)"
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
                        @change="(e: Event) => theme.setAmoledDark(readChecked(e))"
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
                        @change="(e: Event) => theme.setShowNavLabels(readChecked(e))"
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
                        @change="(e: Event) => theme.setShowTitleSuffix(readChecked(e))"
                      />
                    </label>
                  </div>
                </div>
              </m3e-card>

              <m3e-card variant="filled" class="settings-card">
                <div slot="content" class="card-stack">
                  <div class="section-row-head">
                    <div class="min-w-0">
                      <h3 class="md-title-medium card-heading">{{ t('settings.customFonts') }}</h3>
                      <p class="md-body-small card-sub">
                        支持导入 TTF、OTF、WOFF、WOFF2 字体，用于界面与正文排版
                      </p>
                    </div>
                    <m3e-button
                      variant="tonal"
                      size="small"
                      :disabled="uploadingFont"
                      @click="uiFontFileRef?.click()"
                    >
                      <LuUpload slot="icon" class="icon-sm" />
                      {{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}
                    </m3e-button>
                    <input
                      ref="uiFontFileRef"
                      type="file"
                      accept="*/*"
                      class="hidden-file"
                      :disabled="uploadingFont"
                      @change="(e) => onFontFileSelected(e, 'ui')"
                    />
                  </div>

                  <div v-if="uploadedFonts.length > 0" class="fonts-list">
                    <div v-for="f in uploadedFonts" :key="f.id" class="font-row">
                      <div class="font-meta">
                        <div
                          class="md-body-medium font-name"
                          :style="{ fontFamily: resolveReaderFontFamily(`font:${f.id}`, false) }"
                        >
                          {{ f.name }}
                        </div>
                        <div class="md-label-small font-size-info">
                          {{ f.format.toUpperCase() }} · {{ Math.max(1, Math.round(f.size_bytes / 1024)) }} KB
                        </div>
                      </div>
                      <div class="font-actions">
                        <m3e-button
                          size="extra-small"
                          :variant="theme.uiFont === `font:${f.id}` ? 'filled' : 'tonal'"
                          @click="theme.setUiFont(`font:${f.id}`)"
                        >
                          界面
                        </m3e-button>
                        <m3e-button
                          size="extra-small"
                          :variant="client.readerPrefs.fontFamily === `font:${f.id}` ? 'filled' : 'tonal'"
                          @click="client.readerPrefs.fontFamily = `font:${f.id}`"
                        >
                          正文
                        </m3e-button>
                        <m3e-icon-button
                          size="small"
                          :title="t('common.delete')"
                          :aria-label="t('common.delete')"
                          @click="handleDeleteFont(f.id, f.name)"
                        >
                          <LuTrash2 class="icon-sm is-danger" />
                        </m3e-icon-button>
                      </div>
                    </div>
                  </div>
                </div>
              </m3e-card>
            </template>

            <!-- 2. Reading -->
            <template v-else-if="activeSection === 'reading'">
              <m3e-card variant="outlined" class="settings-card">
                <div slot="content" class="card-stack">
                  <div class="md-label-medium is-primary">实时预览</div>
                  <div :style="previewStyle" class="preview-box">
                    <h3 class="preview-heading">阅读排版预览</h3>
                    <!-- eslint-disable-next-line vue/no-v-html -->
                    <div class="preview-body" v-html="previewBodyHtml" />
                    <div
                      class="preview-image-demo"
                      :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                    >
                      <span class="md-label-medium preview-img-label">正文图片圆角预览</span>
                      <span class="md-label-small preview-img-val">
                        {{ client.readerPrefs.imageBorderRadius }}px
                      </span>
                    </div>
                  </div>
                </div>
              </m3e-card>

              <m3e-card variant="filled" class="settings-card">
                <div slot="content" class="card-stack">
                  <div class="grid-2-end">
                    <div class="font-import-row">
                      <MdSelect
                        class="flex-1"
                        :model-value="client.readerPrefs.fontFamily"
                        label="正文字体"
                        searchable
                        :search-placeholder="t('settings.searchFonts')"
                        :options="fontOptions"
                        @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                      />
                      <m3e-button
                        variant="tonal"
                        size="small"
                        :disabled="uploadingFont"
                        class="import-btn"
                        title="导入本地字体文件（TTF / OTF / WOFF / WOFF2）"
                        @click="readingFontFileRef?.click()"
                      >
                        <LuUpload slot="icon" class="icon-sm" />
                        导入
                      </m3e-button>
                      <input
                        ref="readingFontFileRef"
                        type="file"
                        accept="*/*"
                        class="hidden-file"
                        :disabled="uploadingFont"
                        @change="(e) => onFontFileSelected(e, 'reading')"
                      />
                    </div>

                    <MdSelect
                      :model-value="client.readerPrefs.maxWidth"
                      label="正文宽度"
                      :options="widthOptions"
                      @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                    />
                  </div>

                  <div class="slider-group">
                    <div class="slider-header md-label-large">
                      <span class="slider-label">字号</span>
                      <span class="slider-val">{{ client.readerPrefs.fontSize }}px</span>
                    </div>
                    <m3e-slider :min="14" :max="24" :step="1" labelled size="small" class="full-slider">
                      <m3e-slider-thumb
                        aria-label="字号"
                        :value="client.readerPrefs.fontSize"
                        @input="(e: Event) => (client.readerPrefs.fontSize = readSliderNum(e, client.readerPrefs.fontSize))"
                      />
                    </m3e-slider>
                  </div>

                  <div class="slider-group">
                    <div class="slider-header md-label-large">
                      <span class="slider-label">行高</span>
                      <span class="slider-val">{{ client.readerPrefs.lineHeight.toFixed(1) }}</span>
                    </div>
                    <m3e-slider :min="1.4" :max="2.2" :step="0.1" labelled size="small" class="full-slider">
                      <m3e-slider-thumb
                        aria-label="行高"
                        :value="client.readerPrefs.lineHeight"
                        @input="(e: Event) => (client.readerPrefs.lineHeight = readSliderNum(e, client.readerPrefs.lineHeight))"
                      />
                    </m3e-slider>
                  </div>

                  <div class="slider-group">
                    <div class="slider-header md-label-large">
                      <span class="slider-label">图片圆角</span>
                      <span class="slider-val">{{ client.readerPrefs.imageBorderRadius }}px</span>
                    </div>
                    <m3e-slider :min="0" :max="32" :step="2" labelled size="small" class="full-slider">
                      <m3e-slider-thumb
                        aria-label="图片圆角"
                        :value="client.readerPrefs.imageBorderRadius"
                        @input="(e: Event) => (client.readerPrefs.imageBorderRadius = readSliderNum(e, client.readerPrefs.imageBorderRadius))"
                      />
                    </m3e-slider>
                  </div>

                  <m3e-divider />

                  <div class="switches-stack">
                    <label class="switch-row">
                      <span class="switch-text">
                        <span class="md-body-large switch-title">仿生阅读</span>
                        <span class="md-body-small switch-desc">加粗英文单词前半段以提升扫读速度</span>
                      </span>
                      <m3e-switch
                        icons="selected"
                        :checked="client.readerPrefs.bionicReading"
                        @change="(e: Event) => (client.readerPrefs.bionicReading = readChecked(e))"
                      />
                    </label>

                    <label class="switch-row">
                      <span class="switch-text">
                        <span class="md-body-large switch-title">文章流封面缩略图</span>
                        <span class="md-body-small switch-desc">在文章列表右侧显示正文首图</span>
                      </span>
                      <m3e-switch
                        icons="selected"
                        :checked="client.readerPrefs.showThumbnails"
                        @change="(e: Event) => (client.readerPrefs.showThumbnails = readChecked(e))"
                      />
                    </label>

                    <label class="switch-row">
                      <span class="switch-text">
                        <span class="md-body-large switch-title">打开文章时自动标记已读</span>
                      </span>
                      <m3e-switch
                        icons="selected"
                        :checked="client.readerPrefs.markReadOnOpen"
                        @change="(e: Event) => (client.readerPrefs.markReadOnOpen = readChecked(e))"
                      />
                    </label>
                  </div>
                </div>
              </m3e-card>
            </template>

            <!-- 3. Accounts -->
            <template v-else-if="activeSection === 'users'">
              <div class="accounts-section">
                <div class="section-row-head">
                  <span class="md-title-medium card-heading">已连接账户</span>
                  <m3e-button variant="tonal" size="small" @click="emit('addAccount')">
                    <LuPlus slot="icon" class="icon-sm" />
                    添加账户
                  </m3e-button>
                </div>

                <div class="accounts-list">
                  <div
                    v-for="acc in client.accounts"
                    :key="acc.id"
                    class="account-card"
                    :class="{ 'is-active': client.activeAccountId === acc.id }"
                    @click="selectAccount(acc)"
                  >
                    <div class="account-meta">
                      <div class="account-name-row">
                        <span class="md-title-small account-name">{{ acc.name }}</span>
                        <span v-if="client.activeAccountId === acc.id" class="active-badge md-label-small">
                          <LuCheck class="icon-xs" />
                          当前
                        </span>
                      </div>
                      <div class="md-label-small account-url">
                        {{ acc.kind === 'local' ? '本地离线' : acc.kind.toUpperCase() }}
                        {{ acc.base_url ? `· ${acc.base_url}` : '' }}
                      </div>
                    </div>
                    <div class="account-actions">
                      <m3e-icon-button
                        size="small"
                        title="重命名账户"
                        aria-label="重命名账户"
                        @click.stop="openRenameAccount(acc)"
                      >
                        <LuPencil class="icon-sm" />
                      </m3e-icon-button>
                      <m3e-icon-button
                        v-if="acc.kind !== 'local'"
                        size="small"
                        title="移除账户"
                        aria-label="移除账户"
                        @click.stop="removeAccount(acc)"
                      >
                        <LuTrash2 class="icon-sm is-danger" />
                      </m3e-icon-button>
                    </div>
                  </div>
                </div>
              </div>
            </template>

            <!-- 4. About -->
            <template v-else>
              <m3e-card variant="filled" class="settings-card">
                <div slot="content" class="about-row">
                  <img :src="theme.appIconSrc" alt="XRSS" class="about-icon" />
                  <div class="min-w-0">
                    <div class="md-title-medium card-heading">XRSS</div>
                    <p class="md-body-small about-desc">
                      跨平台 RSS 阅读客户端，支持本地离线阅读与 Miniflux、Fever、Google Reader 同步协议。
                    </p>
                  </div>
                </div>
              </m3e-card>
            </template>
          </div>
        </div>
      </div>
    </div>

    <m3e-dialog
      class="rename-dialog"
      dismissible
      :open="Boolean(renamingAccount)"
      @closed="renamingAccount = null"
    >
      <span slot="header">自定义账户名称</span>
      <MdTextField
        v-model="renameDraft"
        label="账户名称"
        placeholder="输入唯一的账户名称"
        :error="renameDraftError"
        helper="名称不可与已有账户重复"
      />
      <div slot="actions" class="dialog-actions">
        <m3e-button variant="text" @click="renamingAccount = null">取消</m3e-button>
        <m3e-button
          variant="filled"
          :disabled="savingRename || Boolean(renameDraftError)"
          @click="submitRenameAccount"
        >
          保存
        </m3e-button>
      </div>
    </m3e-dialog>
  </section>
</template>

<style scoped>
.settings-page {
  flex: 1;
  min-width: 0;
  min-height: 0;
  display: flex;
  flex-direction: column;
  background: var(--md-sys-color-surface);
  overflow: hidden;
  user-select: text;
}

.compact-header {
  display: flex;
  align-items: center;
  min-height: 3.5rem;
  padding: calc(0.25rem + var(--safe-area-top)) 0.75rem 0;
  flex-shrink: 0;
  user-select: none;
  background: var(--md-sys-color-surface);
  transition: background-color 150ms ease;
}

.compact-header.is-scrolled {
  background: var(--md-sys-color-surface-container);
}

@media (min-width: 840px) {
  .compact-header {
    display: none;
  }
}

.compact-header-inner {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
}

.compact-title {
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.settings-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  padding: 0.5rem 1rem max(2rem, var(--safe-area-bottom));
}

@media (min-width: 600px) {
  .settings-scroll {
    padding-inline: 1.5rem;
  }
}

@media (min-width: 840px) {
  .settings-scroll {
    padding-top: calc(1.5rem + var(--safe-area-top));
  }
}

@media (min-width: 1200px) {
  .settings-scroll {
    padding-inline: 2rem;
  }
}

.settings-container {
  width: 100%;
  max-width: 72rem;
  margin-inline: auto;
}

.settings-layout {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
}

@media (min-width: 840px) {
  .settings-layout {
    grid-template-columns: 200px minmax(0, 1fr);
    gap: 1.75rem;
  }
}

@media (min-width: 1200px) {
  .settings-layout {
    grid-template-columns: 224px minmax(0, 1fr);
    gap: 2rem;
  }
}

.settings-nav {
  user-select: none;
}

.settings-nav.is-hidden-compact {
  display: none;
}

@media (min-width: 840px) {
  .settings-nav,
  .settings-nav.is-hidden-compact {
    display: block;
    position: sticky;
    top: 0.5rem;
    align-self: start;
  }
}

.compact-nav-list {
  border-radius: var(--md-sys-shape-corner-extra-large);
  background: var(--md-sys-color-surface-container-low);
  overflow: hidden;
  display: flex;
  flex-direction: column;
}

@media (min-width: 840px) {
  .compact-nav-list {
    display: none;
  }
}

.compact-nav-row {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  height: 3.25rem;
  width: 100%;
  padding-inline: 1rem;
  border: none;
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  background: transparent;
  color: var(--md-sys-color-on-surface);
  text-align: left;
  cursor: pointer;
}

.compact-nav-row:last-child {
  border-bottom: none;
}

.compact-nav-row:hover {
  background: var(--md-sys-color-surface-container);
}

.expanded-nav-list {
  display: none;
  flex-direction: column;
  gap: 0.25rem;
}

@media (min-width: 840px) {
  .expanded-nav-list {
    display: flex;
  }
}

.expanded-nav-btn {
  display: flex;
  align-items: center;
  gap: 0.75rem;
  height: 2.75rem;
  width: 100%;
  padding-inline: 1rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-full);
  background: transparent;
  color: var(--md-sys-color-on-surface-variant);
  text-align: left;
  cursor: pointer;
  transition: background-color 150ms ease, color 150ms ease;
}

.expanded-nav-btn:hover {
  background: color-mix(in srgb, var(--md-sys-color-surface-container-high) 65%, transparent);
  color: var(--md-sys-color-on-surface);
}

.expanded-nav-btn.is-active {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
  font-weight: 500;
}

.nav-label {
  flex: 1;
  min-width: 0;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.nav-arrow {
  color: var(--md-sys-color-on-surface-variant);
  flex-shrink: 0;
}

.settings-detail {
  min-width: 0;
  display: none;
  flex-direction: column;
  gap: 1rem;
}

.settings-detail.is-visible-compact {
  display: flex;
}

@media (min-width: 840px) {
  .settings-detail {
    display: flex;
  }
}

.settings-card {
  width: 100%;
  --m3e-filled-card-container-color: var(--md-sys-color-surface-container-low);
}

.card-stack {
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

.grid-2-end {
  display: grid;
  grid-template-columns: 1fr;
  gap: 1rem;
  align-items: end;
}

@media (min-width: 600px) {
  .grid-2-end {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.seed-row,
.font-import-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.font-import-row {
  align-items: flex-end;
}

.import-btn {
  flex-shrink: 0;
  margin-bottom: 0.35rem;
}

.flex-1 {
  flex: 1;
  min-width: 0;
}

.min-w-0 {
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

.switch-title { color: var(--md-sys-color-on-surface); }
.switch-desc { color: var(--md-sys-color-on-surface-variant); }

.section-row-head {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
}

.card-heading { color: var(--md-sys-color-on-surface); }
.card-sub { color: var(--md-sys-color-on-surface-variant); margin-top: 0.125rem; }
.hidden-file { display: none; }

.fonts-list {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.font-row {
  display: flex;
  flex-wrap: wrap;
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
  font-weight: 500;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.font-size-info {
  color: var(--md-sys-color-on-surface-variant);
}

.font-actions {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  flex-shrink: 0;
}

.preview-box {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  color: var(--md-sys-color-on-surface);
}

.preview-heading {
  font-size: 1.25em;
  font-weight: 600;
  line-height: 1.35;
}

.preview-body {
  color: color-mix(in srgb, var(--md-sys-color-on-surface) 90%, transparent);
}

.preview-image-demo {
  width: 100%;
  height: 6rem;
  overflow: hidden;
  background: linear-gradient(
    135deg,
    var(--md-sys-color-primary-container),
    var(--md-sys-color-secondary-container),
    color-mix(in srgb, var(--md-sys-color-tertiary-container) 80%, transparent)
  );
  display: flex;
  align-items: flex-end;
  justify-content: space-between;
  padding: 0.75rem 1rem;
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 25%, transparent);
  transition: border-radius 150ms ease;
}

.preview-img-label {
  color: var(--md-sys-color-on-primary-container);
  font-weight: 500;
}

.preview-img-val {
  color: color-mix(in srgb, var(--md-sys-color-on-primary-container) 75%, transparent);
}

.slider-group {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
}

.slider-header {
  display: flex;
  align-items: center;
  justify-content: space-between;
}

.slider-label { color: var(--md-sys-color-on-surface-variant); }
.slider-val { color: var(--md-sys-color-primary); font-weight: 500; }
.full-slider { width: 100%; }

.accounts-section {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.accounts-list {
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.account-card {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  padding: 0.875rem 1rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid transparent;
  cursor: pointer;
  transition: background-color 150ms ease, border-color 150ms ease;
}

.account-card:hover {
  background: var(--md-sys-color-surface-container-high);
}

.account-card.is-active {
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 65%, transparent);
  border-color: color-mix(in srgb, var(--md-sys-color-primary) 45%, transparent);
  color: var(--md-sys-color-on-secondary-container);
}

.account-meta {
  min-width: 0;
  flex: 1;
}

.account-name-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.account-name {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.active-badge {
  display: inline-flex;
  align-items: center;
  gap: 0.25rem;
  padding: 0.125rem 0.5rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-primary);
  color: var(--md-sys-color-on-primary);
  flex-shrink: 0;
}

.account-url {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  margin-top: 0.125rem;
}

.account-actions {
  display: flex;
  align-items: center;
  gap: 0.125rem;
  flex-shrink: 0;
}

.about-row {
  display: flex;
  align-items: center;
  gap: 0.875rem;
  padding: 0.5rem;
}

.about-icon {
  width: 3rem;
  height: 3rem;
  border-radius: var(--md-sys-shape-corner-medium);
  flex-shrink: 0;
  box-shadow: var(--md-sys-elevation-1);
}

.about-desc {
  color: var(--md-sys-color-on-surface-variant);
  line-height: 1.6;
  margin-top: 0.25rem;
}

.rename-dialog {
  --m3e-dialog-max-width: min(24rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(20rem, calc(100vw - 2rem));
}

.dialog-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
}

.is-primary { color: var(--md-sys-color-primary); }
.is-danger { color: var(--md-sys-color-error); }
.icon-xs { width: 0.75rem; height: 0.75rem; }
.icon-sm { width: 1rem; height: 1rem; }
.icon-md { width: 1.25rem; height: 1.25rem; }
</style>
