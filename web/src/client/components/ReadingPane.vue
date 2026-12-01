<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuArrowLeft,
  LuBookOpen,
  LuExternalLink,
  LuType,
} from 'vue-icons-plus/lu'
import { MdEmptyState, MdIconButton } from '@/components/ui'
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
  <main class="flex-1 min-w-0 min-h-0 flex-col bg-surface overflow-hidden select-text">
    <template v-if="entry">
      <!-- Calm MD3 Top App Bar (ReadYou-style: blends with surface, elevates on scroll) -->
      <header
        class="relative shrink-0 select-none transition-colors duration-150"
        :class="isScrolled ? 'bg-surface-container' : 'bg-surface'"
      >
        <div
          class="flex items-center justify-between gap-2 min-h-14 px-3 pt-[calc(0.5rem+var(--safe-area-top))] pr-[calc(0.75rem+var(--safe-area-right))] pb-1.5"
        >
          <div class="flex items-center gap-1.5 min-w-0">
            <MdIconButton class="md:hidden shrink-0" title="返回文章流" @click="emit('back')">
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <span class="text-label-large text-on-surface-variant truncate pl-1 md:pl-3">
              {{ entry.feed_title }}
            </span>
          </div>

          <div class="flex items-center gap-0.5 shrink-0">
            <MdIconButton title="排版设置" @click="emit('openTypography')">
              <LuType class="size-4.5" />
            </MdIconButton>
            <a
              v-if="entry.url"
              :href="entry.url"
              target="_blank"
              rel="noopener noreferrer"
              title="查看原文"
              class="inline-flex items-center justify-center size-10 rounded-corner-full text-on-surface-variant hover:bg-on-surface/8 transition-colors"
            >
              <LuExternalLink class="size-4.5" />
            </a>
          </div>
        </div>
      </header>

      <!-- Editorial Reading Stage -->
      <div
        ref="scrollRef"
        class="flex-1 overflow-y-auto overflow-x-hidden px-5 sm:px-10 lg:px-14 py-7"
        @scroll.passive="onScroll"
      >
        <div class="mx-auto w-full min-w-0" :style="{ maxWidth: articleStyle.maxWidth }">
          <div class="flex flex-wrap items-center gap-2 text-label-medium text-on-surface-variant mb-3">
            <span
              class="px-2.5 py-0.5 rounded-corner-full bg-secondary-container/70 text-on-secondary-container font-medium"
            >
              {{ entry.feed_title }}
            </span>
            <span v-if="entry.author">{{ entry.author }}</span>
            <span>·</span>
            <span>{{ formatFullDate(entry.published_at) }}</span>
            <span v-if="entry.reading_time > 0">· 约 {{ entry.reading_time }} 分钟</span>
          </div>

          <h1
            class="text-headline-small sm:text-headline-medium font-semibold text-on-surface leading-snug tracking-tight break-words"
          >
            {{ entry.title }}
          </h1>

          <div class="my-6 border-t border-outline-variant/25" />

          <!-- eslint-disable-next-line vue/no-v-html -->
          <article
            class="xrss-prose text-on-surface/92"
            :style="{
              fontFamily: articleStyle.fontFamily,
              fontSize: articleStyle.fontSize,
              lineHeight: articleStyle.lineHeight,
              '--xrss-image-radius': articleStyle.imageBorderRadius,
            }"
            @click="onArticleBodyClick"
            v-html="renderedContent"
          />

          <!-- Previous / Next MD3 Tonal Navigation Cards -->
          <div
            v-if="prevEntry || nextEntry"
            class="mt-12 pt-6 border-t border-outline-variant/25 grid grid-cols-1 sm:grid-cols-2 gap-3 select-none"
          >
            <button
              v-if="prevEntry"
              type="button"
              class="flex flex-col gap-1 p-4 rounded-corner-lg-increased bg-surface-container-low hover:bg-surface-container-high border border-outline-variant/20 text-left transition-colors cursor-pointer"
              @click="emit('openEntry', prevEntry)"
            >
              <span class="text-label-small text-primary font-medium">上一篇</span>
              <span class="text-title-small text-on-surface line-clamp-2">
                {{ prevEntry.title }}
              </span>
            </button>
            <div v-else class="hidden sm:block" />

            <button
              v-if="nextEntry"
              type="button"
              class="flex flex-col gap-1 p-4 rounded-corner-lg-increased bg-surface-container-low hover:bg-surface-container-high border border-outline-variant/20 text-left sm:text-right transition-colors cursor-pointer"
              @click="emit('openEntry', nextEntry)"
            >
              <span class="text-label-small text-primary font-medium">下一篇</span>
              <span class="text-title-small text-on-surface line-clamp-2">
                {{ nextEntry.title }}
              </span>
            </button>
          </div>
        </div>
      </div>

      <!-- Docked MD3 Reading Bottom Toolbar -->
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

    <div v-else class="flex-1 flex items-center justify-center p-8 select-none">
      <MdEmptyState
        title="XRSS"
        description="从左侧选择一篇文章开始阅读。"
      >
        <template #icon><LuBookOpen class="size-7" /></template>
      </MdEmptyState>
    </div>
  </main>
</template>
