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
import { applyBionicReading } from '../utils/reading'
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
const readProgress = ref(0)

watch(
  () => props.entry?.id,
  () => {
    readProgress.value = 0
    if (scrollRef.value) {
      scrollRef.value.scrollTop = 0
    }
  },
)

function onScroll(): void {
  const el = scrollRef.value
  if (!el) return
  const max = el.scrollHeight - el.clientHeight
  if (max <= 0) {
    readProgress.value = 0
    return
  }
  readProgress.value = Math.min(100, Math.max(0, (el.scrollTop / max) * 100))
}

const renderedContent = computed(() => {
  const html = props.entry?.content || ''
  if (!html) return ''
  return client.readerPrefs.bionicReading ? applyBionicReading(html) : html
})

const articleStyle = computed(() => {
  const p = client.readerPrefs
  const maxWidth =
    p.maxWidth === 'narrow' ? '58ch' : p.maxWidth === 'wide' ? '82ch' : '68ch'
  return {
    fontFamily: resolveReaderFontFamily(p.fontFamily),
    fontSize: `${p.fontSize}px`,
    lineHeight: String(p.lineHeight),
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
      <!-- Calm MD3 Top App Bar + Hairline Reading Progress -->
      <header class="relative bg-surface shrink-0 select-none">
        <div
          class="flex items-center justify-between gap-2 min-h-14 px-3 pt-[max(0.5rem,env(safe-area-inset-top))] pb-1.5"
        >
          <div class="flex items-center gap-1.5 min-w-0">
            <MdIconButton class="sm:hidden shrink-0" title="返回文章流" @click="emit('back')">
              <LuArrowLeft class="size-5" />
            </MdIconButton>
            <span class="text-label-large text-on-surface-variant truncate pl-1 sm:pl-3">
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

        <!-- Subtle MD3 Linear Reading Progress Indicator -->
        <div class="h-[2px] w-full bg-outline-variant/20 overflow-hidden">
          <div
            class="h-full bg-primary transition-[width] duration-100 ease-out"
            :style="{ width: `${readProgress}%` }"
          />
        </div>
      </header>

      <!-- Editorial Reading Stage -->
      <div
        ref="scrollRef"
        class="flex-1 overflow-y-auto px-5 sm:px-10 lg:px-14 py-7"
        @scroll.passive="onScroll"
      >
        <div class="mx-auto" :style="{ maxWidth: articleStyle.maxWidth }">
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
            class="text-headline-small sm:text-headline-medium font-semibold text-on-surface leading-snug tracking-tight"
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
