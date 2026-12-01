<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  LuArrowLeft,
  LuCheck,
  LuChevronRight,
  LuGlobe,
  LuPalette,
  LuPencil,
  LuPlus,
  LuTrash2,
  LuType,
  LuUpload,
  LuUser,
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

type SettingsSection = 'accounts' | 'color' | 'reading' | 'language'

// On desktop (lg+), activeSection is always rendered in the detail pane.
// On mobile (< lg), mobileInDetail controls whether we show the group list or sub-page.
const activeSection = ref<SettingsSection>('accounts')
const mobileInDetail = computed({
  get: () => props.inDetail,
  set: (v: boolean) => emit('update:inDetail', v),
})

const sections = computed(() => [
  {
    id: 'accounts' as const,
    title: '账户管理',
    desc: `已连接 ${client.accounts.length} 个账户，切换或新增同步源`,
    icon: LuUser,
  },
  {
    id: 'color' as const,
    title: '色彩与样式',
    desc: '主题模式、应用图标、应用字体与配色',
    icon: LuPalette,
  },
  {
    id: 'reading' as const,
    title: '阅读与排版',
    desc: '正文字体、字号、行高与阅读交互',
    icon: LuType,
  },
  {
    id: 'language' as const,
    title: '语言与关于',
    desc: locale.value === 'zh-CN' ? '简体中文' : 'English',
    icon: LuGlobe,
  },
])

const activeSectionMeta = computed(
  () => sections.value.find((s) => s.id === activeSection.value) ?? sections.value[0]!,
)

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

const uiFontOptions = computed(() =>
  buildUiFontOptions(client.systemFonts, theme.uiFont),
)

const fontOptions = computed(() =>
  buildReaderFontOptions(client.systemFonts, client.readerPrefs.fontFamily),
)

const widthOptions = [
  { value: 'narrow', label: '窄栏' },
  { value: 'normal', label: '标准' },
  { value: 'wide', label: '宽栏' },
]

const previewStyle = computed(() => {
  const p = client.readerPrefs
  return {
    fontFamily: resolveReaderFontFamily(p.fontFamily),
    fontSize: `${p.fontSize}px`,
    lineHeight: String(p.lineHeight),
  }
})

const previewBodyHtml = computed(() => {
  const sample =
    '<p>ReadYou-inspired Material You reading brings calm spacing, clear hierarchy, and effortless scanning across desktop and mobile.</p>'
  return client.readerPrefs.bionicReading ? applyBionicReading(sample) : sample
})

function openSection(id: SettingsSection): void {
  activeSection.value = id
  mobileInDetail.value = true
}

