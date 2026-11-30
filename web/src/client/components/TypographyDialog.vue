<script setup lang="ts">
import { MdButton, MdChip, MdDialog, MdSwitch } from '@/components/ui'
import { useClientStore, type ReaderFontFamily, type ReaderWidth } from '../stores/client'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()

const fonts: { id: ReaderFontFamily; label: string }[] = [
  { id: 'sans', label: '无衬线 Sans' },
  { id: 'serif', label: '衬线 Serif' },
  { id: 'mono', label: '等宽 Mono' },
]

const widths: { id: ReaderWidth; label: string }[] = [
  { id: 'narrow', label: '窄栏' },
  { id: 'normal', label: '标准' },
  { id: 'wide', label: '宽栏' },
]
</script>

<template>
  <MdDialog :open="open" title="阅读排版与交互 / Reading Style" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <div class="flex flex-col gap-2">
        <span class="text-label-large text-on-surface-variant">字体风格 / Font</span>
        <div class="flex flex-wrap gap-2">
          <MdChip
            v-for="f in fonts"
            :key="f.id"
            :selected="client.readerPrefs.fontFamily === f.id"
            @click="client.readerPrefs.fontFamily = f.id"
          >
            {{ f.label }}
          </MdChip>
        </div>
      </div>

      <div class="flex flex-col gap-2">
        <div class="flex justify-between text-label-large">
          <span class="text-on-surface-variant">字号 / Font Size</span>
          <span class="text-primary font-medium">{{ client.readerPrefs.fontSize }}px</span>
        </div>
        <input
          v-model.number="client.readerPrefs.fontSize"
          type="range"
          min="14"
          max="24"
          step="1"
          class="w-full accent-primary cursor-pointer"
        />
      </div>

      <div class="flex flex-col gap-2">
        <div class="flex justify-between text-label-large">
          <span class="text-on-surface-variant">行高 / Line Height</span>
          <span class="text-primary font-medium">{{ client.readerPrefs.lineHeight.toFixed(1) }}</span>
        </div>
        <input
          v-model.number="client.readerPrefs.lineHeight"
          type="range"
          min="1.4"
          max="2.2"
          step="0.1"
          class="w-full accent-primary cursor-pointer"
        />
      </div>

      <div class="flex flex-col gap-2">
        <span class="text-label-large text-on-surface-variant">正文宽度 / Width</span>
        <div class="flex flex-wrap gap-2">
          <MdChip
            v-for="w in widths"
            :key="w.id"
            :selected="client.readerPrefs.maxWidth === w.id"
            @click="client.readerPrefs.maxWidth = w.id"
          >
            {{ w.label }}
          </MdChip>
        </div>
      </div>

      <div class="flex flex-col gap-2 pt-2 border-t border-outline-variant/40">
        <MdSwitch
          v-model="client.readerPrefs.bionicReading"
          label="仿生阅读 / Bionic Reading"
          description="加粗英文单词前半段以提升扫读速度（参考 ReadYou）"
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
