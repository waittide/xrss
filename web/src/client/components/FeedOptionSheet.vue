<script setup lang="ts">
import { computed, ref } from 'vue'
import {
  LuCheck,
  LuCheckCheck,
  LuFileText,
  LuPencil,
  LuPlus,
  LuRefreshCw,
  LuTrash2,
} from 'vue-icons-plus/lu'
import { MdBottomSheet, MdButton, MdDialog, MdTextField } from '@/components/ui'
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

// Always reflect the freshest feed state from sidebar so instant-apply actions update live.
const liveFeed = computed<ClientFeedDto | null>(() => {
  if (!props.feed) return null
  return client.sidebar.feeds.find((f) => f.id === props.feed!.id) ?? props.feed
})

const busyAction = ref<string | null>(null)
const renameDialogOpen = ref(false)
const renameValue = ref('')
const urlDialogOpen = ref(false)
const urlValue = ref('')
const newGroupDialogOpen = ref(false)
const newGroupName = ref('')

const accountKind = computed(() => client.activeAccount?.kind ?? 'local')
const isEditable = computed(() => accountKind.value !== 'fever')
const canEditFeedUrl = computed(
  () => accountKind.value === 'local' || accountKind.value === 'miniflux',
)
const canEditCrawler = computed(
  () => accountKind.value === 'local' || accountKind.value === 'miniflux',
)

const sortedCategories = computed(() =>
  [...client.sidebar.categories].sort((a, b) => a.title.localeCompare(b.title)),
)

const hasSubDialogOpen = computed(
  () => renameDialogOpen.value || urlDialogOpen.value || newGroupDialogOpen.value,
)

function handleSheetClose(): void {
  if (hasSubDialogOpen.value) return
  emit('close')
}

function feedInitial(name: string): string {
  const clean = name.trim()
  return clean ? clean.slice(0, 1).toUpperCase() : 'R'
}

function openRenameDialog(): void {
  if (!liveFeed.value || !isEditable.value) return
  renameValue.value = liveFeed.value.title
  renameDialogOpen.value = true
}

function openUrlDialog(): void {
  if (!liveFeed.value || !canEditFeedUrl.value) return
  urlValue.value = liveFeed.value.feed_url
  urlDialogOpen.value = true
}

function openNewGroupDialog(): void {
  if (!isEditable.value) return
  newGroupName.value = ''
  newGroupDialogOpen.value = true
}

async function copyFeedUrl(): Promise<void> {
  const url = liveFeed.value?.feed_url
  if (!url) return
  try {
    await navigator.clipboard.writeText(url)
    snackbar.show('已复制订阅地址')
  } catch {
    snackbar.show(url)
  }
}

