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
import { MdTextField } from '@/components/ui'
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
  <m3e-bottom-sheet
    class="option-sheet"
    modal
    handle
    hideable
    :open="Boolean(liveFeed)"
    @closed="handleSheetClosed"
  >
    <div v-if="liveFeed" class="sheet-content">
      <div class="identity-header">
        <button
          type="button"
          title="点击刷新此订阅源"
          class="avatar-btn"
          :disabled="busyAction !== null"
          @click="handleRefreshFeed"
        >
          <img
            v-if="liveFeed.icon_url"
            :src="liveFeed.icon_url"
            alt=""
            class="avatar-img"
          />
          <span v-else class="avatar-fallback md-title-medium">
            {{ feedInitial(liveFeed.title) }}
          </span>
        </button>

        <button
          type="button"
          class="title-btn"
          :class="{ 'is-editable': isEditable }"
          :title="isEditable ? '点击重命名' : undefined"
          @click="openRenameDialog"
        >
          <h2 class="md-headline-small title-text">{{ liveFeed.title }}</h2>
          <LuPencil v-if="isEditable" class="edit-icon" />
        </button>

        <div class="url-row">
          <button
            type="button"
            class="url-btn md-body-medium"
            title="点击复制订阅地址"
            @click="copyFeedUrl"
          >
            {{ liveFeed.feed_url }}
          </button>
          <m3e-icon-button
            v-if="canEditFeedUrl"
            size="extra-small"
            title="修改订阅地址"
            aria-label="修改订阅地址"
            @click="openUrlDialog"
          >
            <LuPencil class="edit-icon" />
          </m3e-icon-button>
        </div>
      </div>

      <div v-if="canEditCrawler" class="sheet-section">
        <div class="md-label-large section-title">阅读</div>
        <m3e-chip-set>
          <m3e-filter-chip
            :selected="liveFeed.crawler"
            :disabled="busyAction !== null"
            @click="handleToggleCrawler"
          >
            <LuFileText slot="icon" class="chip-icon" />
            解析全文
          </m3e-filter-chip>
        </m3e-chip-set>
      </div>

      <div class="sheet-section">
        <div class="md-label-large section-title">预设</div>
        <div class="action-chips">
          <m3e-button
            variant="tonal"
            size="small"
            :disabled="busyAction !== null"
            @click="handleRefreshFeed"
          >
            <LuRefreshCw
              slot="icon"
              class="chip-icon"
              :class="{ 'is-spinning': busyAction === 'refresh' }"
            />
            刷新订阅
          </m3e-button>

          <m3e-button
            variant="tonal"
            size="small"
            :disabled="busyAction !== null"
            @click="handleMarkFeedRead"
          >
            <LuCheckCheck slot="icon" class="chip-icon" />
            标为已读
          </m3e-button>

          <m3e-button
            v-if="isEditable"
            variant="tonal"
            size="small"
            class="danger-btn"
            :disabled="busyAction !== null"
            @click="handleUnsubscribe"
          >
            <LuTrash2 slot="icon" class="chip-icon" />
            取消订阅
          </m3e-button>
        </div>
      </div>

      <div v-if="isEditable" class="sheet-section">
        <div class="md-label-large section-title">移动到分组</div>
        <div class="action-chips">
          <m3e-filter-chip
            v-for="cat in sortedCategories"
            :key="cat.id"
            :selected="liveFeed.category_id === cat.id"
            :disabled="busyAction !== null"
            @click="handleMoveToGroup(cat.id)"
          >
            <LuCheck v-if="liveFeed.category_id === cat.id" slot="icon" class="chip-icon" />
            {{ cat.title }}
          </m3e-filter-chip>

          <m3e-icon-button
            variant="tonal"
            size="small"
            title="新建分组"
            aria-label="新建分组"
            :disabled="busyAction !== null"
            @click="openNewGroupDialog"
          >
            <LuPlus class="chip-icon" />
          </m3e-icon-button>
        </div>
      </div>

      <p v-else class="readonly-hint md-body-small">
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑订阅源。
      </p>
    </div>
  </m3e-bottom-sheet>

  <m3e-dialog
    class="sub-dialog"
    dismissible
    :open="renameDialogOpen"
    @closed="renameDialogOpen = false"
  >
    <span slot="header">重命名订阅源</span>
    <MdTextField
      v-model="renameValue"
      label="订阅源名称"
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

  <m3e-dialog
    class="sub-dialog"
    dismissible
    :open="urlDialogOpen"
    @closed="urlDialogOpen = false"
  >
    <span slot="header">修改订阅地址</span>
    <MdTextField
      v-model="urlValue"
      label="订阅地址"
      @keydown.enter.prevent="handleConfirmChangeUrl"
    />
    <div slot="actions" class="dialog-actions">
      <m3e-button variant="text" @click="urlDialogOpen = false">取消</m3e-button>
      <m3e-button
        variant="filled"
        :disabled="!urlValue.trim() || busyAction === 'url'"
        @click="handleConfirmChangeUrl"
      >
        保存
      </m3e-button>
    </div>
  </m3e-dialog>

  <m3e-dialog
    class="sub-dialog"
    dismissible
    :open="newGroupDialogOpen"
    @closed="newGroupDialogOpen = false"
  >
    <span slot="header">新建分组</span>
    <MdTextField
      v-model="newGroupName"
      label="分组名称"
      placeholder="输入新分组名称"
      @keydown.enter.prevent="handleConfirmNewGroup"
    />
    <div slot="actions" class="dialog-actions">
      <m3e-button variant="text" @click="newGroupDialogOpen = false">取消</m3e-button>
      <m3e-button
        variant="filled"
        :disabled="!newGroupName.trim() || busyAction === 'newGroup'"
        @click="handleConfirmNewGroup"
      >
        创建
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

.avatar-btn {
  width: 2.75rem;
  height: 2.75rem;
  border-radius: var(--md-sys-shape-corner-medium);
  overflow: hidden;
  border: none;
  padding: 0;
  background: transparent;
  display: flex;
  align-items: center;
  justify-content: center;
  cursor: pointer;
}

.avatar-img {
  width: 100%;
  height: 100%;
  object-fit: cover;
  background: var(--md-sys-color-surface-container-high);
}

.avatar-fallback {
  width: 100%;
  height: 100%;
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
  font-weight: 600;
  display: flex;
  align-items: center;
  justify-content: center;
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

.url-row {
  margin-top: 0.25rem;
  max-width: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  gap: 0.25rem;
}

.url-btn {
  max-width: min(320px, 75vw);
  padding: 0.125rem 0.375rem;
  border: none;
  background: transparent;
  border-radius: var(--md-sys-shape-corner-small);
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  cursor: pointer;
}

.url-btn:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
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

.is-spinning {
  animation: xrss-spin 0.8s linear infinite;
}

@keyframes xrss-spin {
  to { transform: rotate(360deg); }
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
