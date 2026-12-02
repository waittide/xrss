<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuArrowLeft,
  LuBookOpen,
  LuExternalLink,
  LuType,
} from 'vue-icons-plus/lu'
import { Badge, Button, EmptyState, Separator } from '@/components/ui'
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
  <main class="reading-pane flex h-full min-h-0 flex-1 flex-col overflow-hidden bg-background text-foreground">
    <template v-if="entry">
      <header
        class="shrink-0 border-b transition-colors pt-[var(--safe-area-top)] select-none"
        :class="isScrolled ? 'border-border bg-background/95 backdrop-blur-sm' : 'border-transparent bg-background'"
      >
        <div class="flex h-13 items-center justify-between gap-2 px-3 md:px-5">
          <div class="flex items-center gap-2 min-w-0">
            <Button
              variant="ghost"
              size="icon-sm"
              class="md:hidden shrink-0"
              title="返回文章流"
              aria-label="返回文章流"
              @click="emit('back')"
            >
              <LuArrowLeft class="size-4.5" />
            </Button>
            <span class="truncate text-xs font-medium text-muted-foreground">
              {{ entry.feed_title }}
            </span>
          </div>

          <div class="flex items-center gap-1 shrink-0">
            <Button
              variant="ghost"
              size="icon-sm"
              title="排版设置"
              aria-label="排版设置"
              @click="emit('openTypography')"
            >
              <LuType class="size-4" />
            </Button>
            <a
              v-if="entry.url"
              :href="entry.url"
              target="_blank"
              rel="noopener noreferrer"
              title="查看原文"
              aria-label="查看原文"
              class="inline-flex size-8 items-center justify-center rounded-md text-foreground transition-colors hover:bg-accent hover:text-accent-foreground"
            >
              <LuExternalLink class="size-4" />
            </a>
          </div>
        </div>
      </header>

      <div ref="scrollRef" class="flex-1 min-h-0 overflow-y-auto px-5 py-6 sm:px-8 md:px-10" @scroll.passive="onScroll">
        <div class="mx-auto w-full select-text" :style="{ maxWidth: articleStyle.maxWidth }">
          <div class="flex flex-wrap items-center gap-x-2 gap-y-1 text-xs text-muted-foreground">
            <Badge variant="secondary">{{ entry.feed_title }}</Badge>
            <span v-if="entry.author">{{ entry.author }}</span>
            <span>·</span>
            <span>{{ formatFullDate(entry.published_at) }}</span>
            <span v-if="entry.reading_time > 0">· 约 {{ entry.reading_time }} 分钟</span>
          </div>

          <h1 class="mt-3 text-2xl sm:text-[1.75rem] font-bold leading-snug tracking-tight text-foreground">
            {{ entry.title }}
          </h1>

          <Separator class="my-5" />

          <!-- eslint-disable-next-line vue/no-v-html -->
          <article
            class="xrss-prose"
            :style="{
              fontFamily: articleStyle.fontFamily,
              fontSize: articleStyle.fontSize,
              lineHeight: articleStyle.lineHeight,
              '--xrss-image-radius': articleStyle.imageBorderRadius,
            }"
            @click="onArticleBodyClick"
            v-html="renderedContent"
          />

          <div v-if="prevEntry || nextEntry" class="mt-10 grid grid-cols-1 sm:grid-cols-2 gap-3 border-t border-border pt-6">
            <button
              v-if="prevEntry"
              type="button"
              class="flex flex-col gap-1 rounded-lg border border-border bg-card p-3.5 text-left transition-colors hover:bg-accent cursor-pointer"
              @click="emit('openEntry', prevEntry)"
            >
              <span class="text-xs text-muted-foreground">上一篇</span>
              <span class="line-clamp-2 text-sm font-medium text-foreground">{{ prevEntry.title }}</span>
            </button>
            <div v-else class="hidden sm:block" />

            <button
              v-if="nextEntry"
              type="button"
              class="flex flex-col gap-1 rounded-lg border border-border bg-card p-3.5 text-left sm:text-right transition-colors hover:bg-accent cursor-pointer"
              @click="emit('openEntry', nextEntry)"
            >
              <span class="text-xs text-muted-foreground">下一篇</span>
              <span class="line-clamp-2 text-sm font-medium text-foreground">{{ nextEntry.title }}</span>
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

    <div v-else class="flex flex-1 items-center justify-center">
      <EmptyState title="XRSS" description="从左侧选择一篇文章开始阅读。">
        <template #icon><LuBookOpen class="size-6" /></template>
      </EmptyState>
    </div>
  </main>
</template>
