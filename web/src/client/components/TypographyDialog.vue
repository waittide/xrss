<script setup lang="ts">
import { computed } from 'vue'
import { MdButton, MdDialog, MdSelect, MdSlider, MdSwitch } from '@/components/ui'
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

const fontOptions = computed(() =>
  buildReaderFontOptions(client.systemFonts, client.readerPrefs.fontFamily),
)

const widthOptions = [
  { value: 'narrow', label: '窄栏' },
  { value: 'normal', label: '标准' },
  { value: 'wide', label: '宽栏' },
]
</script>

<template>
  <MdDialog :open="open" title="阅读排版与交互" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
        <MdSelect
          :model-value="client.readerPrefs.fontFamily"
          label="正文字体"
          searchable
          search-placeholder="搜索系统字体..."
          :options="fontOptions"
          @update:model-value="(v) => (client.readerPrefs.fontFamily = v as ReaderFontFamily)"
        />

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
