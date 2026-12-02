<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuDownload, LuUpload } from 'vue-icons-plus/lu'
import { Button, Card, Field } from '@/components/ui'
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
const fileInputRef = ref<HTMLInputElement | null>(null)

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
  <div :class="props.embedded ? 'w-full' : 'flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8'">
    <div :class="props.embedded ? 'flex flex-col gap-4' : 'mx-auto flex w-full max-w-4xl flex-col gap-5'">
      <div v-if="!props.embedded">
        <h1 class="hidden sm:block text-2xl font-semibold tracking-tight text-foreground">
          {{ t('opml.title') }}
        </h1>
        <p class="mt-1 text-sm text-muted-foreground">{{ t('opml.subtitle') }}</p>
      </div>

      <Card class="p-5 flex flex-col sm:flex-row sm:items-center justify-between gap-4">
        <div>
          <h2 class="text-sm font-semibold text-foreground">{{ t('opml.exportTitle') }}</h2>
          <p class="mt-0.5 text-xs text-muted-foreground">{{ t('opml.exportDesc') }}</p>
        </div>
        <Button
          variant="secondary"
          size="sm"
          class="shrink-0 self-start sm:self-center"
          :disabled="exporting"
          @click="handleExport"
        >
          <LuDownload class="size-3.5" />
          {{ exporting ? t('common.loading') : t('opml.exportBtn') }}
        </Button>
      </Card>

      <Card class="p-5 flex flex-col gap-4">
        <div>
          <h2 class="text-sm font-semibold text-foreground">{{ t('opml.importTitle') }}</h2>
          <p class="mt-0.5 text-xs text-muted-foreground">{{ t('opml.importDesc') }}</p>
        </div>

        <div class="flex items-center">
          <Button variant="outline" size="sm" @click="fileInputRef?.click()">
            <LuUpload class="size-3.5" />
            {{ t('opml.selectFile') }}
          </Button>
          <input
            ref="fileInputRef"
            type="file"
            accept=".opml,.xml,text/xml,application/xml"
            class="hidden"
            @change="onFileChange"
          />
        </div>

        <Field
          v-model="xmlText"
          multiline
          :rows="8"
          :placeholder="t('opml.pastePlaceholder')"
        />

        <div class="flex justify-end">
          <Button size="sm" :disabled="!xmlText.trim() || importing" @click="handleImport">
            <LuUpload class="size-3.5" />
            {{ importing ? t('common.loading') : t('opml.importBtn') }}
          </Button>
        </div>
      </Card>
    </div>
  </div>
</template>
