<script setup lang="ts">
import { ref } from 'vue'
import { useI18n } from 'vue-i18n'
import { LuDownload, LuUpload } from 'vue-icons-plus/lu'
import { MdTextField } from '@/components/ui'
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
  <div :class="props.embedded ? 'opml-embedded' : 'opml-page'">
    <div :class="props.embedded ? 'opml-stack' : 'opml-container'">
      <div v-if="!props.embedded" class="opml-heading">
        <h1 class="md-headline-medium page-title">{{ t('opml.title') }}</h1>
        <p class="md-body-medium page-sub">{{ t('opml.subtitle') }}</p>
      </div>

      <m3e-card variant="filled" class="opml-card">
        <div slot="content" class="export-row">
          <div>
            <h2 class="md-title-medium card-title">{{ t('opml.exportTitle') }}</h2>
            <p class="md-body-small card-desc">{{ t('opml.exportDesc') }}</p>
          </div>
          <m3e-button
            variant="tonal"
            :disabled="exporting"
            class="shrink-btn"
            @click="handleExport"
          >
            <LuDownload slot="icon" class="icon-sm" />
            {{ exporting ? t('common.loading') : t('opml.exportBtn') }}
          </m3e-button>
        </div>
      </m3e-card>

      <m3e-card variant="filled" class="opml-card">
        <div slot="content" class="import-stack">
          <div>
            <h2 class="md-title-medium card-title">{{ t('opml.importTitle') }}</h2>
            <p class="md-body-small card-desc">{{ t('opml.importDesc') }}</p>
          </div>

          <div class="file-row">
            <m3e-button
              variant="outlined"
              size="small"
              @click="fileInputRef?.click()"
            >
              <LuUpload slot="icon" class="icon-sm" />
              {{ t('opml.selectFile') }}
            </m3e-button>
            <input
              ref="fileInputRef"
              type="file"
              accept=".opml,.xml,text/xml,application/xml"
              class="hidden-file"
              @change="onFileChange"
            />
          </div>

          <MdTextField
            v-model="xmlText"
            multiline
            :rows="8"
            :placeholder="t('opml.pastePlaceholder')"
          />

          <div class="import-actions">
            <m3e-button
              variant="filled"
              :disabled="!xmlText.trim() || importing"
              @click="handleImport"
            >
              <LuUpload slot="icon" class="icon-sm" />
              {{ importing ? t('common.loading') : t('opml.importBtn') }}
            </m3e-button>
          </div>
        </div>
      </m3e-card>
    </div>
  </div>
</template>

<style scoped>
.opml-page {
  flex: 1;
  overflow-y: auto;
  padding: 1rem;
}

@media (min-width: 600px) {
  .opml-page {
    padding: 1.5rem;
  }
}

@media (min-width: 1200px) {
  .opml-page {
    padding: 2rem;
  }
}

.opml-embedded {
  width: 100%;
}

.opml-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.opml-container {
  width: 100%;
  max-width: 64rem;
  margin-inline: auto;
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
}

.page-title {
  display: none;
  color: var(--md-sys-color-on-surface);
  font-weight: 500;
}

@media (min-width: 600px) {
  .page-title {
    display: block;
  }
}

.page-sub {
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 0.25rem;
}

.opml-card {
  width: 100%;
  --m3e-filled-card-container-color: var(--md-sys-color-surface-container-low);
}

.export-row {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding: 0.5rem;
}

@media (min-width: 600px) {
  .export-row {
    flex-direction: row;
    align-items: center;
    justify-content: space-between;
  }
}

.import-stack {
  display: flex;
  flex-direction: column;
  gap: 1rem;
  padding: 0.5rem;
}

.card-title {
  color: var(--md-sys-color-on-surface);
}

.card-desc {
  color: var(--md-sys-color-on-surface-variant);
  margin-top: 0.25rem;
}

.file-row {
  display: flex;
  align-items: center;
}

.hidden-file {
  display: none;
}

.import-actions {
  display: flex;
  justify-content: flex-end;
}

.shrink-btn {
  flex-shrink: 0;
  align-self: flex-start;
}

@media (min-width: 600px) {
  .shrink-btn {
    align-self: center;
  }
}

.icon-sm {
  width: 1rem;
  height: 1rem;
}
</style>
