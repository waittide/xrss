<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuUpload } from 'vue-icons-plus/lu'
import { Button, Dialog, Select, Separator, Slider, Switch } from '@/components/ui'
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
</script>

<template>
  <Dialog :open="open" title="阅读排版与交互" content-class="max-w-xl" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-4 items-end">
        <div class="flex items-end gap-2 min-w-0">
          <Select
            class="flex-1 min-w-0"
            :model-value="client.readerPrefs.fontFamily"
            label="正文字体"
            searchable
            search-placeholder="搜索系统或已导入字体..."
            :options="fontOptions"
            @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
          />
          <Button
            variant="secondary"
            size="sm"
            class="h-9 shrink-0"
            :disabled="uploadingFont"
            title="导入字体文件（TTF / OTF / WOFF / WOFF2）"
            @click="fileInputRef?.click()"
          >
            <LuUpload class="size-3.5" />
            导入
          </Button>
          <input
            ref="fileInputRef"
            type="file"
            accept="*/*"
            class="hidden"
            :disabled="uploadingFont"
            @change="onFontFileSelected"
          />
        </div>

        <Select
          :model-value="client.readerPrefs.maxWidth"
          label="正文宽度"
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

      <div class="flex flex-col gap-3.5">
        <div class="flex items-center justify-between gap-4">
          <div class="flex flex-col gap-0.5 min-w-0">
            <span class="text-sm font-medium text-foreground">仿生阅读</span>
            <span class="text-xs text-muted-foreground">加粗英文单词前半段以提升扫读速度</span>
          </div>
          <Switch
            :model-value="client.readerPrefs.bionicReading"
            @update:model-value="(v) => (client.readerPrefs.bionicReading = v)"
          />
        </div>

        <div class="flex items-center justify-between gap-4">
          <div class="flex flex-col gap-0.5 min-w-0">
            <span class="text-sm font-medium text-foreground">列表封面缩略图</span>
            <span class="text-xs text-muted-foreground">在文章流卡片右侧预览首图</span>
          </div>
          <Switch
            :model-value="client.readerPrefs.showThumbnails"
            @update:model-value="(v) => (client.readerPrefs.showThumbnails = v)"
          />
        </div>

        <div class="flex items-center justify-between gap-4">
          <div class="flex flex-col gap-0.5 min-w-0">
            <span class="text-sm font-medium text-foreground">打开文章时自动标为已读</span>
          </div>
          <Switch
            :model-value="client.readerPrefs.markReadOnOpen"
            @update:model-value="(v) => (client.readerPrefs.markReadOnOpen = v)"
          />
        </div>
      </div>
    </div>

    <template #footer>
      <Button size="sm" @click="emit('close')">完成</Button>
    </template>
  </Dialog>
</template>
