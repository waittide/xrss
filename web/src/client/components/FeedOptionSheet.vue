<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuCheck,
  LuCheckCheck,
  LuCopy,
  LuFolderPlus,
  LuRefreshCw,
  LuTrash2,
} from 'vue-icons-plus/lu'
import {
  MdBottomSheet,
  MdButton,
  MdChip,
  MdIconButton,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type ClientFeedDto } from '../api'
import { useClientStore } from '../stores/client'

const props = defineProps<{
  feed: ClientFeedDto | null
}>()

const emit = defineEmits<{
  close: []
  deleted: [feedId: string]
}>()

const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const title = ref('')
const feedUrl = ref('')
const categoryId = ref('')
const crawler = ref(false)
const newCategoryName = ref('')
const creatingCategory = ref(false)
const showNewCategoryInput = ref(false)

const saving = ref(false)
const refreshing = ref(false)
const markingRead = ref(false)
const deleting = ref(false)

const accountKind = computed(() => client.activeAccount?.kind ?? 'local')
const isEditable = computed(() => accountKind.value !== 'fever')
const canEditFeedUrl = computed(
  () => accountKind.value === 'local' || accountKind.value === 'miniflux',
)
const canEditCrawler = computed(
  () => accountKind.value === 'local' || accountKind.value === 'miniflux',
)

watch(
  () => props.feed,
  (f) => {
    if (!f) return
    title.value = f.title
    feedUrl.value = f.feed_url
    categoryId.value = f.category_id
    crawler.value = Boolean(f.crawler)
    newCategoryName.value = ''
    showNewCategoryInput.value = false
  },
  { immediate: true },
)

const displayDomain = computed(() => {
  const raw = props.feed?.site_url || props.feed?.feed_url || ''
  try {
    return new URL(raw).host
  } catch {
    return raw
  }
})

function feedInitial(name: string): string {
  const clean = name.trim()
  return clean ? clean.slice(0, 1).toUpperCase() : 'R'
}

async function copyFeedUrl(): Promise<void> {
  const url = props.feed?.feed_url
  if (!url) return
  try {
    await navigator.clipboard.writeText(url)
    snackbar.show('已复制订阅地址')
  } catch {
    snackbar.show('复制失败', 'error')
  }
}

async function handleRefreshFeed(): Promise<void> {
  if (!props.feed || refreshing.value) return
  refreshing.value = true
  try {
    await clientApi.refreshFeed(client.activeAccountId, props.feed.id)
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('订阅源已刷新')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    refreshing.value = false
  }
}

async function handleMarkFeedRead(): Promise<void> {
  if (!props.feed || markingRead.value) return
  markingRead.value = true
  try {
    await clientApi.markAllRead(client.activeAccountId, { feed_id: props.feed.id })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('已全部标记已读')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    markingRead.value = false
  }
}

