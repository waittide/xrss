<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuCheckCheck, LuFileText, LuFolder, LuPencil, LuTrash2 } from 'vue-icons-plus/lu'
import { MdTextField } from '@/components/ui'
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
  <m3e-bottom-sheet
    class="option-sheet"
    modal
    handle
    hideable
    :open="Boolean(liveCategory)"
    @closed="handleSheetClosed"
  >
    <div v-if="liveCategory" class="sheet-content">
      <div class="identity-header">
        <span class="group-avatar">
          <LuFolder class="folder-icon" />
        </span>

        <button
          type="button"
          class="title-btn"
          :class="{ 'is-editable': isEditable }"
          :title="isEditable ? '点击重命名' : undefined"
          @click="openRenameDialog"
        >
          <h2 class="md-headline-small title-text">{{ liveCategory.title }}</h2>
          <LuPencil v-if="isEditable" class="edit-icon" />
        </button>

        <p class="group-meta md-body-medium">
          {{ feedsInGroup.length || feedCount }} 个订阅源 · {{ liveCategory.unread_count }} 篇未读
        </p>
      </div>

      <div class="sheet-section">
        <div class="md-label-large section-title">预设</div>
        <div class="action-chips">
          <m3e-button
            variant="tonal"
            size="small"
            :disabled="busyAction !== null"
            @click="handleMarkRead"
          >
            <LuCheckCheck slot="icon" class="chip-icon" />
            全部标为已读
          </m3e-button>

          <m3e-filter-chip
            v-if="canEditCrawler && feedsInGroup.length > 0"
            :selected="feedsInGroup.every((f) => f.crawler)"
            :disabled="busyAction !== null"
            @click="handleAllParseFullContent"
          >
            <LuFileText slot="icon" class="chip-icon" />
            解析全文
          </m3e-filter-chip>

          <m3e-button
            v-if="canDelete"
            variant="tonal"
            size="small"
            class="danger-btn"
            :disabled="busyAction !== null"
            @click="handleDelete"
          >
            <LuTrash2 slot="icon" class="chip-icon" />
            删除分组
          </m3e-button>
        </div>
      </div>

      <div
        v-if="isEditable && otherCategories.length > 0 && feedsInGroup.length > 0"
        class="sheet-section"
      >
        <div class="md-label-large section-title">移动到分组</div>
        <div class="action-chips">
          <m3e-assist-chip
            v-for="cat in otherCategories"
            :key="cat.id"
            :disabled="busyAction !== null"
            @click="handleMoveAllToGroup(cat)"
          >
            {{ cat.title }}
          </m3e-assist-chip>
        </div>
      </div>

      <p v-if="!isEditable" class="readonly-hint md-body-small">
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑分组。
      </p>
    </div>
  </m3e-bottom-sheet>

  <m3e-dialog
    class="sub-dialog"
    dismissible
    :open="renameDialogOpen"
    @closed="renameDialogOpen = false"
  >
    <span slot="header">重命名分组</span>
    <MdTextField
      v-model="renameValue"
      label="分组名称"
      @keydown.enter.prevent="handleConfirmRename"
    />
    <div slot="actions" class="dialog-actions">
      <m3e-button variant="text" @click="renameDialogOpen = false">取消</m3e-button>
      <m3e-button
        variant="filled"
        :disabled="!renameValue.trim() || busyAction === 'rename'"
        @click="handleConfirmRename"
      >
        保存
      </m3e-button>
    </div>
  </m3e-dialog>
</template>

<style scoped>
.option-sheet {
  --m3e-bottom-sheet-padding-inline: 1.5rem;
  --m3e-bottom-sheet-padding-block: 0.75rem;
}

.sheet-content {
  display: flex;
  flex-direction: column;
  padding-top: 0.5rem;
  padding-bottom: max(1.25rem, var(--safe-area-bottom));
}

.identity-header {
  display: flex;
  flex-direction: column;
  align-items: center;
  text-align: center;
}

.group-avatar {
  width: 2.75rem;
  height: 2.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
  display: flex;
  align-items: center;
  justify-content: center;
  flex-shrink: 0;
}

.folder-icon {
  width: 1.25rem;
  height: 1.25rem;
}

.title-btn {
  margin-top: 0.75rem;
  max-width: 100%;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: 0.375rem;
  padding: 0.125rem 0.5rem;
  border: none;
  background: transparent;
  border-radius: var(--md-sys-shape-corner-small);
  cursor: default;
}

.title-btn.is-editable {
  cursor: pointer;
}

.title-btn.is-editable:hover {
  opacity: 0.78;
}

.title-text {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.edit-icon {
  width: 0.875rem;
  height: 0.875rem;
  color: var(--md-sys-color-on-surface-variant);
  flex-shrink: 0;
}

.group-meta {
  margin-top: 0.375rem;
  color: var(--md-sys-color-on-surface-variant);
}

.sheet-section {
  margin-top: 1.25rem;
  display: flex;
  flex-direction: column;
  gap: 0.625rem;
}

.section-title {
  color: var(--md-sys-color-primary);
}

.action-chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
}

.chip-icon {
  width: 1rem;
  height: 1rem;
}

.danger-btn {
  --m3e-tonal-button-container-color: var(--md-sys-color-error-container);
  --m3e-tonal-button-label-text-color: var(--md-sys-color-on-error-container);
}

.readonly-hint {
  margin-top: 1.25rem;
  padding: 0.75rem 1rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container);
  color: var(--md-sys-color-on-surface-variant);
  text-align: center;
}

.sub-dialog {
  --m3e-dialog-max-width: min(24rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(20rem, calc(100vw - 2rem));
}

.dialog-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
}
</style>
