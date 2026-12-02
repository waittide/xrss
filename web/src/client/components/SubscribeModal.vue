<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { LuCheck, LuCompass, LuDownload, LuPlus, LuUpload, LuX } from 'vue-icons-plus/lu'
import { MdTextField } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type ClientDiscoveredFeedDto } from '../api'
import { useClientStore } from '../stores/client'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const snackbar = useSnackbarStore()

const tab = ref<'feed' | 'opml'>('feed')
const url = ref('')
const title = ref('')
const categoryId = ref('')
const discovering = ref(false)
const discovered = ref<ClientDiscoveredFeedDto[]>([])
const submitting = ref(false)
const opmlText = ref('')
const opmlFileInputRef = ref<HTMLInputElement | null>(null)

const creatingGroup = ref(false)
const newGroupTitle = ref('')
const creatingGroupBusy = ref(false)

const isLocal = computed(() => client.activeAccount?.kind === 'local')
const canCreateGroup = computed(() => client.activeAccount?.kind !== 'fever')
const categories = computed(() => client.orderedCategories)

function syncDefaultCategory(forceFirst = false): void {
  const firstId = categories.value[0]?.id ?? ''
  if (!firstId) {
    categoryId.value = ''
    return
  }
  if (forceFirst || !categories.value.some((c) => c.id === categoryId.value)) {
    categoryId.value = firstId
  }
}

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      tab.value = 'feed'
      creatingGroup.value = false
      newGroupTitle.value = ''
      syncDefaultCategory(true)
    }
  },
)

watch(
  categories,
  () => {
    if (props.open) {
      syncDefaultCategory(false)
    }
  },
  { deep: false },
)

async function handleDiscover(): Promise<void> {
  if (!url.value.trim()) return
  discovering.value = true
  try {
    discovered.value = await clientApi.discoverFeeds(client.activeAccountId, url.value.trim())
    if (discovered.value.length === 1) {
      url.value = discovered.value[0]!.url
      if (!title.value) title.value = discovered.value[0]!.title
    }
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    discovering.value = false
  }
}

function pickDiscovered(item: ClientDiscoveredFeedDto): void {
  url.value = item.url
  title.value = item.title
}

