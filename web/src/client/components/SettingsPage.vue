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
  Badge,
  Button,
  Card,
  Dialog,
  Field,
  Select,
  Separator,
  Slider,
  Switch,
} from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { THEME_ACCENTS, useThemeStore } from '@/stores/theme'
import { APP_ICON_PRESETS } from '@/theme/appIcons'
import { uploadedFonts } from '@/theme/customFonts'
import type { ThemeMode } from '@/theme/shadcn'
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

const accentOptions = computed(() =>
  THEME_ACCENTS.map((preset) => ({
    value: preset.id,
    label: t(preset.labelKey),
    colorSwatch: preset.swatch,
  })),
)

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
    '<p>Clean typography, balanced contrast, and comfortable line spacing make long-form reading effortless. 良好的排版与行距能让每日信息流阅读更加专注与愉悦。</p>'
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
  <section class="flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background text-foreground select-text">
    <!-- Compact Top Bar -->
    <header
      class="flex md:hidden shrink-0 items-center gap-2 border-b px-2.5 pt-[calc(0.375rem+var(--safe-area-top))] pb-2 select-none transition-colors"
      :class="isScrolled ? 'border-border bg-background/95 backdrop-blur-sm' : 'border-transparent bg-background'"
    >
      <Button
        variant="ghost"
        size="icon-sm"
        :title="t('common.back')"
        :aria-label="t('common.back')"
        @click="handleHeaderBack"
      >
        <LuArrowLeft class="size-4.5" />
      </Button>
      <span class="truncate text-base font-semibold text-foreground">
        {{ mobileInDetail ? t(activeSectionDef.labelKey) : t('settings.title') }}
      </span>
    </header>

    <div
      class="flex-1 min-h-0 overflow-y-auto px-4 pt-3 pb-[max(2rem,var(--safe-area-bottom))] sm:px-6 md:pt-[calc(1.5rem+var(--safe-area-top))] lg:px-8"
      @scroll.capture="onContentScroll"
    >
      <div class="mx-auto w-full max-w-5xl">
        <div class="grid grid-cols-1 gap-4 md:grid-cols-[200px_minmax(0,1fr)] md:gap-7 lg:grid-cols-[220px_minmax(0,1fr)] lg:gap-8">
          <!-- Left Navigation -->
          <nav
            :aria-label="t('settings.title')"
            class="select-none md:sticky md:top-2 md:self-start"
            :class="mobileInDetail ? 'hidden md:block' : 'block'"
          >
            <!-- Compact list -->
            <Card class="md:hidden overflow-hidden divide-y divide-border">
              <button
                v-for="item in SECTIONS"
                :key="`mobile-${item.id}`"
                type="button"
                class="flex h-12 w-full items-center gap-3 px-4 text-left text-sm font-medium text-foreground transition-colors hover:bg-accent cursor-pointer"
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="size-4 text-muted-foreground shrink-0" />
                <span class="flex-1 truncate">{{ t(item.labelKey) }}</span>
                <LuChevronRight class="size-4 text-muted-foreground shrink-0" />
              </button>
            </Card>

            <!-- Desktop sidebar nav -->
            <div class="hidden md:flex flex-col gap-1">
              <button
                v-for="item in SECTIONS"
                :key="item.id"
                type="button"
                :aria-current="activeSection === item.id ? 'page' : undefined"
                class="flex h-9 w-full items-center gap-2.5 rounded-md px-3 text-left text-sm transition-colors cursor-pointer"
                :class="
                  activeSection === item.id
                    ? 'bg-secondary text-foreground font-medium'
                    : 'text-muted-foreground hover:bg-accent hover:text-foreground'
                "
                @click="selectSection(item.id)"
              >
                <component :is="item.icon" class="size-4 shrink-0" />
                <span class="truncate">{{ t(item.labelKey) }}</span>
              </button>
            </div>
          </nav>

          <!-- Detail Pane -->
          <div
            class="min-w-0 flex-col gap-4"
            :class="mobileInDetail ? 'flex' : 'hidden md:flex'"
          >
            <!-- Appearance -->
            <template v-if="activeSection === 'appearance'">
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
                    @update:model-value="(v) => theme.setUiFont(v)"
                  />
                </div>

                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                  <Select
                    :model-value="theme.appIcon"
                    :label="t('settings.appIcon')"
                    :options="appIconOptions"
                    @update:model-value="onSelectAppIcon"
                  />
                  <Select
                    :model-value="theme.accent"
                    :label="t('settings.seedColor')"
                    :options="accentOptions"
                    @update:model-value="(v) => theme.setAccent(v)"
                  />
                </div>

                <Separator />

                <div class="flex flex-col gap-4">
                  <div class="flex items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="text-sm font-medium text-foreground">{{ t('settings.showNavLabels') }}</span>
                      <span class="text-xs text-muted-foreground">{{ t('settings.showNavLabelsHint') }}</span>
                    </div>
                    <Switch
                      :model-value="theme.showNavLabels"
                      @update:model-value="(v) => theme.setShowNavLabels(v)"
                    />
                  </div>

                  <div class="flex items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="text-sm font-medium text-foreground">{{ t('settings.showTitleSuffix') }}</span>
                      <span class="text-xs text-muted-foreground">{{ t('settings.showTitleSuffixHint') }}</span>
                    </div>
                    <Switch
                      :model-value="theme.showTitleSuffix"
                      @update:model-value="(v) => theme.setShowTitleSuffix(v)"
                    />
                  </div>
                </div>
              </Card>

              <Card class="p-5 flex flex-col gap-4">
                <div class="flex flex-wrap items-center justify-between gap-3">
                  <div class="min-w-0">
                    <div class="text-sm font-semibold text-foreground">{{ t('settings.customFonts') }}</div>
                    <div class="text-xs text-muted-foreground mt-0.5">
                      支持导入 TTF、OTF、WOFF、WOFF2 字体，用于界面与正文排版
                    </div>
                  </div>
                  <Button
                    variant="secondary"
                    size="sm"
                    :disabled="uploadingFont"
                    @click="uiFontFileRef?.click()"
                  >
                    <LuUpload class="size-3.5" />
                    {{ uploadingFont ? t('common.loading') : t('settings.uploadFont') }}
                  </Button>
                  <input
                    ref="uiFontFileRef"
                    type="file"
                    accept="*/*"
                    class="hidden"
                    @change="(e) => onFontFileSelected(e, 'ui')"
                  />
                </div>

                <div v-if="uploadedFonts.length" class="flex flex-col gap-2">
                  <div
                    v-for="f in uploadedFonts"
                    :key="f.id"
                    class="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/40 px-3.5 py-2.5"
                  >
                    <div class="min-w-0 flex-1">
                      <div class="truncate text-sm font-medium text-foreground">{{ f.name }}</div>
                      <Badge variant="outline" class="mt-1 text-[10px] px-1.5 py-0">
                        {{ f.format.toUpperCase() }}
                      </Badge>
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
            </template>

            <!-- Reading -->
            <template v-else-if="activeSection === 'reading'">
              <Card class="p-5 flex flex-col gap-3">
                <span class="text-xs font-medium text-muted-foreground">实时预览</span>
                <div :style="previewStyle" class="flex flex-col gap-3 text-foreground">
                  <h3 class="text-[1.2em] font-semibold leading-snug">阅读排版预览</h3>
                  <!-- eslint-disable-next-line vue/no-v-html -->
                  <div class="text-foreground/90" v-html="previewBodyHtml" />
                  <div
                    class="flex h-20 w-full items-end justify-between border border-border bg-muted/70 px-4 py-3 transition-[border-radius]"
                    :style="{ borderRadius: `${client.readerPrefs.imageBorderRadius}px` }"
                  >
                    <span class="text-xs font-medium text-foreground">正文图片圆角预览</span>
                    <span class="text-xs text-muted-foreground tabular-nums">
                      {{ client.readerPrefs.imageBorderRadius }}px
                    </span>
                  </div>
                </div>
              </Card>

              <Card class="p-5 flex flex-col gap-5">
                <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 items-end">
                  <div class="flex items-end gap-2 min-w-0">
                    <Select
                      class="flex-1 min-w-0"
                      :model-value="client.readerPrefs.fontFamily"
                      label="正文字体"
                      searchable
                      :search-placeholder="t('settings.searchFonts')"
                      :options="fontOptions"
                      @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                    />
                    <Button
                      variant="secondary"
                      size="sm"
                      class="h-9 shrink-0"
                      :disabled="uploadingFont"
                      @click="readingFontFileRef?.click()"
                    >
                      <LuUpload class="size-3.5" />
                      导入
                    </Button>
                    <input
                      ref="readingFontFileRef"
                      type="file"
                      accept="*/*"
                      class="hidden"
                      @change="(e) => onFontFileSelected(e, 'reading')"
                    />
                  </div>
                  <Select
                    :model-value="client.readerPrefs.maxWidth"
                    label="栏宽"
                    :options="widthOptions"
                    @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                  />
                </div>

                <div class="flex flex-col gap-4">
                  <div class="flex flex-col gap-1.5">
                    <div class="flex items-center justify-between text-xs font-medium">
                      <span class="text-muted-foreground">字号</span>
                      <span class="text-foreground tabular-nums">{{ client.readerPrefs.fontSize }}px</span>
                    </div>
                    <Slider
                      :model-value="client.readerPrefs.fontSize"
                      :min="14"
                      :max="24"
                      :step="1"
                      aria-label="字号"
                      @update:model-value="(v) => (client.readerPrefs.fontSize = v)"
                    />
                  </div>

                  <div class="flex flex-col gap-1.5">
                    <div class="flex items-center justify-between text-xs font-medium">
                      <span class="text-muted-foreground">行高</span>
                      <span class="text-foreground tabular-nums">{{ client.readerPrefs.lineHeight.toFixed(1) }}</span>
                    </div>
                    <Slider
                      :model-value="client.readerPrefs.lineHeight"
                      :min="1.4"
                      :max="2.2"
                      :step="0.1"
                      aria-label="行高"
                      @update:model-value="(v) => (client.readerPrefs.lineHeight = v)"
                    />
                  </div>

                  <div class="flex flex-col gap-1.5">
                    <div class="flex items-center justify-between text-xs font-medium">
                      <span class="text-muted-foreground">图片圆角</span>
                      <span class="text-foreground tabular-nums">{{ client.readerPrefs.imageBorderRadius }}px</span>
                    </div>
                    <Slider
                      :model-value="client.readerPrefs.imageBorderRadius"
                      :min="0"
                      :max="32"
                      :step="2"
                      aria-label="图片圆角"
                      @update:model-value="(v) => (client.readerPrefs.imageBorderRadius = v)"
                    />
                  </div>
                </div>

                <Separator />

                <div class="flex flex-col gap-4">
                  <div class="flex items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="text-sm font-medium text-foreground">仿生阅读</span>
                      <span class="text-xs text-muted-foreground">自动加粗英文词首字母以提升扫读速度</span>
                    </div>
                    <Switch
                      :model-value="client.readerPrefs.bionicReading"
                      @update:model-value="(v) => (client.readerPrefs.bionicReading = v)"
                    />
                  </div>

                  <div class="flex items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="text-sm font-medium text-foreground">文章列表缩略图</span>
                      <span class="text-xs text-muted-foreground">在文章流卡片右侧显示首图预览</span>
                    </div>
                    <Switch
                      :model-value="client.readerPrefs.showThumbnails"
                      @update:model-value="(v) => (client.readerPrefs.showThumbnails = v)"
                    />
                  </div>

                  <div class="flex items-center justify-between gap-4">
                    <div class="flex flex-col gap-0.5 min-w-0">
                      <span class="text-sm font-medium text-foreground">打开文章时自动标记已读</span>
                    </div>
                    <Switch
                      :model-value="client.readerPrefs.markReadOnOpen"
                      @update:model-value="(v) => (client.readerPrefs.markReadOnOpen = v)"
                    />
                  </div>
                </div>
              </Card>
            </template>

            <!-- Users / Accounts -->
            <template v-else-if="activeSection === 'users'">
              <div class="flex items-center justify-between gap-3">
                <h2 class="text-base font-semibold text-foreground">同步账户</h2>
                <Button size="sm" @click="emit('addAccount')">
                  <LuPlus class="size-3.5" />
                  添加账户
                </Button>
              </div>

              <div class="flex flex-col gap-2.5">
                <Card
                  v-for="acc in client.accounts"
                  :key="acc.id"
                  class="flex items-center justify-between gap-3 p-4 transition-colors cursor-pointer hover:bg-accent/40"
                  :class="acc.id === client.activeAccountId ? 'border-primary/40' : ''"
                  @click="selectAccount(acc)"
                >
                  <div class="min-w-0 flex-1">
                    <div class="flex items-center gap-2">
                      <span class="truncate text-sm font-semibold text-foreground">
                        {{ acc.name }}
                      </span>
                      <Badge v-if="acc.id === client.activeAccountId" variant="default" class="text-[10px] px-1.5 py-0">
                        <LuCheck class="size-3" />
                        当前
                      </Badge>
                    </div>
                    <div class="mt-0.5 truncate text-xs text-muted-foreground">
                      {{ acc.kind === 'local' ? '本地离线存储' : `${acc.kind} · ${acc.base_url}` }}
                    </div>
                  </div>

                  <div class="flex items-center gap-1 shrink-0" @click.stop>
                    <Button
                      variant="ghost"
                      size="icon-sm"
                      title="重命名账户"
                      aria-label="重命名账户"
                      @click="openRenameAccount(acc)"
                    >
                      <LuPencil class="size-4" />
                    </Button>
                    <Button
                      v-if="acc.kind !== 'local'"
                      variant="ghost"
                      size="icon-sm"
                      title="移除账户"
                      aria-label="移除账户"
                      @click="removeAccount(acc)"
                    >
                      <LuTrash2 class="size-4 text-destructive" />
                    </Button>
                  </div>
                </Card>
              </div>
            </template>

            <!-- About -->
            <template v-else>
              <Card class="p-5 flex items-center gap-4">
                <img :src="theme.appIconSrc" alt="XRSS" class="size-12 rounded-xl border border-border shadow-xs" />
                <div class="min-w-0">
                  <div class="text-base font-semibold text-foreground">XRSS Reader</div>
                  <div class="text-xs text-muted-foreground mt-0.5">
                    跨平台自托管与离线多协议 RSS 阅读器（Miniflux / Fever / Google Reader / 本地离线）
                  </div>
                </div>
              </Card>
            </template>
          </div>
        </div>
      </div>
    </div>

    <Dialog
      :open="renamingAccount !== null"
      title="自定义账户名称"
      content-class="max-w-sm"
      @close="renamingAccount = null"
    >
      <Field
        v-model="renameDraft"
        label="账户名称"
        placeholder="输入唯一的账户名称"
        :error="renameDraftError"
        @keydown.enter.prevent="submitRenameAccount"
      />
      <template #footer>
        <Button variant="ghost" size="sm" @click="renamingAccount = null">取消</Button>
        <Button
          size="sm"
          :disabled="savingRename || Boolean(renameDraftError)"
          @click="submitRenameAccount"
        >
          保存
        </Button>
      </template>
    </Dialog>
  </section>
</template>
