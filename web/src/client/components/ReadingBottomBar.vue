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
  <footer class="reading-bottom-bar">
    <m3e-toolbar variant="standard" class="toolbar-inner">
      <m3e-icon-button
        :title="isUnread ? '标记已读' : '标记未读'"
        :aria-label="isUnread ? '标记已读' : '标记未读'"
        :variant="isUnread ? 'tonal' : 'standard'"
        @click="emit('toggleRead')"
      >
        <LuCircleDot v-if="isUnread" class="bar-icon is-primary" />
        <LuCircle v-else class="bar-icon" />
      </m3e-icon-button>

      <m3e-icon-button
        :title="isStarred ? '取消星标' : '添加星标'"
        :aria-label="isStarred ? '取消星标' : '添加星标'"
        :variant="isStarred ? 'tonal' : 'standard'"
        @click="emit('toggleStar')"
      >
        <LuStar class="bar-icon" :class="{ 'is-starred': isStarred }" />
      </m3e-icon-button>

      <m3e-icon-button
        title="下一篇"
        aria-label="下一篇"
        :disabled="!hasNext"
        @click="emit('nextArticle')"
      >
        <LuChevronDown class="bar-icon" />
      </m3e-icon-button>

      <m3e-icon-button
        title="抓取全文"
        aria-label="抓取全文"
        :disabled="fetchingFull"
        @click="emit('fetchFull')"
      >
        <LuFileText class="bar-icon" :class="{ 'is-pulsing': fetchingFull }" />
      </m3e-icon-button>

      <m3e-icon-button
        title="仿生阅读"
        aria-label="仿生阅读"
        :variant="bionicActive ? 'tonal' : 'standard'"
        @click="emit('toggleBionic')"
      >
        <LuSparkles class="bar-icon" :class="{ 'is-primary': bionicActive }" />
      </m3e-icon-button>

      <m3e-icon-button
        :title="speaking ? '停止朗读' : '语音朗读'"
        :aria-label="speaking ? '停止朗读' : '语音朗读'"
        :variant="speaking ? 'tonal' : 'standard'"
        @click="emit('toggleTts')"
      >
        <LuVolumeX v-if="speaking" class="bar-icon is-primary" />
        <LuVolume2 v-else class="bar-icon" />
      </m3e-icon-button>
    </m3e-toolbar>
  </footer>
</template>

<style scoped>
.reading-bottom-bar {
  flex-shrink: 0;
  background: var(--md-sys-color-surface-container);
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 35%, transparent);
  padding: 0.375rem 0.5rem max(0.375rem, var(--safe-area-bottom));
  user-select: none;
}

.toolbar-inner {
  width: 100%;
  display: flex;
  align-items: center;
  justify-content: space-around;
  --m3e-toolbar-container-color: transparent;
}

.bar-icon {
  width: 1.25rem;
  height: 1.25rem;
}

.is-primary {
  color: var(--md-sys-color-primary);
}

.is-starred {
  fill: currentColor;
  color: var(--md-sys-color-primary);
}

.is-pulsing {
  color: var(--md-sys-color-primary);
  animation: xrss-pulse 1.2s ease-in-out infinite;
}

@keyframes xrss-pulse {
  0%, 100% { opacity: 1; }
  50% { opacity: 0.45; }
}
</style>
