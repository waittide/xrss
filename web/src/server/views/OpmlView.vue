<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuDownload, LuUpload } from 'vue-icons-plus/lu'
import { MdButton, MdCard, MdTextField } from '@/components/ui'
import { useClientStore } from '@/client/stores/client'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'

const props = withDefaults(
  defineProps<{
    embedded?: boolean
  }>(),
  { embedded: false },
)

const { t } = useI18n()
const client = useClientStore()
const rss = useRssStore()
const snackbar = useSnackbarStore()

const xmlText = ref('')
const importing = ref(false)
const exporting = ref(false)

async function handleExport(): Promise<void> {
  exporting.value = true
  try {
    const xml = await rss.exportOpml()
    const blob = new Blob([xml], { type: 'application/xml;charset=utf-8' })
    const url = URL.createObjectURL(blob)
    const a = document.createElement('a')
    a.href = url
    a.download = 'xrss-subscriptions.opml'
    a.click()
    URL.revokeObjectURL(url)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    exporting.value = false
  }
}

async function onFileChange(event: Event): Promise<void> {
  const input = event.target as HTMLInputElement
  const file = input.files?.[0]
  if (!file) return
  xmlText.value = await file.text()
}

async function handleImport(): Promise<void> {
  if (!xmlText.value.trim()) return
  importing.value = true
  try {
    const count = await rss.importOpml(xmlText.value)
    void client.invalidateAccountCache()
    snackbar.show(t('opml.importSuccess', { count }))
    xmlText.value = ''
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    importing.value = false
  }
}
</script>

<template>
  <div :class="props.embedded ? '' : 'flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8'">
    <div :class="props.embedded ? 'flex flex-col gap-4' : 'w-full max-w-5xl mx-auto flex flex-col gap-5'">
      <div v-if="!props.embedded">
        <h1 class="hidden sm:block text-headline-medium font-medium text-on-surface">{{ t('opml.title') }}</h1>
        <p class="text-body-medium text-on-surface-variant sm:mt-1">{{ t('opml.subtitle') }}</p>
      </div>

      <MdCard variant="filled" padding="lg" class="flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h2 class="text-title-medium text-on-surface">{{ t('opml.exportTitle') }}</h2>
          <p class="text-body-small text-on-surface-variant mt-1">{{ t('opml.exportDesc') }}</p>
        </div>
        <MdButton variant="tonal" :loading="exporting" class="shrink-0" @click="handleExport">
          <LuDownload class="size-4" />
          <span>{{ t('opml.exportBtn') }}</span>
        </MdButton>
      </MdCard>

      <MdCard variant="filled" padding="lg" class="flex flex-col gap-4">
        <div>
          <h2 class="text-title-medium text-on-surface">{{ t('opml.importTitle') }}</h2>
          <p class="text-body-small text-on-surface-variant mt-1">{{ t('opml.importDesc') }}</p>
        </div>

        <label
          class="inline-flex items-center justify-center gap-2 h-10 px-4 rounded-corner-full border border-outline text-label-large text-primary hover:bg-primary/8 cursor-pointer self-start"
        >
          <LuUpload class="size-4" />
          <span>{{ t('opml.selectFile') }}</span>
          <input type="file" accept=".opml,.xml,text/xml,application/xml" class="hidden" @change="onFileChange" />
        </label>

        <MdTextField
          v-model="xmlText"
          multiline
          :rows="8"
          :placeholder="t('opml.pastePlaceholder')"
        />

        <div class="flex justify-end">
          <MdButton :disabled="!xmlText.trim()" :loading="importing" @click="handleImport">
            <LuUpload class="size-4" />
            <span>{{ t('opml.importBtn') }}</span>
          </MdButton>
        </div>
      </MdCard>
    </div>
  </div>
</template>
