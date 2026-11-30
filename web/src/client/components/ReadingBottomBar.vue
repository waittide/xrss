<script setup lang="ts">
import {
  LuChevronDown,
  LuCircle,
  LuCircleDot,
  LuFileText,
  LuSparkles,
  LuStar,
  LuVolume2,
  LuVolumeX,
} from 'vue-icons-plus/lu'
import { MdIconButton } from '@/components/ui'

defineProps<{
  isUnread: boolean
  isStarred: boolean
  hasNext: boolean
  bionicActive: boolean
  speaking: boolean
  fetchingFull: boolean
}>()

const emit = defineEmits<{
  toggleRead: []
  toggleStar: []
  nextArticle: []
  fetchFull: []
  toggleBionic: []
  toggleTts: []
}>()
</script>

<template>
  <footer
    class="shrink-0 flex items-center justify-around h-auto bg-surface-container border-t border-outline-variant/35 px-2 pt-2 pb-[max(0.5rem,env(safe-area-inset-bottom))] select-none"
  >
    <MdIconButton
      :title="isUnread ? '标记已读' : '标记未读'"
      :active="isUnread"
      @click="emit('toggleRead')"
    >
      <LuCircleDot v-if="isUnread" class="size-5 text-primary" />
      <LuCircle v-else class="size-5" />
    </MdIconButton>

    <MdIconButton
      :title="isStarred ? '取消星标' : '添加星标'"
      :active="isStarred"
      @click="emit('toggleStar')"
    >
      <LuStar class="size-5" :class="isStarred ? 'fill-current text-primary' : ''" />
    </MdIconButton>

    <MdIconButton
      title="下一篇"
      :disabled="!hasNext"
      @click="emit('nextArticle')"
    >
      <LuChevronDown class="size-5" />
    </MdIconButton>

    <MdIconButton
      title="抓取全文"
      :disabled="fetchingFull"
      @click="emit('fetchFull')"
    >
      <LuFileText class="size-5" :class="fetchingFull ? 'animate-pulse text-primary' : ''" />
    </MdIconButton>

    <MdIconButton
      title="仿生阅读 (Bionic Reading)"
      :active="bionicActive"
      @click="emit('toggleBionic')"
    >
      <LuSparkles class="size-5" />
    </MdIconButton>

    <MdIconButton
      :title="speaking ? '停止朗读' : '语音朗读 (TTS)'"
      :active="speaking"
      @click="emit('toggleTts')"
    >
      <LuVolumeX v-if="speaking" class="size-5 text-primary" />
      <LuVolume2 v-else class="size-5" />
    </MdIconButton>
  </footer>
</template>
