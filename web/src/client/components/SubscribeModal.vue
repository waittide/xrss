<script setup lang="ts">
import { computed, ref } from 'vue'
import { LuCompass, LuDownload, LuUpload } from 'vue-icons-plus/lu'
import { MdButton, MdChip, MdDialog, MdTextField } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type ClientDiscoveredFeedDto } from '../api'
import { useClientStore } from '../stores/client'

defineProps<{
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

const isLocal = computed(() => client.activeAccount?.kind === 'local')
const categories = computed(() => client.sidebar.categories)

async function handleDiscover(): Promise<void> {
  if (!url.value.trim()) return
  discovering.value = true
  try {
    discovered.value = await clientApi.discoverFeeds(client.activeAccountId, url.value.trim())
    if (discovered.value.length === 1) {
      url.value = discovered.value[0].url
      if (!title.value) title.value = discovered.value[0].title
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

async function handleSubscribe(): Promise<void> {
  if (!url.value.trim()) return
  submitting.value = true
  try {
    await clientApi.createFeed(client.activeAccountId, {
      feed_url: url.value.trim(),
      category_id: categoryId.value || undefined,
      title: title.value.trim() || undefined,
    })
    await Promise.all([client.loadSidebar(), client.loadEntries()])
    url.value = ''
    title.value = ''
    discovered.value = []
    snackbar.show('Subscribed!')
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
    snackbar.show(`Imported ${res.imported} feed(s)`)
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
  <MdDialog :open="open" title="订阅管理 / Subscribe" @close="emit('close')">
    <div class="flex flex-col gap-4">
      <div v-if="isLocal" class="flex gap-2">
        <MdChip :selected="tab === 'feed'" @click="tab = 'feed'">添加订阅源</MdChip>
        <MdChip :selected="tab === 'opml'" @click="tab = 'opml'">OPML 导入导出</MdChip>
      </div>

      <template v-if="tab === 'feed'">
        <div class="flex items-end gap-2">
          <MdTextField
            v-model="url"
            label="网站或 RSS URL"
            placeholder="https://example.com or https://example.com/rss.xml"
          />
          <MdButton
            variant="tonal"
            :loading="discovering"
            class="shrink-0 h-11"
            @click="handleDiscover"
          >
            <LuCompass class="size-4" />
            <span>探测</span>
          </MdButton>
        </div>

        <div v-if="discovered.length" class="flex flex-col gap-1 p-2.5 rounded-corner-lg bg-surface-container">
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

        <label v-if="categories.length" class="flex flex-col gap-1.5">
          <span class="text-label-medium text-on-surface-variant px-1">分组 / Category</span>
          <select
            v-model="categoryId"
            class="h-11 rounded-corner-md border border-outline-variant bg-surface-container-lowest px-3 text-body-medium text-on-surface outline-none focus:border-primary"
          >
            <option value="">默认分组</option>
            <option v-for="c in categories" :key="c.id" :value="c.id">{{ c.title }}</option>
          </select>
        </label>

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
        <MdTextField v-model="opmlText" multiline :rows="6" placeholder="粘贴 OPML XML 内容..." />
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
