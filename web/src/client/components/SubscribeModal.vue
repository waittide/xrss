<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { LuCheck, LuCompass, LuDownload, LuPlus, LuUpload, LuX } from 'vue-icons-plus/lu'
import { MdButton, MdChip, MdDialog, MdTextField } from '@/components/ui'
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

const creatingGroup = ref(false)
const newGroupTitle = ref('')
const creatingGroupBusy = ref(false)

const isLocal = computed(() => client.activeAccount?.kind === 'local')
const canCreateGroup = computed(() => client.activeAccount?.kind !== 'fever')
const categories = computed(() => client.sidebar.categories)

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
</script>

<template>
  <MdDialog :open="open" title="添加订阅" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <div v-if="isLocal" class="flex gap-2">
        <MdChip :selected="tab === 'feed'" @click="tab = 'feed'">添加订阅源</MdChip>
        <MdChip :selected="tab === 'opml'" @click="tab = 'opml'">OPML 导入导出</MdChip>
      </div>

      <template v-if="tab === 'feed'">
        <div class="flex items-end gap-2">
          <MdTextField
            v-model="url"
            label="订阅地址"
            placeholder="https://example.com/rss.xml"
          />
          <MdButton
            variant="tonal"
            :loading="discovering"
            class="shrink-0 h-12"
            @click="handleDiscover"
          >
            <LuCompass class="size-4" />
            <span>探测</span>
          </MdButton>
        </div>

        <div
          v-if="discovered.length"
          class="flex flex-col gap-1 p-2.5 rounded-corner-lg bg-surface-container"
        >
          <button
            v-for="item in discovered"
            :key="item.url"
            type="button"
            class="text-left px-3 py-2 rounded-corner-md hover:bg-secondary-container/60 cursor-pointer"
            @click="pickDiscovered(item)"
          >
            <div class="text-label-large text-on-surface">{{ item.title }}</div>
            <div class="text-body-small text-on-surface-variant truncate">{{ item.url }}</div>
          </button>
        </div>

        <!-- ReadYou-style Group Selector (defaults to first sorted category) -->
        <div v-if="categories.length || canCreateGroup" class="flex flex-col gap-2">
          <span class="text-label-medium text-on-surface-variant px-1">添加到分组</span>
          <div class="flex flex-wrap items-center gap-2 max-h-40 overflow-y-auto py-0.5">
            <MdChip
              v-for="cat in categories"
              :key="cat.id"
              :selected="categoryId === cat.id"
              @click="categoryId = cat.id"
            >
              <LuCheck v-if="categoryId === cat.id" class="size-3.5" />
              <span>{{ cat.title }}</span>
            </MdChip>
            <button
              v-if="canCreateGroup && !creatingGroup"
              type="button"
              title="新建分组"
              aria-label="新建分组"
              class="size-8 rounded-corner-full bg-surface-container-highest text-on-surface-variant hover:bg-secondary-container hover:text-on-secondary-container inline-flex items-center justify-center transition-colors cursor-pointer shrink-0"
              @click="creatingGroup = true"
            >
              <LuPlus class="size-4" />
            </button>
          </div>

          <div
            v-if="creatingGroup"
            class="flex items-end gap-2 pt-1"
          >
            <MdTextField
              v-model="newGroupTitle"
              label="新分组名称"
              placeholder="输入分组名"
            />
            <MdButton
              size="sm"
              variant="tonal"
              class="h-12 shrink-0"
              :loading="creatingGroupBusy"
              :disabled="!newGroupTitle.trim()"
              @click="handleCreateGroup"
            >
              创建
            </MdButton>
            <button
              type="button"
              title="取消"
              aria-label="取消"
              class="size-10 rounded-corner-full text-on-surface-variant hover:bg-on-surface/8 inline-flex items-center justify-center cursor-pointer shrink-0 mb-1"
              @click="creatingGroup = false; newGroupTitle = ''"
            >
              <LuX class="size-4" />
            </button>
          </div>
        </div>

        <MdTextField v-model="title" label="自定义名称（可选）" />
      </template>

      <template v-else>
        <div class="flex flex-wrap gap-2">
          <MdButton variant="tonal" @click="handleExportOpml">
            <LuDownload class="size-4" />
            <span>导出 OPML</span>
          </MdButton>
          <label
            class="inline-flex items-center gap-2 h-10 px-4 rounded-corner-full border border-outline text-label-large text-primary hover:bg-primary/8 cursor-pointer"
          >
            <LuUpload class="size-4" />
            <span>选择 .opml 文件</span>
            <input type="file" accept=".opml,.xml" class="hidden" @change="onOpmlFile" />
          </label>
        </div>
        <MdTextField v-model="opmlText" multiline :rows="6" placeholder="粘贴 OPML 内容..." />
      </template>
    </div>

    <template #actions>
      <MdButton variant="text" @click="emit('close')">取消</MdButton>
      <MdButton
        v-if="tab === 'feed'"
        :loading="submitting"
        :disabled="!url.trim()"
        @click="handleSubscribe"
      >
        订阅
      </MdButton>
      <MdButton
        v-else
        :loading="submitting"
        :disabled="!opmlText.trim()"
        @click="handleImportOpml"
      >
        导入 OPML
      </MdButton>
    </template>
  </MdDialog>
</template>
