<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuUpload } from 'vue-icons-plus/lu'
import { MdButton, MdDialog, MdSelect, MdSlider, MdSwitch } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import {
  buildReaderFontOptions,
  useClientStore,
  type ReaderFontFamily,
  type ReaderWidth,
} from '../stores/client'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const snackbar = useSnackbarStore()
const uploadingFont = ref(false)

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
</script>

<template>
  <MdDialog :open="open" title="阅读排版与交互" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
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
              @change="onFontFileSelected"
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

      <div class="flex flex-col gap-1.5">
        <div class="flex justify-between text-label-large">
          <span class="text-on-surface-variant">图片圆角</span>
          <span class="text-primary font-medium">{{ client.readerPrefs.imageBorderRadius }}px</span>
        </div>
        <MdSlider
          v-model="client.readerPrefs.imageBorderRadius"
          :min="0"
          :max="32"
          :step="2"
          aria-label="图片圆角"
        />
      </div>

      <div class="flex flex-col gap-2 pt-2 border-t border-outline-variant/40">
        <MdSwitch
          v-model="client.readerPrefs.bionicReading"
          label="仿生阅读"
          description="加粗英文单词前半段以提升扫读速度"
        />
        <MdSwitch
          v-model="client.readerPrefs.showThumbnails"
          label="列表封面缩略图"
          description="在文章流卡片右侧预览首图"
        />
        <MdSwitch
          v-model="client.readerPrefs.markReadOnOpen"
          label="打开文章时自动标为已读"
        />
      </div>
    </div>

    <template #actions>
      <MdButton @click="emit('close')">完成</MdButton>
    </template>
  </MdDialog>
</template>
