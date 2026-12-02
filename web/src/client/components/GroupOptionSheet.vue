<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuCheckCheck, LuFileText, LuFolder, LuPencil, LuTrash2 } from 'vue-icons-plus/lu'
import { Button, Dialog, Field, Separator, Sheet } from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type ClientCategoryDto } from '../api'
import { useClientStore } from '../stores/client'

const props = defineProps<{
  category: ClientCategoryDto | null
  feedCount: number
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const liveCategory = computed<ClientCategoryDto | null>(() => {
  if (!props.category) return null
  return client.sidebar.categories.find((c) => c.id === props.category!.id) ?? props.category
})

const feedsInGroup = computed(() => {
  if (!liveCategory.value) return []
  return client.sidebar.feeds.filter((f) => f.category_id === liveCategory.value!.id)
})

const otherCategories = computed(() => {
  if (!liveCategory.value) return []
  return client.orderedCategories.filter((c) => c.id !== liveCategory.value!.id)
})

const busyAction = ref<string | null>(null)
const renameDialogOpen = ref(false)
const renameValue = ref('')

const accountKind = computed(() => client.activeAccount?.kind ?? 'local')
const isEditable = computed(() => accountKind.value !== 'fever')
const canEditCrawler = computed(
  () => accountKind.value === 'local' || accountKind.value === 'miniflux',
)
const canDelete = computed(() => isEditable.value && client.sidebar.categories.length > 1)

function handleSheetClosed(): void {
  if (renameDialogOpen.value || !liveCategory.value) return
  emit('close')
}

function openRenameDialog(): void {
  if (!liveCategory.value || !isEditable.value) return
  renameValue.value = liveCategory.value.title
  renameDialogOpen.value = true
}

async function handleMarkRead(): Promise<void> {
  const target = liveCategory.value
  if (!target || busyAction.value) return
  busyAction.value = 'markRead'
  try {
    await clientApi.markAllRead(client.activeAccountId, { category_id: target.id })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('该分组已全部标记已读')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleAllParseFullContent(): Promise<void> {
  const target = liveCategory.value
  if (!target || !canEditCrawler.value || !feedsInGroup.value.length || busyAction.value) return
  const allEnabled = feedsInGroup.value.every((f) => f.crawler)
  const nextCrawler = !allEnabled
  const ok = await confirm.ask({
    title: nextCrawler ? '全部开启解析全文' : '全部关闭解析全文',
    message: `确定为「${target.title}」内的 ${feedsInGroup.value.length} 个订阅源${nextCrawler ? '开启' : '关闭'}自动解析全文吗？`,
    confirmText: '确定',
  })
  if (!ok) return
  busyAction.value = 'crawler'
  try {
    await Promise.all(
      feedsInGroup.value.map((f) =>
        clientApi.updateFeed(client.activeAccountId, f.id, {
          title: f.title,
          category_id: f.category_id,
          old_category_id: f.category_id,
          crawler: nextCrawler,
        }),
      ),
    )
    await client.loadSidebar()
    snackbar.show(nextCrawler ? '已为组内订阅源开启解析全文' : '已为组内订阅源关闭解析全文')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleMoveAllToGroup(dest: ClientCategoryDto): Promise<void> {
  const target = liveCategory.value
  if (!target || !isEditable.value || !feedsInGroup.value.length || busyAction.value) return
  const ok = await confirm.ask({
    title: '移动全部订阅源',
    message: `确定将「${target.title}」内的 ${feedsInGroup.value.length} 个订阅源全部移动到「${dest.title}」吗？`,
    confirmText: '移动',
  })
  if (!ok) return
  busyAction.value = `move:${dest.id}`
  try {
    await Promise.all(
      feedsInGroup.value.map((f) =>
        clientApi.updateFeed(client.activeAccountId, f.id, {
          title: f.title,
          category_id: dest.id,
          old_category_id: target.id,
          crawler: canEditCrawler.value ? f.crawler : undefined,
        }),
      ),
    )
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show(`已全部移至「${dest.title}」`)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleConfirmRename(): Promise<void> {
  const target = liveCategory.value
  const clean = renameValue.value.trim()
  if (!target || !clean || busyAction.value) return
  busyAction.value = 'rename'
  try {
    await clientApi.updateCategory(client.activeAccountId, target.id, clean)
    await client.loadSidebar()
    renameDialogOpen.value = false
    snackbar.show(`已重命名为「${clean}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}

async function handleDelete(): Promise<void> {
  const target = liveCategory.value
  if (!target || !canDelete.value || busyAction.value) return
  const ok = await confirm.ask({
    title: '删除分组',
    message: `确定删除分组「${target.title}」吗？组内订阅源会移至默认分组。`,
    confirmText: '删除',
    danger: true,
  })
  if (!ok) return
  busyAction.value = 'delete'
  try {
    await clientApi.deleteCategory(client.activeAccountId, target.id)
    if (client.selectedCategoryId === target.id) {
      client.selectedCategoryId = null
    }
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('分组已删除')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    busyAction.value = null
  }
}
</script>

<template>
  <Sheet :open="Boolean(liveCategory)" @close="handleSheetClosed">
    <div v-if="liveCategory" class="flex flex-col gap-5">
      <div class="flex items-center gap-3">
        <span
          class="flex size-11 shrink-0 items-center justify-center rounded-xl border border-border bg-muted/60 text-foreground"
        >
          <LuFolder class="size-5" />
        </span>

        <div class="min-w-0 flex-1">
          <button
            type="button"
            class="inline-flex max-w-full items-center gap-1.5 text-left"
            :class="isEditable ? 'cursor-pointer hover:text-primary' : ''"
            :title="isEditable ? '点击重命名' : undefined"
            @click="openRenameDialog"
          >
            <h2 class="text-base font-semibold text-foreground truncate">
              {{ liveCategory.title }}
            </h2>
            <LuPencil v-if="isEditable" class="size-3.5 shrink-0 text-muted-foreground" />
          </button>
          <p class="text-xs text-muted-foreground mt-0.5">
            {{ feedCount }} 个订阅源 · {{ liveCategory.unread_count }} 篇未读
          </p>
        </div>
      </div>

      <div v-if="isEditable && otherCategories.length && feedsInGroup.length" class="flex flex-col gap-2">
        <span class="text-xs font-medium text-muted-foreground">将组内订阅源全部移至</span>
        <div class="flex flex-wrap gap-1.5">
          <button
            v-for="dest in otherCategories"
            :key="dest.id"
            type="button"
            class="inline-flex h-8 items-center rounded-md border border-border bg-background px-2.5 text-xs font-medium text-foreground transition-colors hover:bg-accent cursor-pointer"
            :disabled="busyAction !== null"
            @click="handleMoveAllToGroup(dest)"
          >
            {{ dest.title }}
          </button>
        </div>
      </div>

      <Separator />

      <div class="flex flex-wrap items-center gap-2">
        <Button
          variant="outline"
          size="sm"
          :disabled="busyAction !== null"
          @click="handleMarkRead"
        >
          <LuCheckCheck class="size-3.5" />
          全部标为已读
        </Button>

        <Button
          v-if="canEditCrawler && feedsInGroup.length"
          variant="outline"
          size="sm"
          :disabled="busyAction !== null"
          @click="handleAllParseFullContent"
        >
          <LuFileText class="size-3.5" />
          {{ feedsInGroup.every((f) => f.crawler) ? '全部关闭解析全文' : '全部开启解析全文' }}
        </Button>

        <Button
          v-if="canDelete"
          variant="destructive"
          size="sm"
          class="ml-auto"
          :disabled="busyAction !== null"
          @click="handleDelete"
        >
          <LuTrash2 class="size-3.5" />
          删除分组
        </Button>
      </div>
    </div>
  </Sheet>

  <Dialog
    :open="renameDialogOpen"
    title="重命名分组"
    content-class="max-w-sm"
    @close="renameDialogOpen = false"
  >
    <Field v-model="renameValue" label="分组名称" @keydown.enter.prevent="handleConfirmRename" />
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
</template>
