<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuUpload } from 'vue-icons-plus/lu'
import { MdSelect } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import {
  buildReaderFontOptions,
  useClientStore,
  type ReaderFontFamily,
  type ReaderWidth,
} from '../stores/client'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const snackbar = useSnackbarStore()
const uploadingFont = ref(false)
const fileInputRef = ref<HTMLInputElement | null>(null)

const fontOptions = computed(() =>
  buildReaderFontOptions(client.systemFonts, client.readerPrefs.fontFamily),
)

const widthOptions = [
  { value: 'narrow', label: '窄栏' },
  { value: 'normal', label: '标准' },
  { value: 'wide', label: '宽栏' },
]

async function onFontFileSelected(ev: Event): Promise<void> {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  input.value = ''
  if (!file) return
  uploadingFont.value = true
  try {
    const added = await client.uploadCustomFont(file)
    client.readerPrefs.fontFamily = `font:${added.id}`
    snackbar.show(`已导入并设为正文字体：${added.name}`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    uploadingFont.value = false
  }
}

function readSliderNum(ev: Event, fallback: number): number {
  const v = Number((ev.target as { value?: number }).value)
  return Number.isFinite(v) ? v : fallback
}

function onClosed(): void {
  if (props.open) emit('close')
}
</script>

<template>
  <m3e-dialog
    class="typography-dialog"
    dismissible
    :open="open"
    @closed="onClosed"
  >
    <span slot="header">阅读排版与交互</span>

    <div class="typo-stack">
      <div class="typo-grid">
        <div class="font-picker-row">
          <MdSelect
            class="font-select"
            :model-value="client.readerPrefs.fontFamily"
            label="正文字体"
            searchable
            search-placeholder="搜索系统或已导入字体..."
            :options="fontOptions"
            @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
          />
          <m3e-button
            variant="tonal"
            size="small"
            :disabled="uploadingFont"
            title="导入字体文件（TTF / OTF / WOFF / WOFF2）"
            class="import-btn"
            @click="fileInputRef?.click()"
          >
            <LuUpload slot="icon" class="icon-sm" />
            导入
          </m3e-button>
          <input
            ref="fileInputRef"
            type="file"
            accept="*/*"
            class="hidden-file"
            :disabled="uploadingFont"
            @change="onFontFileSelected"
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
            @change="(e: Event) => (client.readerPrefs.bionicReading = Boolean((e.target as { checked?: boolean }).checked))"
          />
        </label>

        <label class="switch-row">
          <span class="switch-text">
            <span class="md-body-large switch-title">列表封面缩略图</span>
            <span class="md-body-small switch-desc">在文章流卡片右侧预览首图</span>
          </span>
          <m3e-switch
            icons="selected"
            :checked="client.readerPrefs.showThumbnails"
            @change="(e: Event) => (client.readerPrefs.showThumbnails = Boolean((e.target as { checked?: boolean }).checked))"
          />
        </label>

        <label class="switch-row">
          <span class="switch-text">
            <span class="md-body-large switch-title">打开文章时自动标为已读</span>
          </span>
          <m3e-switch
            icons="selected"
            :checked="client.readerPrefs.markReadOnOpen"
            @change="(e: Event) => (client.readerPrefs.markReadOnOpen = Boolean((e.target as { checked?: boolean }).checked))"
          />
        </label>
      </div>
    </div>

    <div slot="actions" class="dialog-actions">
      <m3e-button variant="filled" @click="emit('close')">完成</m3e-button>
    </div>
  </m3e-dialog>
</template>

<style scoped>
.typography-dialog {
  --m3e-dialog-max-width: min(36rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(21rem, calc(100vw - 2rem));
}

.typo-stack {
  display: flex;
  flex-direction: column;
  gap: 1.125rem;
}

.typo-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.875rem;
  align-items: end;
}

@media (min-width: 600px) {
  .typo-grid {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.font-picker-row {
  display: flex;
  align-items: flex-end;
  gap: 0.5rem;
  min-width: 0;
}

.font-select {
  flex: 1;
  min-width: 0;
}

.import-btn {
  flex-shrink: 0;
  margin-bottom: 0.35rem;
}

.hidden-file {
  display: none;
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

.slider-label {
  color: var(--md-sys-color-on-surface-variant);
}

.slider-val {
  color: var(--md-sys-color-primary);
  font-weight: 500;
}

.full-slider {
  width: 100%;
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

.dialog-actions {
  display: flex;
  justify-content: flex-end;
}

.icon-sm {
  width: 1rem;
  height: 1rem;
}
</style>