async function handleCreateCategory(): Promise<void> {
  const name = newCategoryName.value.trim()
  if (!name || creatingCategory.value) return
  creatingCategory.value = true
  try {
    const created = await clientApi.createCategory(client.activeAccountId, name)
    await client.loadSidebar()
    categoryId.value = created.id
    newCategoryName.value = ''
    showNewCategoryInput.value = false
    snackbar.show(`已创建分组「${created.title}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    creatingCategory.value = false
  }
}

async function handleSave(): Promise<void> {
  if (!props.feed || saving.value) return
  const cleanTitle = title.value.trim()
  if (!cleanTitle) {
    snackbar.show('订阅源名称不能为空', 'error')
    return
  }
  saving.value = true
  try {
    await clientApi.updateFeed(client.activeAccountId, props.feed.id, {
      title: cleanTitle,
      feed_url: canEditFeedUrl.value ? feedUrl.value.trim() || undefined : undefined,
      category_id: categoryId.value || undefined,
      old_category_id: props.feed.category_id,
      crawler: canEditCrawler.value ? crawler.value : undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('订阅源已更新')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    saving.value = false
  }
}

async function handleDelete(): Promise<void> {
  if (!props.feed || deleting.value) return
  const target = props.feed
  const ok = await confirm.ask({
    title: '取消订阅',
    message: `确定取消订阅「${target.title}」吗？`,
    confirmText: '取消订阅',
    danger: true,
  })
  if (!ok) return
  deleting.value = true
  try {
    await clientApi.deleteFeed(client.activeAccountId, target.id)
    if (client.selectedFeedId === target.id) {
      client.selectedFeedId = null
    }
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('已取消订阅')
    emit('deleted', target.id)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    deleting.value = false
  }
}
</script>

<template>
  <MdBottomSheet :open="Boolean(feed)" @close="emit('close')">
    <template #header>
      <div v-if="feed" class="flex items-center gap-3.5 min-w-0 flex-1">
        <img
          v-if="feed.icon_url"
          :src="feed.icon_url"
          alt=""
          class="size-11 rounded-corner-md object-cover shrink-0 bg-surface-container-high"
        />
        <span
          v-else
          class="size-11 rounded-corner-md bg-primary-container text-on-primary-container text-title-medium font-semibold flex items-center justify-center shrink-0"
        >
          {{ feedInitial(feed.title) }}
        </span>
        <div class="min-w-0 flex-1">
          <h2 class="text-title-medium font-semibold text-on-surface truncate">
            {{ feed.title }}
          </h2>
          <div class="flex items-center gap-1 mt-0.5">
            <span class="text-body-small text-on-surface-variant truncate">
              {{ displayDomain }}
            </span>
            <MdIconButton size="sm" title="复制订阅地址" @click="copyFeedUrl">
              <LuCopy class="size-3.5" />
            </MdIconButton>
          </div>
        </div>
      </div>
    </template>

    <div v-if="feed" class="flex flex-col gap-5 pt-1">
      <!-- Quick MD3 Tonal Action Pair -->
      <div class="grid grid-cols-2 gap-2.5">
        <button
          type="button"
          :disabled="refreshing"
          class="flex items-center justify-center gap-2 h-11 px-4 rounded-corner-lg bg-secondary-container/70 text-on-secondary-container hover:bg-secondary-container text-label-large font-medium transition-colors cursor-pointer disabled:opacity-50"
          @click="handleRefreshFeed"
        >
          <LuRefreshCw class="size-4" :class="refreshing ? 'animate-spin' : ''" />
          <span>刷新此源</span>
        </button>

        <button
          type="button"
          :disabled="markingRead"
          class="flex items-center justify-center gap-2 h-11 px-4 rounded-corner-lg bg-surface-container-high text-on-surface hover:bg-surface-container-highest text-label-large font-medium transition-colors cursor-pointer disabled:opacity-50"
          @click="handleMarkFeedRead"
        >
          <LuCheckCheck class="size-4" />
          <span>标为已读</span>
        </button>
      </div>

      <!-- Editable Form (Local / Miniflux / Google Reader) -->
      <template v-if="isEditable">
        <div class="flex flex-col gap-3.5">
          <MdTextField v-model="title" label="订阅源名称" />
          <MdTextField
            v-if="canEditFeedUrl"
            v-model="feedUrl"
            label="订阅地址"
          />
          <MdSwitch
            v-if="canEditCrawler"
            v-model="crawler"
            label="自动抓取全文"
            description="刷新文章时自动提取原文完整正文"
          />
        </div>

        <!-- Move to Group Chips -->
        <div class="flex flex-col gap-2.5">
          <div class="flex items-center justify-between">
            <span class="text-label-large text-on-surface-variant">所属分组</span>
            <button
              type="button"
              class="inline-flex items-center gap-1 text-label-medium text-primary hover:underline cursor-pointer"
              @click="showNewCategoryInput = !showNewCategoryInput"
            >
              <LuFolderPlus class="size-3.5" />
              <span>新建分组</span>
            </button>
          </div>

          <div v-if="showNewCategoryInput" class="flex items-center gap-2">
            <MdTextField
              v-model="newCategoryName"
              placeholder="输入新分组名称"
              class="flex-1"
              @keydown.enter.prevent="handleCreateCategory"
            />
            <MdButton
              variant="tonal"
              size="sm"
              :loading="creatingCategory"
              :disabled="!newCategoryName.trim()"
              @click="handleCreateCategory"
            >
              添加
            </MdButton>
          </div>

          <div class="flex flex-wrap gap-2">
            <MdChip
              v-for="cat in client.sidebar.categories"
              :key="cat.id"
              :selected="categoryId === cat.id"
              @click="categoryId = cat.id"
            >
              <LuCheck v-if="categoryId === cat.id" class="size-3.5" />
              <span>{{ cat.title }}</span>
            </MdChip>
          </div>
        </div>

        <!-- Bottom Action Bar -->
        <div class="flex items-center justify-between gap-3 pt-3 border-t border-outline-variant/35">
          <MdButton
            variant="text"
            class="text-error! hover:bg-error/10!"
            :loading="deleting"
            @click="handleDelete"
          >
            <LuTrash2 class="size-4" />
            <span>取消订阅</span>
          </MdButton>

          <div class="flex items-center gap-2">
            <MdButton variant="text" @click="emit('close')">取消</MdButton>
            <MdButton :loading="saving" @click="handleSave">保存</MdButton>
          </div>
        </div>
      </template>

      <p v-else class="text-body-small text-on-surface-variant bg-surface-container rounded-corner-lg px-4 py-3">
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑或取消订阅。
      </p>
    </div>
  </MdBottomSheet>
</template>
