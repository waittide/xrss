<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuCheckCheck, LuFileText, LuFolder, LuPencil, LuTrash2 } from 'vue-icons-plus/lu'
import { MdBottomSheet, MdButton, MdDialog, MdTextField } from '@/components/ui'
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

// Always reflect the freshest category state from sidebar.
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
  return [...client.sidebar.categories]
    .filter((c) => c.id !== liveCategory.value!.id)
    .sort((a, b) => a.title.localeCompare(b.title))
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

function handleSheetClose(): void {
  if (renameDialogOpen.value) return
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
  <MdBottomSheet :open="Boolean(liveCategory)" @close="handleSheetClose">
    <div v-if="liveCategory" class="flex flex-col pt-2 sm:pt-6">
      <!-- ReadYou Centered Group Identity Header -->
      <div class="flex flex-col items-center text-center">
        <span
          class="size-10 rounded-corner-md bg-secondary-container text-on-secondary-container flex items-center justify-center shrink-0"
        >
          <LuFolder class="size-5" />
        </span>

        <button
          type="button"
          class="mt-3 max-w-full inline-flex items-center justify-center gap-1.5 px-2 py-0.5 rounded-corner-sm transition-opacity"
          :class="isEditable ? 'cursor-pointer hover:opacity-75' : 'cursor-default'"
          :title="isEditable ? '点击重命名' : undefined"
          @click="openRenameDialog"
        >
          <h2 class="text-headline-small font-normal text-on-surface truncate">
            {{ liveCategory.title }}
          </h2>
          <LuPencil v-if="isEditable" class="size-3.5 text-on-surface-variant/70 shrink-0" />
        </button>

        <p class="mt-1.5 text-body-medium text-on-surface-variant/75">
          {{ feedsInGroup.length || feedCount }} 个订阅源 · {{ liveCategory.unread_count }} 篇未读
        </p>
      </div>

      <!-- ReadYou Section 1: Preset Actions -->
      <div class="mt-6 flex flex-col gap-2.5">
        <div class="text-label-large font-medium text-primary">预设</div>
        <div class="flex flex-wrap items-center gap-2.5">
          <button
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-surface-container-highest text-on-surface hover:bg-secondary-container/70 text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleMarkRead"
          >
            <LuCheckCheck class="size-4 shrink-0" />
            <span>全部标为已读</span>
          </button>

          <button
            v-if="canEditCrawler && feedsInGroup.length > 0"
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            :class="
              feedsInGroup.every((f) => f.crawler)
                ? 'bg-primary-container text-on-primary-container'
                : 'bg-surface-container-highest text-on-surface hover:bg-secondary-container/70'
            "
            @click="handleAllParseFullContent"
          >
            <LuFileText class="size-4 shrink-0" />
            <span>解析全文</span>
          </button>

          <button
            v-if="canDelete"
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-2 h-9 px-4 rounded-corner-full bg-surface-container-highest text-error hover:bg-error-container hover:text-on-error-container text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleDelete"
          >
            <LuTrash2 class="size-4 shrink-0" />
            <span>删除分组</span>
          </button>
        </div>
      </div>

      <!-- ReadYou Section 2: Move All Feeds to Another Group -->
      <div
        v-if="isEditable && otherCategories.length > 0 && feedsInGroup.length > 0"
        class="mt-6 flex flex-col gap-2.5 pb-1"
      >
        <div class="text-label-large font-medium text-primary">移动到分组</div>
        <div class="flex flex-wrap items-center gap-2.5">
          <button
            v-for="cat in otherCategories"
            :key="cat.id"
            type="button"
            :disabled="busyAction !== null"
            class="inline-flex items-center gap-1.5 h-9 px-4 rounded-corner-full bg-surface-container-highest text-on-surface hover:bg-secondary-container/70 text-label-large font-medium transition-colors cursor-pointer disabled:opacity-60"
            @click="handleMoveAllToGroup(cat)"
          >
            <span>{{ cat.title }}</span>
          </button>
        </div>
      </div>

      <p
        v-if="!isEditable"
        class="mt-6 text-body-small text-on-surface-variant bg-surface-container rounded-corner-lg px-4 py-3 text-center"
      >
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑分组。
      </p>
    </div>
  </MdBottomSheet>

  <!-- Rename Group Dialog -->
  <MdDialog :open="renameDialogOpen" title="重命名分组" max-width="max-w-sm" @close="renameDialogOpen = false">
    <MdTextField
      v-model="renameValue"
      label="分组名称"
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
</template>
