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
import {
  MdButton,
  MdCard,
  MdColorPicker,
  MdDialog,
  MdIconButton,
  MdSelect,
  MdSlider,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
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

// On desktop (md+), activeSection is always rendered beside the left pill nav.
// On compact (< md), mobileInDetail toggles between the section list and detail sub-page.
const activeSection = ref<SettingsSection>('appearance')
const mobileInDetail = computed({
  get: () => props.inDetail,
  set: (v: boolean) => emit('update:inDetail', v),
})
const isScrolled = ref(false)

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
  <section class="flex-1 min-w-0 min-h-0 flex flex-col bg-surface overflow-hidden select-text">
    <!-- Compact Top App Bar (< md only; Expanded >= 840px uses persistent left DesktopFilterRail) -->
    <header
      class="flex md:hidden items-center justify-between gap-2 min-h-14 px-3 pt-[calc(0.25rem+var(--safe-area-top))] shrink-0 select-none transition-colors duration-150"
      :class="isScrolled ? 'bg-surface-container' : 'bg-surface'"
    >
      <div class="flex items-center gap-1.5 min-w-0">
        <MdIconButton
          :title="t('common.back')"
          @click="handleHeaderBack"
        >
          <LuArrowLeft class="size-5" />
        </MdIconButton>
        <span class="text-title-large font-medium text-on-surface truncate">
          {{ mobileInDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
        </span>
      </div>
    </header>

    <!-- Scrollable Content Container (Matches Web SettingsView MD3 List-Detail) -->
    <div
      class="flex-1 min-h-0 overflow-y-auto px-4 pb-[max(2rem,var(--safe-area-bottom))] pt-2 md:pt-[calc(1.5rem+var(--safe-area-top))] sm:px-6 lg:px-8"
      @scroll.capture="onContentScroll"
    >
      <div class="w-full max-w-6xl mx-auto">
        <div
          class="grid grid-cols-1 gap-4 sm:gap-6 md:grid-cols-[200px_minmax(0,1fr)] lg:grid-cols-[224px_minmax(0,1fr)] md:gap-7 lg:gap-8"
        >
          <!-- Left List Pane -->
          <nav
            :aria-label="t('settings.title')"
            class="md:sticky md:top-2 md:self-start select-none"
            :class="mobileInDetail ? 'hidden md:block' : 'block'"
          >
            <!-- Mobile Spliced Group (< 768px) -->
            <div class="divide-y divide-outline-variant/25 overflow-hidden rounded-corner-xl bg-surface-container-low md:hidden">
              <button
                v-for="item in SECTIONS"
                :key="`mobile-${item.id}`"
                type="button"
                class="flex h-13 w-full cursor-pointer items-center gap-3 px-4 text-left transition-colors text-on-surface hover:bg-surface-container"
                @click="selectSection(item.id)"
              >
                <component
                  :is="item.icon"
                  class="size-5 shrink-0 text-primary"
                  aria-hidden="true"
                />
                <span class="text-body-large min-w-0 flex-1 truncate">
                  {{ t(item.labelKey) }}
                </span>
                <LuChevronRight class="size-4 shrink-0 text-on-surface-variant" aria-hidden="true" />
              </button>
            </div>

            <!-- Desktop Vertical Pill Rail (>= 768px) -->
            <div class="hidden flex-col gap-1 md:flex">
              <button
                v-for="item in SECTIONS"
                :key="item.id"
                type="button"
                :aria-current="activeSection === item.id ? 'page' : undefined"
                class="flex h-11 w-full cursor-pointer items-center gap-3 rounded-corner-full px-4 text-left text-label-large transition-colors"
                :class="
                  activeSection === item.id
                    ? 'bg-secondary-container font-medium text-on-secondary-container'
                    : 'text-on-surface-variant hover:bg-surface-container-high/60 hover:text-on-surface'
                "
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="size-4.5 shrink-0" />
                <span class="truncate">{{ t(item.labelKey) }}</span>
              </button>
            </div>
          </nav>

          <!-- Right Detail Pane -->
          <div
            class="min-w-0 flex-col gap-4"
            :class="mobileInDetail ? 'flex' : 'hidden md:flex'"
          >
            <!-- 1. Appearance Section -->
            <template v-if="activeSection === 'appearance'">
              <MdCard variant="filled" padding="lg" class="flex flex-col gap-4">
                <div class="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-3 gap-4">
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

                <div class="grid grid-cols-1 lg:grid-cols-2 gap-4 items-end">
                  <MdSelect
                    :model-value="theme.appIcon"
                    :label="t('settings.appIcon')"
                    :options="appIconOptions"
                    @update:model-value="onSelectAppIcon"
                  />

                  <div class="flex items-end gap-2 min-w-0">
                    <MdSelect
                      class="flex-1 min-w-0"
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

                <MdSwitch
                  :model-value="theme.amoledDark"
                  :label="t('settings.amoledDark')"
                  :description="t('settings.amoledHint')"
                  @update:model-value="theme.setAmoledDark"
                />

                <MdSwitch
                  :model-value="theme.showNavLabels"
                  :label="t('settings.showNavLabels')"
                  :description="t('settings.showNavLabelsHint')"
                  @update:model-value="theme.setShowNavLabels"
                />

                <MdSwitch
                  :model-value="theme.showTitleSuffix"
                  :label="t('settings.showTitleSuffix')"
                  :description="t('settings.showTitleSuffixHint')"
                  @update:model-value="theme.setShowTitleSuffix"
                />
              </MdCard>

              <!-- Local Custom Fonts Import -->
              <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
                <div class="flex flex-wrap items-center justify-between gap-2">
                  <div class="min-w-0">
                    <h3 class="text-title-medium text-on-surface">{{ t('settings.customFonts') }}</h3>
                    <p class="text-body-small text-on-surface-variant mt-0.5">
                      支持导入 TTF、OTF、WOFF、WOFF2 字体，用于界面与正文排版
                    </p>
                  </div>
                  <label
                    class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-large hover:brightness-95 cursor-pointer shrink-0 transition"
                    :class="uploadingFont ? 'opacity-60 pointer-events-none' : ''"
                  >
                    <LuUpload class="size-4" />
                    <span>{{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}</span>
                    <input
                      type="file"
                      accept="*/*"
                      class="hidden"
                      :disabled="uploadingFont"
                      @change="(e) => onFontFileSelected(e, 'ui')"
                    />
                  </label>
                </div>

                <div v-if="uploadedFonts.length > 0" class="flex flex-col gap-2">
                  <div
                    v-for="f in uploadedFonts"
                    :key="f.id"
                    class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-low"
                  >
                    <div class="min-w-0 flex-1">
                      <div
                        class="text-body-medium font-medium text-on-surface truncate"
                        :style="{ fontFamily: resolveReaderFontFamily(`font:${f.id}`, false) }"
                      >
                        {{ f.name }}
                      </div>
                      <div class="text-label-small text-on-surface-variant truncate">
                        {{ f.format.toUpperCase() }} · {{ Math.max(1, Math.round(f.size_bytes / 1024)) }} KB
                      </div>
                    </div>
                    <div class="flex items-center gap-1 shrink-0">
                      <button
                        type="button"
                        class="h-7 px-2.5 rounded-corner-full text-label-small font-medium transition-colors cursor-pointer"
                        :class="
                          theme.uiFont === `font:${f.id}`
                            ? 'bg-primary text-on-primary'
                            : 'bg-surface-container-high text-on-surface-variant hover:bg-secondary-container hover:text-on-secondary-container'
                        "
                        @click="theme.setUiFont(`font:${f.id}`)"
                      >
                        界面
                      </button>
                      <button
                        type="button"
                        class="h-7 px-2.5 rounded-corner-full text-label-small font-medium transition-colors cursor-pointer"
                        :class="
                          client.readerPrefs.fontFamily === `font:${f.id}`
                            ? 'bg-primary text-on-primary'
                            : 'bg-surface-container-high text-on-surface-variant hover:bg-secondary-container hover:text-on-secondary-container'
                        "
                        @click="client.readerPrefs.fontFamily = `font:${f.id}`"
                      >
                        正文
                      </button>
                      <MdIconButton
                        :title="t('common.delete')"
                        @click="handleDeleteFont(f.id, f.name)"
                      >
                        <LuTrash2 class="size-4 text-error" />
                      </MdIconButton>
                    </div>
                  </div>
                </div>
              </MdCard>
            </template>

            <!-- 2. Reading Section -->
            <template v-else-if="activeSection === 'reading'">
              <MdCard
                variant="filled"
                padding="lg"
                class="rounded-corner-xl border border-outline-variant/40 bg-surface-container-low"
              >
                <div class="text-label-medium text-primary mb-2">实时预览</div>
                <div :style="previewStyle" class="flex flex-col gap-3 text-on-surface">
                  <h3 class="text-[1.25em] font-semibold leading-snug">阅读排版预览</h3>
                  <!-- eslint-disable-next-line vue/no-v-html -->
                  <div class="text-on-surface/90" v-html="previewBodyHtml" />
                  <div
                    class="w-full h-24 overflow-hidden bg-gradient-to-br from-primary-container via-secondary-container to-tertiary-container/80 flex items-end justify-between px-4 py-3 border border-outline-variant/25 transition-[border-radius] duration-150"
                    :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                  >
                    <span class="text-label-medium text-on-primary-container/90 font-medium">
                      正文图片圆角预览
                    </span>
                    <span class="text-label-small text-on-primary-container/75">
                      {{ client.readerPrefs.imageBorderRadius }}px
                    </span>
                  </div>
                </div>
              </MdCard>

              <MdCard variant="filled" padding="lg" class="flex flex-col gap-5">
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <div class="flex items-end gap-2 min-w-0">
                    <MdSelect
                      class="flex-1 min-w-0"
                      :model-value="client.readerPrefs.fontFamily"
                      label="正文字体"
                      searchable
                      :search-placeholder="t('settings.searchFonts')"
                      :options="fontOptions"
                      @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                    />
                    <label
                      title="导入本地字体文件（TTF / OTF / WOFF / WOFF2）"
                      class="inline-flex items-center justify-center gap-1.5 h-11 px-3 rounded-corner-md bg-secondary-container text-on-secondary-container text-label-medium font-medium cursor-pointer shrink-0 hover:brightness-95 transition"
                      :class="uploadingFont ? 'opacity-60 pointer-events-none' : ''"
                    >
                      <LuUpload class="size-4" />
                      <span>导入</span>
                      <input
                        type="file"
                        accept="*/*"
                        class="hidden"
                        :disabled="uploadingFont"
                        @change="(e) => onFontFileSelected(e, 'reading')"
                      />
                    </label>
                  </div>
                  <MdSelect
                    :model-value="client.readerPrefs.maxWidth"
                    label="正文宽度"
                    :options="widthOptions"
                    @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                  />
                </div>

                <MdSlider
                  v-model="client.readerPrefs.fontSize"
                  label="字号"
                  :value-label="`${client.readerPrefs.fontSize}px`"
                  :min="14"
                  :max="24"
                  :step="1"
                />

                <MdSlider
                  v-model="client.readerPrefs.lineHeight"
                  label="行高"
                  :value-label="client.readerPrefs.lineHeight.toFixed(1)"
                  :min="1.4"
                  :max="2.2"
                  :step="0.1"
                />

                <MdSlider
                  v-model="client.readerPrefs.imageBorderRadius"
                  label="图片圆角"
                  :value-label="`${client.readerPrefs.imageBorderRadius}px`"
                  :min="0"
                  :max="32"
                  :step="2"
                />

                <div class="flex flex-col gap-3 pt-2 border-t border-outline-variant/35">
                  <MdSwitch
                    v-model="client.readerPrefs.bionicReading"
                    label="仿生阅读"
                    description="加粗英文单词前半段以提升扫读速度"
                  />
                  <MdSwitch
                    v-model="client.readerPrefs.showThumbnails"
                    label="文章流封面缩略图"
                    description="在文章列表右侧显示正文首图"
                  />
                  <MdSwitch
                    v-model="client.readerPrefs.markReadOnOpen"
                    label="打开文章时自动标记已读"
                  />
                </div>
              </MdCard>
            </template>

            <!-- 3. Users / Accounts Section -->
            <template v-else-if="activeSection === 'users'">
              <div class="flex flex-col gap-4">
                <div class="flex items-center justify-between gap-2">
                  <span class="text-title-medium text-on-surface">已连接账户</span>
                  <MdButton size="sm" variant="tonal" @click="emit('addAccount')">
                    <LuPlus class="size-4" />
                    <span>添加账户</span>
                  </MdButton>
                </div>

                <div class="flex flex-col gap-2.5">
                  <MdCard
                    v-for="acc in client.accounts"
                    :key="acc.id"
                    variant="filled"
                    padding="md"
                    class="flex items-center justify-between gap-3 cursor-pointer border transition-colors"
                    :class="
                      client.activeAccountId === acc.id
                        ? 'border-primary/45 bg-secondary-container/60 text-on-secondary-container'
                        : 'border-transparent hover:bg-surface-container-high'
                    "
                    @click="selectAccount(acc)"
                  >
                    <div class="min-w-0 flex-1">
                      <div class="flex items-center gap-2">
                        <span class="text-title-small font-medium truncate">{{ acc.name }}</span>
                        <span
                          v-if="client.activeAccountId === acc.id"
                          class="inline-flex items-center gap-1 px-2 py-0.5 rounded-corner-full bg-primary text-on-primary text-label-small shrink-0"
                        >
                          <LuCheck class="size-3" />
                          <span>当前</span>
                        </span>
                      </div>
                      <div class="text-label-small text-on-surface-variant truncate mt-0.5">
                        {{ acc.kind === 'local' ? '本地离线' : acc.kind.toUpperCase() }}
                        {{ acc.base_url ? `· ${acc.base_url}` : '' }}
                      </div>
                    </div>
                    <div class="flex items-center gap-0.5 shrink-0">
                      <MdIconButton
                        title="重命名账户"
                        @click.stop="openRenameAccount(acc)"
                      >
                        <LuPencil class="size-4" />
                      </MdIconButton>
                      <MdIconButton
                        v-if="acc.kind !== 'local'"
                        title="移除账户"
                        @click.stop="removeAccount(acc)"
                      >
                        <LuTrash2 class="size-4 text-error" />
                      </MdIconButton>
                    </div>
                  </MdCard>
                </div>
              </div>
            </template>

            <!-- 4. About Section -->
            <template v-else>
              <MdCard variant="filled" padding="lg" class="flex items-center gap-3.5">
                <img
                  :src="theme.appIconSrc"
                  alt="XRSS"
                  class="size-12 rounded-corner-md shrink-0 shadow-elevation-1"
                />
                <div class="min-w-0">
                  <div class="text-title-medium text-on-surface">XRSS</div>
                  <p class="text-body-small text-on-surface-variant leading-relaxed mt-0.5">
                    跨平台 RSS 阅读客户端，支持本地离线阅读与 Miniflux、Fever、Google Reader 同步协议。
                  </p>
                </div>
              </MdCard>
            </template>
          </div>
        </div>
      </div>
    </div>

    <MdDialog
      :open="Boolean(renamingAccount)"
      title="自定义账户名称"
      max-width="max-w-sm"
      @close="renamingAccount = null"
    >
      <MdTextField
        v-model="renameDraft"
        label="账户名称"
        placeholder="输入唯一的账户名称"
        :error="renameDraftError"
        helper="名称不可与已有账户重复"
      />
      <template #actions>
        <MdButton variant="text" @click="renamingAccount = null">取消</MdButton>
        <MdButton
          :loading="savingRename"
          :disabled="Boolean(renameDraftError)"
          @click="submitRenameAccount"
        >
          保存
        </MdButton>
      </template>
    </MdDialog>
  </section>
</template>
