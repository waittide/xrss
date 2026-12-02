<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuArrowLeft,
  LuBookOpen,
  LuExternalLink,
  LuType,
} from 'vue-icons-plus/lu'
import { MdEmptyState } from '@/components/ui'
import type { ClientEntryDto } from '../api'
import { resolveReaderFontFamily, useClientStore } from '../stores/client'
import { enhanceArticleHtml } from '../utils/reading'
import ReadingBottomBar from './ReadingBottomBar.vue'

const props = defineProps<{
  entry: ClientEntryDto | null
  prevEntry: ClientEntryDto | null
  nextEntry: ClientEntryDto | null
  speaking: boolean
  fetchingFull: boolean
}>()

const emit = defineEmits<{
  back: []
  openTypography: []
  openEntry: [entry: ClientEntryDto]
  toggleRead: [entry: ClientEntryDto]
  toggleStar: [entry: ClientEntryDto]
  fetchFull: [entry: ClientEntryDto]
  toggleTts: []
  openImage: [src: string]
}>()

const client = useClientStore()
const scrollRef = ref<HTMLElement | null>(null)
const isScrolled = ref(false)

watch(
  () => props.entry?.id,
  () => {
    isScrolled.value = false
    if (scrollRef.value) {
      scrollRef.value.scrollTop = 0
    }
  },
)

function onScroll(): void {
  const el = scrollRef.value
  if (!el) return
  isScrolled.value = el.scrollTop > 4
}

const renderedContent = computed(() => {
  const html = props.entry?.content || ''
  if (!html) return ''
  return enhanceArticleHtml(html, { bionicReading: client.readerPrefs.bionicReading })
})

const articleStyle = computed(() => {
  const p = client.readerPrefs
  const maxWidth =
    p.maxWidth === 'narrow' ? '58ch' : p.maxWidth === 'wide' ? '82ch' : '68ch'
  const imageRadius = Math.max(0, Math.min(32, Number(p.imageBorderRadius ?? 12)))
  return {
    fontFamily: resolveReaderFontFamily(p.fontFamily),
    fontSize: `${p.fontSize}px`,
    lineHeight: String(p.lineHeight),
    imageBorderRadius: `${imageRadius}px`,
    maxWidth,
  }
})

function formatFullDate(iso: string): string {
  const d = new Date(iso)
  if (Number.isNaN(d.getTime())) return iso
  return d.toLocaleString()
}

function onArticleBodyClick(e: MouseEvent): void {
  const target = e.target as HTMLElement | null
  if (target && target.tagName === 'IMG') {
    const src = (target as HTMLImageElement).src
    if (src) {
      e.preventDefault()
      emit('openImage', src)
    }
  }
}
</script>

<template>
  <main class="reading-pane">
    <template v-if="entry">
      <header class="reading-header" :class="{ 'is-scrolled': isScrolled }">
        <div class="header-inner">
          <div class="header-left">
            <m3e-icon-button
              class="compact-back-btn"
              title="返回文章流"
              aria-label="返回文章流"
              @click="emit('back')"
            >
              <LuArrowLeft class="icon-md" />
            </m3e-icon-button>
            <span class="md-label-large feed-label">
              {{ entry.feed_title }}
            </span>
          </div>

          <div class="header-actions">
            <m3e-icon-button
              title="排版设置"
              aria-label="排版设置"
              @click="emit('openTypography')"
            >
              <LuType class="icon-sm" />
            </m3e-icon-button>
            <m3e-icon-button
              v-if="entry.url"
              :href="entry.url"
              target="_blank"
              rel="noopener noreferrer"
              title="查看原文"
              aria-label="查看原文"
            >
              <LuExternalLink class="icon-sm" />
            </m3e-icon-button>
          </div>
        </div>
      </header>

      <div ref="scrollRef" class="reading-scroll" @scroll.passive="onScroll">
        <div class="article-container" :style="{ maxWidth: articleStyle.maxWidth }">
          <div class="article-meta md-label-medium">
            <span class="feed-pill">{{ entry.feed_title }}</span>
            <span v-if="entry.author">{{ entry.author }}</span>
            <span>·</span>
            <span>{{ formatFullDate(entry.published_at) }}</span>
            <span v-if="entry.reading_time > 0">· 约 {{ entry.reading_time }} 分钟</span>
          </div>

          <h1 class="article-title">{{ entry.title }}</h1>

          <m3e-divider class="title-divider" />

          <!-- eslint-disable-next-line vue/no-v-html -->
          <article
            class="xrss-prose article-body"
            :style="{
              fontFamily: articleStyle.fontFamily,
              fontSize: articleStyle.fontSize,
              lineHeight: articleStyle.lineHeight,
              '--xrss-image-radius': articleStyle.imageBorderRadius,
            }"
            @click="onArticleBodyClick"
            v-html="renderedContent"
          />

          <div v-if="prevEntry || nextEntry" class="article-nav">
            <button
              v-if="prevEntry"
              type="button"
              class="nav-card"
              @click="emit('openEntry', prevEntry)"
            >
              <span class="md-label-small nav-label">上一篇</span>
              <span class="md-title-small nav-title">{{ prevEntry.title }}</span>
            </button>
            <div v-else class="nav-spacer" />

            <button
              v-if="nextEntry"
              type="button"
              class="nav-card nav-card-next"
              @click="emit('openEntry', nextEntry)"
            >
              <span class="md-label-small nav-label">下一篇</span>
              <span class="md-title-small nav-title">{{ nextEntry.title }}</span>
            </button>
          </div>
        </div>
      </div>

      <ReadingBottomBar
        :is-unread="entry.status === 'unread'"
        :is-starred="entry.starred"
        :has-next="Boolean(nextEntry)"
        :bionic-active="client.readerPrefs.bionicReading"
        :speaking="speaking"
        :fetching-full="fetchingFull"
        @toggle-read="emit('toggleRead', entry)"
        @toggle-star="emit('toggleStar', entry)"
        @next-article="nextEntry && emit('openEntry', nextEntry)"
        @fetch-full="emit('fetchFull', entry)"
        @toggle-bionic="client.readerPrefs.bionicReading = !client.readerPrefs.bionicReading"
        @toggle-tts="emit('toggleTts')"
      />
    </template>

    <div v-else class="empty-stage">
      <MdEmptyState
        title="XRSS"
        description="从左侧选择一篇文章开始阅读。"
      >
        <template #icon><LuBookOpen class="icon-xl" /></template>
      </MdEmptyState>
    </div>
  </main>
