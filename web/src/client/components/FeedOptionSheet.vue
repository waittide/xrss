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
import { Button, Dialog, Field, Separator, Sheet, Switch } from '@/components/ui'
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

const sortedCategories = computed(() => client.orderedCategories)

const hasSubDialogOpen = computed(
  () => renameDialogOpen.value || urlDialogOpen.value || newGroupDialogOpen.value,
)

function handleSheetClosed(): void {
  if (hasSubDialogOpen.value || !liveFeed.value) return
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
  <Sheet :open="Boolean(liveFeed)" @close="handleSheetClosed">
    <div v-if="liveFeed" class="flex flex-col gap-5">
      <!-- Identity -->
      <div class="flex items-start gap-3">
        <button
          type="button"
          title="点击刷新此订阅源"
          class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-border bg-muted/60 overflow-hidden transition-colors hover:bg-accent cursor-pointer"
          :disabled="busyAction !== null"
          @click="handleRefreshFeed"
        >
          <img
            v-if="liveFeed.icon_url"
            :src="liveFeed.icon_url"
            alt=""
            class="size-full object-cover"
          />
          <span v-else class="text-sm font-semibold text-foreground">
            {{ feedInitial(liveFeed.title) }}
          </span>
        </button>

        <div class="min-w-0 flex-1">
          <button
            type="button"
            class="inline-flex max-w-full items-center gap-1.5 text-left"
            :class="isEditable ? 'cursor-pointer hover:text-primary' : ''"
            :title="isEditable ? '点击重命名' : undefined"
            @click="openRenameDialog"
          >
            <h2 class="text-base font-semibold text-foreground truncate">{{ liveFeed.title }}</h2>
            <LuPencil v-if="isEditable" class="size-3.5 shrink-0 text-muted-foreground" />
          </button>

          <div class="mt-0.5 flex items-center gap-1 min-w-0">
            <button
              type="button"
              class="truncate text-xs text-muted-foreground hover:text-foreground cursor-pointer"
              title="点击复制订阅地址"
              @click="copyFeedUrl"
            >
              {{ liveFeed.feed_url }}
            </button>
            <Button
              v-if="canEditFeedUrl"
              variant="ghost"
              size="icon-xs"
              title="修改订阅地址"
              aria-label="修改订阅地址"
              @click="openUrlDialog"
            >
              <LuPencil class="size-3" />
            </Button>
          </div>
        </div>
      </div>

      <!-- Crawler Toggle -->
      <div
        v-if="canEditCrawler"
        class="flex items-center justify-between gap-3 rounded-lg border border-border bg-muted/30 px-3.5 py-2.5"
      >
        <div class="flex items-center gap-2.5 min-w-0">
          <LuFileText class="size-4 shrink-0 text-muted-foreground" />
          <div class="min-w-0">
            <div class="text-sm font-medium text-foreground">自动解析全文</div>
            <div class="text-xs text-muted-foreground">刷新时自动抓取原网页正文</div>
          </div>
        </div>
        <Switch
          :model-value="Boolean(liveFeed.crawler)"
          :disabled="busyAction !== null"
          @update:model-value="handleToggleCrawler"
        />
      </div>

      <!-- Group Assignment -->
      <div v-if="isEditable && sortedCategories.length" class="flex flex-col gap-2">
        <span class="text-xs font-medium text-muted-foreground">所属分组</span>
        <div class="flex flex-wrap items-center gap-1.5">
          <button
            v-for="cat in sortedCategories"
            :key="cat.id"
            type="button"
            class="inline-flex h-8 items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium transition-colors cursor-pointer"
            :class="
              liveFeed.category_id === cat.id
                ? 'border-primary/40 bg-primary text-primary-foreground'
                : 'border-border bg-background text-foreground hover:bg-accent'
            "
            :disabled="busyAction !== null"
            @click="handleMoveToGroup(cat.id)"
          >
            <LuCheck v-if="liveFeed.category_id === cat.id" class="size-3.5" />
            {{ cat.title }}
          </button>

          <Button
            variant="outline"
            size="icon-sm"
            title="新建分组"
            aria-label="新建分组"
            :disabled="busyAction !== null"
            @click="openNewGroupDialog"
          >
            <LuPlus class="size-3.5" />
          </Button>
        </div>
      </div>

      <Separator />

      <!-- Actions -->
      <div class="flex flex-wrap items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          :disabled="busyAction !== null"
          @click="handleRefreshFeed"
        >
          <LuRefreshCw class="size-3.5" :class="busyAction === 'refresh' ? 'animate-spin' : ''" />
          刷新订阅源
        </Button>

        <Button
          variant="outline"
          size="sm"
          :disabled="busyAction !== null"
          @click="handleMarkFeedRead"
        >
          <LuCheckCheck class="size-3.5" />
          全部标为已读
        </Button>

        <Button
          v-if="isEditable"
          variant="destructive"
          size="sm"
          class="ml-auto"
          :disabled="busyAction !== null"
          @click="handleUnsubscribe"
        >
          <LuTrash2 class="size-3.5" />
          取消订阅
        </Button>
      </div>
    </div>
  </Sheet>

  <Dialog
    :open="renameDialogOpen"
    title="重命名订阅源"
    content-class="max-w-sm"
    @close="renameDialogOpen = false"
  >
    <Field v-model="renameValue" label="订阅源名称" @keydown.enter.prevent="handleConfirmRename" />
    <template #footer>
      <Button variant="ghost" size="sm" @click="renameDialogOpen = false">取消</Button>
      <Button
        size="sm"
        :disabled="busyAction !== null || !renameValue.trim()"
        @click="handleConfirmRename"
      >
        保存
      </Button>
    </template>
  </Dialog>

  <Dialog
    :open="urlDialogOpen"
    title="修改订阅地址"
    content-class="max-w-sm"
    @close="urlDialogOpen = false"
  >
    <Field
      v-model="urlValue"
      label="Feed URL"
      @keydown.enter.prevent="handleConfirmChangeUrl"
    />
    <template #footer>
      <Button variant="ghost" size="sm" @click="urlDialogOpen = false">取消</Button>
      <Button
        size="sm"
        :disabled="busyAction !== null || !urlValue.trim()"
        @click="handleConfirmChangeUrl"
      >
        保存
      </Button>
    </template>
  </Dialog>

  <Dialog
    :open="newGroupDialogOpen"
    title="新建分组并移入"
    content-class="max-w-sm"
    @close="newGroupDialogOpen = false"
  >
    <Field
      v-model="newGroupName"
      label="分组名称"
      @keydown.enter.prevent="handleConfirmNewGroup"
    />
    <template #footer>
      <Button variant="ghost" size="sm" @click="newGroupDialogOpen = false">取消</Button>
      <Button
        size="sm"
        :disabled="busyAction !== null || !newGroupName.trim()"
        @click="handleConfirmNewGroup"
      >
        创建
      </Button>
    </template>
  </Dialog>
</template>
