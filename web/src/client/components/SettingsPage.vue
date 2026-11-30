<script setup lang="ts">
import { computed, ref } from 'vue'
import { useI18n } from 'vue-i18n'
import {
  LuArrowLeft,
  LuCheck,
  LuChevronRight,
  LuGlobe,
  LuPalette,
  LuPlus,
  LuTrash2,
  LuType,
  LuUser,
} from 'vue-icons-plus/lu'
import {
  MdButton,
  MdCard,
  MdColorPicker,
  MdIconButton,
  MdSelect,
  MdSlider,
  MdSwitch,
} from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { SEED_PRESETS, useThemeStore } from '@/stores/theme'
import type { ThemeMode } from '@/theme/md3'
import { clientApi, type PublicAccountDto } from '../api'
import { useClientStore, type ReaderFontFamily, type ReaderWidth } from '../stores/client'
import { applyBionicReading } from '../utils/reading'

const emit = defineEmits<{
  back: []
  addAccount: []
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
const mobileInDetail = ref(false)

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
    desc: '色彩模式、AMOLED 纯黑与 Material You 动态取色',
    icon: LuPalette,
  },
  {
    id: 'reading' as const,
    title: '阅读与排版',
    desc: '字体、字号、行高、仿生阅读与交互偏好',
    icon: LuType,
  },
  {
    id: 'language' as const,
    title: '语言与关于',
    desc: locale.value === 'zh-CN' ? '简体中文 · XRSS Reader' : 'English · XRSS Reader',
    icon: LuGlobe,
  },
])

const activeSectionMeta = computed(
  () => sections.value.find((s) => s.id === activeSection.value) ?? sections.value[0]!,
)

const modeOptions = computed(() => [
  { value: 'system', label: t('settings.modeSystem') },
  { value: 'light', label: t('settings.modeLight') },
  { value: 'dark', label: t('settings.modeDark') },
])

const languageOptions = [
  { value: 'zh-CN', label: '简体中文' },
  { value: 'en-US', label: 'English' },
]

const fontOptions = [
  { value: 'sans', label: '无衬线 Sans' },
  { value: 'serif', label: '衬线 Serif' },
  { value: 'mono', label: '等宽 Mono' },
]

const widthOptions = [
  { value: 'narrow', label: '窄栏 (Compact)' },
  { value: 'normal', label: '标准 (Standard)' },
  { value: 'wide', label: '宽栏 (Wide)' },
]

const previewStyle = computed(() => {
  const p = client.readerPrefs
  const family =
    p.fontFamily === 'serif'
      ? 'Georgia, "Noto Serif SC", "Songti SC", serif'
      : p.fontFamily === 'mono'
        ? '"JetBrains Mono", ui-monospace, monospace'
        : 'var(--font-sans)'
  return {
    fontFamily: family,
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
    title: '移除账户 / Remove Account',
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
            class="w-full flex items-center gap-4 px-4 py-4 rounded-[24px] text-left transition-colors cursor-pointer"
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
            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-4">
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
                  class="flex items-center justify-between gap-3 px-4 py-3.5 rounded-[20px] border transition-colors cursor-pointer"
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
                      {{ acc.kind.toUpperCase() }}
                      {{ acc.base_url ? `· ${acc.base_url}` : '· Offline SQLite' }}
                    </div>
                  </div>
                  <MdIconButton
                    v-if="acc.kind !== 'local'"
                    title="移除账户"
                    @click.stop="removeAccount(acc)"
                  >
                    <LuTrash2 class="size-4 text-error" />
                  </MdIconButton>
                </div>
              </div>
            </MdCard>
          </template>

          <!-- 2. Color & Style Sub-Page -->
          <template v-else-if="activeSection === 'color'">
            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-5">
              <MdSelect
                :model-value="theme.mode"
                :label="t('settings.themeMode')"
                :options="modeOptions"
                @update:model-value="onModeChange"
              />

              <MdSwitch
                :model-value="theme.amoledDark"
                :label="t('settings.amoledDark')"
                :description="t('settings.amoledHint')"
                @update:model-value="theme.setAmoledDark"
              />
            </MdCard>

            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-3.5">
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
              class="rounded-[24px] border border-outline-variant/40 bg-surface-container-low"
            >
              <div class="text-label-medium text-primary mb-2">实时预览 / Preview</div>
              <div :style="previewStyle" class="flex flex-col gap-2 text-on-surface">
                <h3 class="text-[1.25em] font-semibold leading-snug">
                  Material You 阅读排版预览
                </h3>
                <!-- eslint-disable-next-line vue/no-v-html -->
                <div class="text-on-surface/90" v-html="previewBodyHtml" />
              </div>
            </MdCard>

            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-5">
              <div class="grid grid-cols-1 sm:grid-cols-2 gap-4">
                <MdSelect
                  :model-value="client.readerPrefs.fontFamily"
                  label="字体风格 / Font"
                  :options="fontOptions"
                  @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
                />
                <MdSelect
                  :model-value="client.readerPrefs.maxWidth"
                  label="正文宽度 / Width"
                  :options="widthOptions"
                  @update:model-value="(v) => (client.readerPrefs.maxWidth = v as ReaderWidth)"
                />
              </div>

              <div class="flex flex-col gap-1.5">
                <div class="flex justify-between text-label-large">
                  <span class="text-on-surface-variant">字号 / Font Size</span>
                  <span class="text-primary font-medium">{{ client.readerPrefs.fontSize }}px</span>
                </div>
                <MdSlider
                  v-model="client.readerPrefs.fontSize"
                  :min="14"
                  :max="24"
                  :step="1"
                  aria-label="Font size"
                />
              </div>

              <div class="flex flex-col gap-1.5">
                <div class="flex justify-between text-label-large">
                  <span class="text-on-surface-variant">行高 / Line Height</span>
                  <span class="text-primary font-medium">
                    {{ client.readerPrefs.lineHeight.toFixed(1) }}
                  </span>
                </div>
                <MdSlider
                  v-model="client.readerPrefs.lineHeight"
                  :min="1.4"
                  :max="2.2"
                  :step="0.1"
                  aria-label="Line height"
                />
              </div>

              <div class="flex flex-col gap-3 pt-2 border-t border-outline-variant/35">
                <MdSwitch
                  v-model="client.readerPrefs.bionicReading"
                  label="仿生阅读 / Bionic Reading"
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
            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-4">
              <MdSelect
                :model-value="String(locale)"
                :label="t('settings.language')"
                :options="languageOptions"
                @update:model-value="onLocaleChange"
              />
            </MdCard>

            <MdCard variant="filled" padding="lg" class="rounded-[24px] flex flex-col gap-2">
              <div class="text-title-medium text-on-surface">XRSS Reader</div>
              <p class="text-body-small text-on-surface-variant leading-relaxed">
                基于 Tauri v2 + Vue 3 + Material Design 3 构建的跨平台 RSS 阅读客户端，支持离线 SQLite 账户、XRSS / Miniflux v1、Fever API 与 Google Reader / FreshRSS 同步协议。
              </p>
            </MdCard>
          </template>
        </div>
      </div>
    </div>
  </section>
</template>