async function handleCreateGroup(): Promise<void> {
  const clean = newGroupTitle.value.trim()
  if (!clean) return
  creatingGroupBusy.value = true
  try {
    const created = await clientApi.createCategory(client.activeAccountId, clean)
    await client.loadSidebar()
    categoryId.value = created.id
    newGroupTitle.value = ''
    creatingGroup.value = false
    snackbar.show(`已创建分组「${created.title}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    creatingGroupBusy.value = false
  }
}

async function handleSubscribe(): Promise<void> {
  if (!url.value.trim()) return
  submitting.value = true
  try {
    const resolvedCategoryId = categoryId.value || categories.value[0]?.id || undefined
    await clientApi.createFeed(client.activeAccountId, {
      feed_url: url.value.trim(),
      category_id: resolvedCategoryId,
      title: title.value.trim() || undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries()])
    url.value = ''
    title.value = ''
    discovered.value = []
    snackbar.show('订阅成功')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    submitting.value = false
  }
}

async function onOpmlFile(ev: Event): Promise<void> {
  const input = ev.target as HTMLInputElement
  const file = input.files?.[0]
  if (file) {
    opmlText.value = await file.text()
  }
}

async function handleImportOpml(): Promise<void> {
  if (!opmlText.value.trim()) return
  submitting.value = true
  try {
    const res = await clientApi.importOpml(client.activeAccountId, opmlText.value)
    await Promise.all([client.loadSidebar(), client.loadEntries()])
    opmlText.value = ''
    snackbar.show(`已导入 ${res.imported} 个订阅源`)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    submitting.value = false
  }
}

async function handleExportOpml(): Promise<void> {
  try {
    const xml = await clientApi.exportOpml(client.activeAccountId)
    const blob = new Blob([xml], { type: 'application/xml;charset=utf-8' })
    const href = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = href
    a.download = 'xrss-local-subscriptions.opml'
    a.click()
    URL.revokeObjectURL(href)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

function onClosed(): void {
  if (props.open) emit('close')
}
</script>

<template>
  <m3e-dialog
    class="subscribe-modal"
    dismissible
    :open="open"
    @closed="onClosed"
  >
    <span slot="header">添加订阅</span>

    <div class="modal-stack">
      <m3e-chip-set v-if="isLocal">
        <m3e-filter-chip :selected="tab === 'feed'" @click="tab = 'feed'">
          添加订阅源
        </m3e-filter-chip>
        <m3e-filter-chip :selected="tab === 'opml'" @click="tab = 'opml'">
          OPML 导入导出
        </m3e-filter-chip>
      </m3e-chip-set>

      <template v-if="tab === 'feed'">
        <div class="url-discover-row">
          <MdTextField
            v-model="url"
            label="订阅地址"
            placeholder="https://example.com/rss.xml"
          />
          <m3e-button
            variant="tonal"
            :disabled="discovering"
            class="discover-btn"
            @click="handleDiscover"
          >
            <LuCompass slot="icon" class="icon-sm" />
            {{ discovering ? '探测中' : '探测' }}
          </m3e-button>
        </div>

        <div v-if="discovered.length" class="discovered-list">
          <button
            v-for="item in discovered"
            :key="item.url"
            type="button"
            class="discovered-item"
            @click="pickDiscovered(item)"
          >
            <div class="md-label-large discovered-title">{{ item.title }}</div>
            <div class="md-body-small discovered-url">{{ item.url }}</div>
          </button>
        </div>

        <div v-if="categories.length || canCreateGroup" class="group-section">
          <span class="md-label-medium group-label">添加到分组</span>
          <div class="group-chips">
            <m3e-filter-chip
              v-for="cat in categories"
              :key="cat.id"
              :selected="categoryId === cat.id"
              @click="categoryId = cat.id"
            >
              <LuCheck v-if="categoryId === cat.id" slot="icon" class="icon-xs" />
              {{ cat.title }}
            </m3e-filter-chip>

            <m3e-icon-button
              v-if="canCreateGroup && !creatingGroup"
              variant="tonal"
              size="small"
              title="新建分组"
              aria-label="新建分组"
              @click="creatingGroup = true"
            >
              <LuPlus class="icon-sm" />
            </m3e-icon-button>
          </div>

          <div v-if="creatingGroup" class="new-group-row">
            <MdTextField
              v-model="newGroupTitle"
              label="新分组名称"
              placeholder="输入分组名"
            />
            <m3e-button
              variant="tonal"
              size="small"
              :disabled="creatingGroupBusy || !newGroupTitle.trim()"
              @click="handleCreateGroup"
            >
              创建
            </m3e-button>
            <m3e-icon-button
              title="取消"
              aria-label="取消"
              @click="creatingGroup = false; newGroupTitle = ''"
            >
              <LuX class="icon-sm" />
            </m3e-icon-button>
          </div>
        </div>

        <MdTextField v-model="title" label="自定义名称（可选）" />
      </template>

      <template v-else>
        <div class="opml-actions">
          <m3e-button variant="tonal" size="small" @click="handleExportOpml">
            <LuDownload slot="icon" class="icon-sm" />
            导出 OPML
          </m3e-button>
          <m3e-button
            variant="outlined"
            size="small"
            @click="opmlFileInputRef?.click()"
          >
            <LuUpload slot="icon" class="icon-sm" />
            选择 .opml 文件
          </m3e-button>
          <input
            ref="opmlFileInputRef"
            type="file"
            accept=".opml,.xml"
            class="hidden-file"
            @change="onOpmlFile"
          />
        </div>
        <MdTextField v-model="opmlText" multiline :rows="6" placeholder="粘贴 OPML 内容..." />
      </template>
    </div>

    <div slot="actions" class="dialog-actions">
      <m3e-button variant="text" @click="emit('close')">取消</m3e-button>
      <m3e-button
        v-if="tab === 'feed'"
        variant="filled"
        :disabled="submitting || !url.trim()"
        @click="handleSubscribe"
      >
        {{ submitting ? '订阅中...' : '订阅' }}
      </m3e-button>
      <m3e-button
        v-else
        variant="filled"
        :disabled="submitting || !opmlText.trim()"
        @click="handleImportOpml"
      >
        {{ submitting ? '导入中...' : '导入 OPML' }}
      </m3e-button>
    </div>
  </m3e-dialog>
</template>

<style scoped>
.subscribe-modal {
  --m3e-dialog-max-width: min(34rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(21rem, calc(100vw - 2rem));
}

.modal-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-width: 0;
}

.url-discover-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.url-discover-row > :first-child {
  flex: 1;
  min-width: 0;
}

.discover-btn {
  flex-shrink: 0;
}

.discovered-list {
  display: flex;
  flex-direction: column;
  gap: 0.25rem;
  padding: 0.5rem;
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container);
}

.discovered-item {
  width: 100%;
  text-align: left;
  padding: 0.5rem 0.75rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-medium);
  background: transparent;
  cursor: pointer;
  transition: background-color 120ms ease;
}

.discovered-item:hover {
  background: color-mix(in srgb, var(--md-sys-color-secondary-container) 60%, transparent);
}

.discovered-title {
  color: var(--md-sys-color-on-surface);
}

.discovered-url {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.group-section {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
}

.group-label {
  color: var(--md-sys-color-on-surface-variant);
  padding-inline: 0.25rem;
}

.group-chips {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  gap: 0.5rem;
  max-height: 10rem;
  overflow-y: auto;
  padding-block: 0.125rem;
}

.new-group-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  padding-top: 0.25rem;
  min-width: 0;
}

.new-group-row > :first-child {
  flex: 1;
  min-width: 0;
}

.opml-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5rem;
}

.hidden-file {
  display: none;
}

.dialog-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
}

.icon-sm {
  width: 1rem;
  height: 1rem;
}

.icon-xs {
  width: 0.875rem;
  height: 0.875rem;
}
</style>