</template>

<style scoped>
.reading-pane {
  display: flex;
  flex-direction: column;
  flex: 1;
  min-width: 0;
  min-height: 0;
  height: 100%;
  background: var(--md-sys-color-surface);
  overflow: hidden;
  user-select: text;
}

.reading-header {
  position: relative;
  flex-shrink: 0;
  user-select: none;
  background: var(--md-sys-color-surface);
  transition: background-color 150ms var(--md-sys-motion-easing-standard);
}

.reading-header.is-scrolled {
  background: var(--md-sys-color-surface-container);
}

.header-inner {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  min-height: 3.5rem;
  padding: calc(0.5rem + var(--safe-area-top)) calc(0.75rem + var(--safe-area-right)) 0.375rem 0.75rem;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.375rem;
  min-width: 0;
}

.compact-back-btn {
  flex-shrink: 0;
}

@media (min-width: 840px) {
  .compact-back-btn {
    display: none;
  }
}

.feed-label {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  padding-left: 0.25rem;
}

@media (min-width: 840px) {
  .feed-label {
    padding-left: 0.75rem;
  }
}

.header-actions {
  display: flex;
  align-items: center;
  gap: 0.125rem;
  flex-shrink: 0;
}

.reading-scroll {
  flex: 1;
  min-height: 0;
  overflow-y: auto;
  overflow-x: hidden;
  padding: 1.75rem 1.25rem;
}

@media (min-width: 600px) {
  .reading-scroll {
    padding-inline: 2.5rem;
  }
}

@media (min-width: 1200px) {
  .reading-scroll {
    padding-inline: 3.5rem;
  }
}

.article-container {
  margin-inline: auto;
  width: 100%;
  min-width: 0;
}

.article-meta {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  color: var(--md-sys-color-on-surface-variant);
  margin-bottom: 0.75rem;
}

.feed-pill {
  padding: 0.125rem 0.625rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 75%, transparent);
  color: var(--md-sys-color-on-secondary-container);
  font-weight: 500;
}

.article-title {
  font-size: 1.5rem;
  line-height: 1.32;
  font-weight: 600;
  letter-spacing: -0.01em;
  color: var(--md-sys-color-on-surface);
  overflow-wrap: break-word;
}

@media (min-width: 600px) {
  .article-title {
    font-size: 1.75rem;
  }
}

.title-divider {
  margin-block: 1.5rem;
}

.article-body {
  color: color-mix(in srgb, var(--md-sys-color-on-surface) 92%, transparent);
}

.article-nav {
  margin-top: 3rem;
  padding-top: 1.5rem;
  border-top: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 28%, transparent);
  display: grid;
  grid-template-columns: 1fr;
  gap: 0.75rem;
  user-select: none;
}

@media (min-width: 600px) {
  .article-nav {
    grid-template-columns: repeat(2, minmax(0, 1fr));
  }
}

.nav-spacer {
  display: none;
}

@media (min-width: 600px) {
  .nav-spacer {
    display: block;
  }
}

.nav-card {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  padding: 1rem;
  border-radius: var(--md-sys-shape-corner-large-increased);
  background: var(--md-sys-color-surface-container-low);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 22%, transparent);
  text-align: left;
  cursor: pointer;
  transition: background-color 150ms ease;
}

.nav-card:hover {
  background: var(--md-sys-color-surface-container-high);
}

@media (min-width: 600px) {
  .nav-card-next {
    text-align: right;
  }
}

.nav-label {
  color: var(--md-sys-color-primary);
  font-weight: 500;
}

.nav-title {
  color: var(--md-sys-color-on-surface);
  display: -webkit-box;
  -webkit-line-clamp: 2;
  -webkit-box-orient: vertical;
  overflow: hidden;
}

.empty-stage {
  flex: 1;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2rem;
  user-select: none;
}

.icon-sm { width: 1.125rem; height: 1.125rem; }
.icon-md { width: 1.25rem; height: 1.25rem; }
.icon-xl { width: 1.75rem; height: 1.75rem; }
</style>
