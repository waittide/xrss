<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { LuCheck, LuCompass, LuDownload, LuPlus, LuUpload, LuX } from 'vue-icons-plus/lu'
import { Button, Dialog, Field } from '@/components/ui'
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

watch(categories, () => {
  if (props.open) {
    syncDefaultCategory(false)
  }
})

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
  <Dialog :open="open" title="添加订阅" content-class="max-w-lg" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <!-- Segmented Tabs -->
      <div class="inline-flex w-fit items-center rounded-lg bg-muted p-1">
        <button
          type="button"
          class="rounded-md px-3 py-1 text-xs font-medium transition-colors cursor-pointer"
          :class="
            tab === 'feed'
              ? 'bg-background text-foreground shadow-xs'
              : 'text-muted-foreground hover:text-foreground'
          "
          @click="tab = 'feed'"
        >
          添加订阅源
        </button>
        <button
          v-if="isLocal"
          type="button"
          class="rounded-md px-3 py-1 text-xs font-medium transition-colors cursor-pointer"
          :class="
            tab === 'opml'
              ? 'bg-background text-foreground shadow-xs'
              : 'text-muted-foreground hover:text-foreground'
          "
          @click="tab = 'opml'"
        >
          OPML 导入导出
        </button>
      </div>

      <template v-if="tab === 'feed'">
        <div class="flex items-end gap-2">
          <Field
            v-model="url"
            class="flex-1 min-w-0"
            label="订阅地址"
            placeholder="https://example.com/rss.xml"
          />
          <Button
            variant="secondary"
            size="sm"
            class="h-9 shrink-0"
            :disabled="discovering || !url.trim()"
            @click="handleDiscover"
          >
            <LuCompass class="size-3.5" />
            {{ discovering ? '探测中...' : '探测' }}
          </Button>
        </div>

        <div
          v-if="discovered.length"
          class="flex flex-col gap-1 rounded-lg border border-border bg-muted/40 p-2"
        >
          <button
            v-for="item in discovered"
            :key="item.url"
            type="button"
            class="flex flex-col rounded-md px-2.5 py-2 text-left transition-colors hover:bg-accent cursor-pointer"
            @click="pickDiscovered(item)"
          >
            <span class="text-sm font-medium text-foreground truncate">{{ item.title }}</span>
            <span class="text-xs text-muted-foreground truncate">{{ item.url }}</span>
          </button>
        </div>

        <div class="flex flex-col gap-2">
          <span class="text-xs font-medium text-muted-foreground">添加到分组</span>
          <div class="flex max-h-36 flex-wrap items-center gap-1.5 overflow-y-auto py-0.5">
            <button
              v-for="cat in categories"
              :key="cat.id"
              type="button"
              class="inline-flex h-8 items-center gap-1.5 rounded-md border px-2.5 text-xs font-medium transition-colors cursor-pointer"
              :class="
                categoryId === cat.id
                  ? 'border-primary/40 bg-primary text-primary-foreground'
                  : 'border-border bg-background text-foreground hover:bg-accent'
              "
              @click="categoryId = cat.id"
            >
              <LuCheck v-if="categoryId === cat.id" class="size-3.5" />
              {{ cat.title }}
            </button>

            <Button
              v-if="canCreateGroup && !creatingGroup"
              variant="outline"
              size="icon-sm"
              title="新建分组"
              aria-label="新建分组"
              @click="creatingGroup = true"
            >
              <LuPlus class="size-3.5" />
            </Button>
          </div>

          <div v-if="creatingGroup" class="flex items-end gap-2 pt-1">
            <Field
              v-model="newGroupTitle"
              class="flex-1 min-w-0"
              label="新分组名称"
              placeholder="输入分组名"
            />
            <Button
              variant="secondary"
              size="sm"
              class="h-9 shrink-0"
              :disabled="creatingGroupBusy || !newGroupTitle.trim()"
              @click="handleCreateGroup"
            >
              创建
            </Button>
            <Button
              variant="ghost"
              size="icon-sm"
              class="h-9 shrink-0"
              title="取消"
              aria-label="取消"
              @click="creatingGroup = false; newGroupTitle = ''"
            >
              <LuX class="size-4" />
            </Button>
          </div>
        </div>

        <Field v-model="title" label="自定义名称（可选）" placeholder="留空自动使用源标题" />
      </template>

      <template v-else>
        <div class="flex flex-wrap gap-2">
          <Button variant="secondary" size="sm" @click="handleExportOpml">
            <LuDownload class="size-3.5" />
            导出 OPML
          </Button>
          <Button variant="outline" size="sm" @click="opmlFileInputRef?.click()">
            <LuUpload class="size-3.5" />
            选择 .opml 文件
          </Button>
          <input
            ref="opmlFileInputRef"
            type="file"
            accept=".opml,.xml"
            class="hidden"
            @change="onOpmlFile"
          />
        </div>
        <Field v-model="opmlText" multiline :rows="6" placeholder="粘贴 OPML 内容..." />
      </template>
    </div>

    <template #footer>
      <Button variant="ghost" size="sm" @click="emit('close')">取消</Button>
      <Button
        v-if="tab === 'feed'"
        size="sm"
        :disabled="submitting || !url.trim()"
        @click="handleSubscribe"
      >
        {{ submitting ? '订阅中...' : '订阅' }}
      </Button>
      <Button
        v-else
        size="sm"
        :disabled="submitting || !opmlText.trim()"
        @click="handleImportOpml"
      >
        {{ submitting ? '导入中...' : '导入 OPML' }}
      </Button>
    </template>
  </Dialog>
</template>