async function handleToggleCrawler(): Promise<void> {
  const target = liveFeed.value
  if (!target || !canEditCrawler.value || busyAction.value) return
  busyAction.value = 'crawler'
  try {
    const next = !target.crawler
    await clientApi.updateFeed(client.activeAccountId, target.id, {
      title: target.title,
      category_id: target.category_id,
      old_category_id: target.category_id,
      crawler: next,
    })
    await client.loadSidebar()
    snackbar.show(next ? '已开启自动解析全文' : '已关闭自动解析全文')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleRefreshFeed(): Promise<void> {
  const target = liveFeed.value
  if (!target || busyAction.value) return
  busyAction.value = 'refresh'
  try {
    await clientApi.refreshFeed(client.activeAccountId, target.id)
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('订阅源已刷新')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleMarkFeedRead(): Promise<void> {
  const target = liveFeed.value
  if (!target || busyAction.value) return
  busyAction.value = 'markRead'
  try {
    await clientApi.markAllRead(client.activeAccountId, { feed_id: target.id })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('已全部标记已读')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleMoveToGroup(categoryId: string): Promise<void> {
  const target = liveFeed.value
  if (!target || !isEditable.value || busyAction.value) return
  if (target.category_id === categoryId) return
  busyAction.value = `group:${categoryId}`
  try {
    await clientApi.updateFeed(client.activeAccountId, target.id, {
      title: target.title,
      category_id: categoryId,
      old_category_id: target.category_id,
      crawler: canEditCrawler.value ? target.crawler : undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    const groupTitle = sortedCategories.value.find((c) => c.id === categoryId)?.title ?? ''
    snackbar.show(groupTitle ? `已移至「${groupTitle}」` : '已移动分组')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleConfirmRename(): Promise<void> {
  const target = liveFeed.value
  const clean = renameValue.value.trim()
  if (!target || !clean || busyAction.value) return
  busyAction.value = 'rename'
  try {
    await clientApi.updateFeed(client.activeAccountId, target.id, {
      title: clean,
      category_id: target.category_id,
      old_category_id: target.category_id,
      crawler: canEditCrawler.value ? target.crawler : undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    renameDialogOpen.value = false
    snackbar.show(`已重命名为「${clean}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleConfirmChangeUrl(): Promise<void> {
  const target = liveFeed.value
  const clean = urlValue.value.trim()
  if (!target || !clean || busyAction.value) return
  busyAction.value = 'url'
  try {
    await clientApi.updateFeed(client.activeAccountId, target.id, {
      title: target.title,
      feed_url: clean,
      category_id: target.category_id,
      old_category_id: target.category_id,
      crawler: canEditCrawler.value ? target.crawler : undefined,
    })
    await client.loadSidebar()
    urlDialogOpen.value = false
    snackbar.show('订阅地址已更新')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleConfirmNewGroup(): Promise<void> {
  const target = liveFeed.value
  const clean = newGroupName.value.trim()
  if (!target || !clean || busyAction.value) return
  busyAction.value = 'newGroup'
  try {
    const created = await clientApi.createCategory(client.activeAccountId, clean)
    await clientApi.updateFeed(client.activeAccountId, target.id, {
      title: target.title,
      category_id: created.id,
      old_category_id: target.category_id,
      crawler: canEditCrawler.value ? target.crawler : undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    newGroupDialogOpen.value = false
    newGroupName.value = ''
    snackbar.show(`已创建并移至「${created.title}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleUnsubscribe(): Promise<void> {
  const target = liveFeed.value
  if (!target || busyAction.value) return
  const ok = await confirm.ask({
    title: '取消订阅',
    message: `确定取消订阅「${target.title}」吗？`,
    confirmText: '取消订阅',
    danger: true,
  })
  if (!ok) return
  busyAction.value = 'delete'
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
    busyAction.value = null
  }
}
</script>

<template>
  <MdBottomSheet :open="Boolean(liveFeed)" @close="handleSheetClose">
    <div v-if="liveFeed" class="flex flex-col pt-2 sm:pt-6">
      <!-- ReadYou Centered Feed Identity Header -->
      <div class="flex flex-col items-center text-center">
        <button
          type="button"
          title="点击刷新此订阅源"
          class="size-10 rounded-corner-md overflow-hidden flex items-center justify-center shrink-0 cursor-pointer transition-transform active:scale-95"
          :disabled="busyAction !== null"
          @click="handleRefreshFeed"
        >
          <img
            v-if="liveFeed.icon_url"
            :src="liveFeed.icon_url"
            alt=""
            class="size-full object-cover bg-surface-container-high"
          />
          <span
            v-else
            class="size-full bg-primary-container text-on-primary-container text-title-medium font-semibold flex items-center justify-center"
          >
            {{ feedInitial(liveFeed.title) }}
          </span>
        </button>

        <button
          type="button"
          class="mt-3 max-w-full inline-flex items-center justify-center gap-1.5 px-2 py-0.5 rounded-corner-sm transition-opacity"
          :class="isEditable ? 'cursor-pointer hover:opacity-75' : 'cursor-default'"
          :title="isEditable ? '点击重命名' : undefined"
          @click="openRenameDialog"
        >
          <h2 class="text-headline-small font-normal text-on-surface truncate">
            {{ liveFeed.title }}
          </h2>
          <LuPencil v-if="isEditable" class="size-3.5 text-on-surface-variant/70 shrink-0" />
        </button>

        <div class="mt-1.5 max-w-full flex items-center justify-center gap-1">
          <button
            type="button"
            class="max-w-[280px] sm:max-w-[340px] px-1.5 py-0.5 rounded-corner-sm text-body-medium text-on-surface-variant/75 hover:bg-on-surface/6 truncate cursor-pointer transition-colors"
            title="点击复制订阅地址"
            @click="copyFeedUrl"
          >
            {{ liveFeed.feed_url }}
          </button>
          <button
            v-if="canEditFeedUrl"
            type="button"
            title="修改订阅地址"
            class="size-7 rounded-corner-full inline-flex items-center justify-center text-on-surface-variant/75 hover:bg-on-surface/8 hover:text-on-surface cursor-pointer shrink-0 transition-colors"
            @click="openUrlDialog"
          >
            <LuPencil class="size-3.5" />
          </button>
        </div>
      </div>

      <!-- ReadYou Section 1: Reading Page -->
      <div v-if="canEditCrawler" class="mt-6 flex flex-col gap-2.5">
        <div class="text-label-large font-medium text-primary">阅读</div>
        <div class="flex flex-wrap items-center gap-2.5">
          <button
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            :class="
              liveFeed.crawler
                ? 'bg-primary-container text-on-primary-container'
                : 'bg-surface-container-highest text-on-surface hover:bg-secondary-container/70'
            "
            @click="handleToggleCrawler"
          >
            <LuFileText v-if="liveFeed.crawler" class="size-4 shrink-0" />
            <span>解析全文</span>
          </button>
        </div>
      </div>

      <!-- ReadYou Section 2: Preset Actions -->
      <div class="mt-6 flex flex-col gap-2.5">
        <div class="text-label-large font-medium text-primary">预设</div>
        <div class="flex flex-wrap items-center gap-2.5">
          <button
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-surface-container-highest text-on-surface hover:bg-secondary-container/70 text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleRefreshFeed"
          >
            <LuRefreshCw
              class="size-4 shrink-0"
              :class="busyAction === 'refresh' ? 'animate-spin' : ''"
            />
            <span>刷新订阅</span>
          </button>

          <button
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-surface-container-highest text-on-surface hover:bg-secondary-container/70 text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleMarkFeedRead"
          >
            <LuCheckCheck class="size-4 shrink-0" />
            <span>标为已读</span>
          </button>

          <button
            v-if="isEditable"
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-surface-container-highest text-error hover:bg-error-container hover:text-on-error-container text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleUnsubscribe"
          >
            <LuTrash2 class="size-4 shrink-0" />
            <span>取消订阅</span>
          </button>
        </div>
      </div>

      <!-- ReadYou Section 3: Move to Group -->
      <div v-if="isEditable" class="mt-6 flex flex-col gap-2.5 pb-1">
        <div class="text-label-large font-medium text-primary">移动到分组</div>
        <div class="flex flex-wrap items-center gap-2.5">
          <button
            v-for="cat in sortedCategories"
            :key="cat.id"
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-1.5 h-9 px-4 rounded-corner-full text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            :class="
              liveFeed.category_id === cat.id
                ? 'bg-primary-container text-on-primary-container'
                : 'bg-surface-container-highest text-on-surface hover:bg-secondary-container/70'
            "
            @click="handleMoveToGroup(cat.id)"
          >
            <LuCheck v-if="liveFeed.category_id === cat.id" class="size-4 shrink-0" />
            <span>{{ cat.title }}</span>
          </button>

          <button
            type="button"
            title="新建分组"
            :disabled="busyAction !== null"
            class="size-9 rounded-corner-full bg-surface-container-highest text-on-surface-variant hover:bg-secondary-container hover:text-on-secondary-container inline-flex items-center justify-center transition-colors cursor-pointer disabled:opacity-60"
            @click="openNewGroupDialog"
          >
            <LuPlus class="size-4.5" />
          </button>
        </div>
      </div>

      <p
        v-else
        class="mt-6 text-body-small text-on-surface-variant bg-surface-container rounded-corner-lg px-4 py-3 text-center"
      >
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑订阅源。
      </p>
    </div>
  </MdBottomSheet>

  <!-- Rename Feed Dialog -->
  <MdDialog :open="renameDialogOpen" title="重命名订阅源" max-width="max-w-sm" @close="renameDialogOpen = false">
    <MdTextField
      v-model="renameValue"
      label="订阅源名称"
      @keydown.enter.prevent="handleConfirmRename"
    />
    <template #actions>
      <MdButton variant="text" @click="renameDialogOpen = false">取消</MdButton>
      <MdButton
        :loading="busyAction === 'rename'"
        :disabled="!renameValue.trim()"
        @click="handleConfirmRename"
      >
        保存
      </MdButton>
    </template>
  </MdDialog>

  <!-- Change Feed URL Dialog -->
  <MdDialog :open="urlDialogOpen" title="修改订阅地址" max-width="max-w-sm" @close="urlDialogOpen = false">
    <MdTextField
      v-model="urlValue"
      label="订阅地址"
      @keydown.enter.prevent="handleConfirmChangeUrl"
    />
    <template #actions>
      <MdButton variant="text" @click="urlDialogOpen = false">取消</MdButton>
      <MdButton
        :loading="busyAction === 'url'"
        :disabled="!urlValue.trim()"
        @click="handleConfirmChangeUrl"
      >
        保存
      </MdButton>
    </template>
  </MdDialog>

  <!-- New Group Dialog -->
  <MdDialog :open="newGroupDialogOpen" title="新建分组" max-width="max-w-sm" @close="newGroupDialogOpen = false">
    <MdTextField
      v-model="newGroupName"
      label="分组名称"
      placeholder="输入新分组名称"
      @keydown.enter.prevent="handleConfirmNewGroup"
    />
    <template #actions>
      <MdButton variant="text" @click="newGroupDialogOpen = false">取消</MdButton>
      <MdButton
        :loading="busyAction === 'newGroup'"
        :disabled="!newGroupName.trim()"
        @click="handleConfirmNewGroup"
      >
        创建
      </MdButton>
    </template>
  </MdDialog>
</template>
