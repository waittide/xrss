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
import { Button } from '@/components/ui'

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
    class="shrink-0 border-t border-border bg-background/95 backdrop-blur-sm px-2 pt-1.5 pb-[max(0.375rem,var(--safe-area-bottom))] select-none"
  >
    <div class="mx-auto flex max-w-md items-center justify-around">
      <Button
        :variant="isUnread ? 'secondary' : 'ghost'"
        size="icon"
        :title="isUnread ? '标记已读' : '标记未读'"
        :aria-label="isUnread ? '标记已读' : '标记未读'"
        @click="emit('toggleRead')"
      >
        <LuCircleDot v-if="isUnread" class="size-[1.15rem] text-primary" />
        <LuCircle v-else class="size-[1.15rem]" />
      </Button>

      <Button
        :variant="isStarred ? 'secondary' : 'ghost'"
        size="icon"
        :title="isStarred ? '取消星标' : '添加星标'"
        :aria-label="isStarred ? '取消星标' : '添加星标'"
        @click="emit('toggleStar')"
      >
        <LuStar
          class="size-[1.15rem]"
          :class="isStarred ? 'fill-primary text-primary' : ''"
        />
      </Button>

      <Button
        variant="ghost"
        size="icon"
        title="下一篇"
        aria-label="下一篇"
        :disabled="!hasNext"
        @click="emit('nextArticle')"
      >
        <LuChevronDown class="size-[1.15rem]" />
      </Button>

      <Button
        variant="ghost"
        size="icon"
        title="抓取全文"
        aria-label="抓取全文"
        :disabled="fetchingFull"
        @click="emit('fetchFull')"
      >
        <LuFileText
          class="size-[1.15rem]"
          :class="fetchingFull ? 'animate-pulse text-primary' : ''"
        />
      </Button>

      <Button
        :variant="bionicActive ? 'secondary' : 'ghost'"
        size="icon"
        title="仿生阅读"
        aria-label="仿生阅读"
        @click="emit('toggleBionic')"
      >
        <LuSparkles
          class="size-[1.15rem]"
          :class="bionicActive ? 'text-primary' : ''"
        />
      </Button>

      <Button
        :variant="speaking ? 'secondary' : 'ghost'"
        size="icon"
        :title="speaking ? '停止朗读' : '语音朗读'"
        :aria-label="speaking ? '停止朗读' : '语音朗读'"
        @click="emit('toggleTts')"
      >
        <LuVolumeX v-if="speaking" class="size-[1.15rem] text-primary" />
        <LuVolume2 v-else class="size-[1.15rem]" />
      </Button>
    </div>
  </footer>
</template>