function handleHeaderBack(): void {
  if (mobileInDetail.value) {
    mobileInDetail.value = false
    return
  }
  emit('back')
}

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
  const isAndroid = typeof navigator !== 'undefined' && /Android/i.test(navigator.userAgent)
  snackbar.show(isAndroid ? '图标已保存，返回桌面后生效' : '应用图标已更新')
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
    <!-- ReadYou Minimal Top Bar -->
    <header
      class="flex items-center justify-between gap-2 min-h-14 px-3 pt-[env(safe-area-inset-top)] border-b border-outline-variant/30 bg-surface-container-low shrink-0 select-none"
    >
      <div class="flex items-center gap-1.5 min-w-0">
        <MdIconButton title="返回" @click="handleHeaderBack">
          <LuArrowLeft class="size-5" />
        </MdIconButton>
        <span class="text-title-medium font-medium text-on-surface truncate lg:hidden">
          {{ mobileInDetail ? activeSectionMeta.title : '设置' }}
        </span>
        <span class="hidden lg:inline text-title-medium font-medium text-on-surface">
          设置
        </span>
      </div>
    </header>

    <!-- Adaptive Two-Pane (Desktop) / Stacked Master-Detail (Mobile) -->
    <div class="flex-1 min-h-0 flex overflow-hidden">
      <!-- Left Settings Group List (ReadYou SettingsPage) -->
      <div
        class="w-full lg:w-80 xl:w-88 shrink-0 overflow-y-auto lg:border-r lg:border-outline-variant/35 px-4 py-5 select-none"
        :class="mobileInDetail ? 'hidden lg:block' : 'block'"
      >
        <div class="px-3 pt-2 pb-6">
          <h1 class="text-display-small font-normal text-on-surface tracking-tight">设置</h1>
        </div>

        <div class="flex flex-col gap-1.5">
          <button
            v-for="item in sections"
            :key="item.id"
            type="button"
            class="w-full flex items-center gap-4 px-4 py-4 rounded-corner-xl text-left transition-colors cursor-pointer"
            :class="
              activeSection === item.id
                ? 'lg:bg-secondary-container lg:text-on-secondary-container hover:bg-on-surface/6'
                : 'text-on-surface hover:bg-on-surface/6'
            "
            @click="openSection(item.id)"
          >
            <div
              class="size-10 rounded-corner-full flex items-center justify-center shrink-0"
              :class="
                activeSection === item.id
                  ? 'lg:bg-primary lg:text-on-primary bg-surface-container-high text-on-surface-variant'
                  : 'bg-surface-container-high text-on-surface-variant'
              "
            >
              <component :is="item.icon" class="size-5" />
            </div>
            <div class="min-w-0 flex-1">
              <div class="text-title-medium font-medium leading-snug truncate">
                {{ item.title }}
              </div>
              <div class="text-body-small opacity-75 truncate mt-0.5">
                {{ item.desc }}
              </div>
            </div>
            <LuChevronRight class="size-4.5 opacity-50 shrink-0 lg:hidden" />
          </button>
        </div>
      </div>

      <!-- Right Detail Sub-Page -->
      <div
        class="flex-1 min-w-0 overflow-y-auto px-4 sm:px-8 py-6 pb-[max(2rem,env(safe-area-inset-bottom))]"
        :class="mobileInDetail ? 'block' : 'hidden lg:block'"
      >
        <div class="w-full max-w-2xl mx-auto flex flex-col gap-5">
          <div class="px-1 pt-1 pb-2">
            <h2 class="text-headline-medium font-normal text-on-surface">
              {{ activeSectionMeta.title }}
            </h2>
            <p class="text-body-medium text-on-surface-variant mt-1">
              {{ activeSectionMeta.desc }}
            </p>
          </div>

          <!-- 1. Accounts Sub-Page -->
          <template v-if="activeSection === 'accounts'">
            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-4">
              <div class="flex flex-wrap items-center justify-between gap-2">
                <span class="text-title-medium text-on-surface">已连接账户</span>
                <MdButton size="sm" variant="tonal" @click="emit('addAccount')">
                  <LuPlus class="size-4" />
                  <span>添加账户</span>
                </MdButton>
              </div>

              <div class="flex flex-col gap-2.5">
                <div
                  v-for="acc in client.accounts"
                  :key="acc.id"
                  class="flex items-center justify-between gap-3 px-4 py-3.5 rounded-corner-lg-increased border transition-colors cursor-pointer"
                  :class="
                    client.activeAccountId === acc.id
                      ? 'bg-secondary-container/75 border-primary/40 text-on-secondary-container'
                      : 'bg-surface-container-high border-transparent hover:bg-surface-container-highest text-on-surface'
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
                </div>
              </div>
            </MdCard>
          </template>

          <!-- 2. Color & Style Sub-Page -->
          <template v-else-if="activeSection === 'color'">
            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-5">
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <MdSelect
                  :model-value="theme.mode"
                  :label="t('settings.themeMode')"
                  :options="modeOptions"
                  @update:model-value="onModeChange"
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
            </MdCard>

            <!-- Local Custom Fonts Import -->
            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-3">
              <div class="flex items-center justify-between gap-3">
                <div class="min-w-0">
                  <h3 class="text-title-medium text-on-surface">{{ t('settings.customFonts') }}</h3>
                  <p class="text-body-small text-on-surface-variant mt-0.5">
                    支持导入 TTF、OTF、WOFF、WOFF2 字体，用于界面与正文排版
                  </p>
                </div>
                <label
                  class="inline-flex items-center gap-1.5 px-3.5 h-9 rounded-corner-full bg-secondary-container text-on-secondary-container text-label-large font-medium cursor-pointer shrink-0 hover:brightness-95 transition"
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

              <div v-if="uploadedFonts.length > 0" class="flex flex-col gap-2 pt-1">
                <div
                  v-for="f in uploadedFonts"
                  :key="f.id"
                  class="flex flex-wrap items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-md bg-surface-container-low border border-outline-variant/35"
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

            <!-- App Icon Switcher -->
            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-3.5">
              <h3 class="text-title-medium text-on-surface">{{ t('settings.appIcon') }}</h3>
              <div class="grid grid-cols-2 sm:grid-cols-4 gap-2.5">
                <button
                  v-for="preset in APP_ICON_PRESETS"
                  :key="preset.id"
                  type="button"
                  class="flex items-center gap-2.5 p-2.5 rounded-corner-lg border transition-colors cursor-pointer text-left"
                  :class="
                    theme.appIcon === preset.id
                      ? 'bg-secondary-container/75 border-primary text-on-secondary-container'
                      : 'bg-surface-container-low border-outline-variant/40 text-on-surface hover:bg-surface-container-high'
                  "
                  @click="onSelectAppIcon(preset.id)"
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

            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-3.5">
              <h3 class="text-title-medium text-on-surface">{{ t('settings.seedColor') }}</h3>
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
                  @click="theme.setSeed(preset.hex)"
                >
                  <LuCheck
                    v-if="theme.seed.toLowerCase() === preset.hex.toLowerCase()"
                    class="size-5 text-white"
                  />
                </button>

                <MdColorPicker
                  :model-value="theme.seed"
                  :label="t('settings.customSeed')"
                  @update:model-value="(hex) => hex && theme.setSeed(hex)"
                />
              </div>
            </MdCard>
          </template>

          <!-- 3. Reading Style Sub-Page (with ReadYou Live Preview) -->
          <template v-else-if="activeSection === 'reading'">
            <!-- Live Typography Preview Card -->
            <MdCard
              variant="filled"
              padding="lg"
              class="rounded-corner-xl border border-outline-variant/40 bg-surface-container-low"
            >
              <div class="text-label-medium text-primary mb-2">实时预览</div>
              <div :style="previewStyle" class="flex flex-col gap-2 text-on-surface">
                <h3 class="text-[1.25em] font-semibold leading-snug">
                  阅读排版预览
                </h3>
                <!-- eslint-disable-next-line vue/no-v-html -->
                <div class="text-on-surface/90" v-html="previewBodyHtml" />
              </div>
            </MdCard>

            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-5">
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <div class="flex items-end gap-2">
                  <MdSelect
                    class="flex-1 min-w-0"
                    :model-value="client.readerPrefs.fontFamily"
                    label="正文字体"
                    searchable
                    search-placeholder="搜索系统或已导入字体..."
                    :options="fontOptions"
                    @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                  />
                  <label
                    title="导入字体文件（TTF / OTF / WOFF / WOFF2）"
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

              <div class="flex flex-col gap-1.5">
                <div class="flex justify-between text-label-large">
                  <span class="text-on-surface-variant">字号</span>
                  <span class="text-primary font-medium">{{ client.readerPrefs.fontSize }}px</span>
                </div>
                <MdSlider
                  v-model="client.readerPrefs.fontSize"
                  :min="14"
                  :max="24"
                  :step="1"
                  aria-label="字号"
                />
              </div>

              <div class="flex flex-col gap-1.5">
                <div class="flex justify-between text-label-large">
                  <span class="text-on-surface-variant">行高</span>
                  <span class="text-primary font-medium">
                    {{ client.readerPrefs.lineHeight.toFixed(1) }}
                  </span>
                </div>
                <MdSlider
                  v-model="client.readerPrefs.lineHeight"
                  :min="1.4"
                  :max="2.2"
                  :step="0.1"
                  aria-label="行高"
                />
              </div>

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

          <!-- 4. Language & About Sub-Page -->
          <template v-else>
            <MdCard variant="elevated" padding="lg" shape="xl" class="flex flex-col gap-4">
              <MdSelect
                :model-value="String(locale)"
                :label="t('settings.language')"
                :options="languageOptions"
                @update:model-value="onLocaleChange"
              />
            </MdCard>

            <MdCard variant="elevated" padding="lg" shape="xl" class="flex items-center gap-3.5">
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
