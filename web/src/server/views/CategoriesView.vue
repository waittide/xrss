<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import { LuCheckCheck, LuFolder, LuPencil, LuPlus, LuTrash2 } from 'vue-icons-plus/lu'
import {
  MdButton,
  MdCard,
  MdDialog,
  MdIconButton,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'
import type { CategoryDto } from '@/types/api'

const { t } = useI18n()
const router = useRouter()
const rss = useRssStore()
const snackbar = useSnackbarStore()

const dialogOpen = ref(false)
const editing = ref<CategoryDto | null>(null)
const formTitle = ref('')
const formHide = ref(false)
const saving = ref(false)

onMounted(() => {
  void rss.loadCategoriesAndFeeds()
})

function openCreate(): void {
  editing.value = null
  formTitle.value = ''
  formHide.value = false
  dialogOpen.value = true
}

function openEdit(cat: CategoryDto): void {
  editing.value = cat
  formTitle.value = cat.title
  formHide.value = cat.hide_globally
  dialogOpen.value = true
}

async function handleSave(): Promise<void> {
  if (!formTitle.value.trim()) return
  saving.value = true
  try {
    if (editing.value) {
      await rss.updateCategory(editing.value.id, {
        title: formTitle.value.trim(),
        hide_globally: formHide.value,
      })
    } else {
      await rss.createCategory(formTitle.value.trim(), formHide.value)
    }
    dialogOpen.value = false
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    saving.value = false
  }
}

async function handleMarkRead(cat: CategoryDto): Promise<void> {
  try {
    await rss.markAllRead({ categoryId: cat.id })
    snackbar.show(t('common.saved'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleDelete(cat: CategoryDto): Promise<void> {
  if (!window.confirm(t('categories.confirmDelete', { title: cat.title }))) return
  try {
    await rss.deleteCategory(cat.id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}
</script>

<template>
  <div class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8">
    <div class="max-w-4xl mx-auto flex flex-col gap-5">
      <div class="flex items-center justify-between gap-3">
        <h1 class="text-headline-medium font-medium text-on-surface">{{ t('categories.title') }}</h1>
        <MdButton @click="openCreate">
          <LuPlus class="size-4" />
          <span>{{ t('categories.addCategory') }}</span>
        </MdButton>
      </div>

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3.5">
        <MdCard
          v-for="cat in rss.categories"
          :key="cat.id"
          variant="filled"
          padding="md"
          class="flex items-center justify-between gap-3"
        >
          <div
            class="flex items-center gap-3 min-w-0 flex-1 cursor-pointer"
            @click="router.push({ name: 'unread', query: { category_id: String(cat.id) } })"
          >
            <div class="size-10 rounded-corner-lg bg-secondary-container text-on-secondary-container flex items-center justify-center shrink-0">
              <LuFolder class="size-5" />
            </div>
            <div class="min-w-0">
              <h2 class="text-title-medium text-on-surface truncate hover:text-primary">{{ cat.title }}</h2>
              <p class="text-body-small text-on-surface-variant">
                {{ t('categories.feedCount', { count: cat.feed_count }) }} ·
                {{ t('categories.unreadCount', { count: cat.unread_count }) }}
              </p>
            </div>
          </div>

          <div class="flex items-center gap-0.5 shrink-0">
            <MdIconButton :title="t('feeds.markRead')" @click="handleMarkRead(cat)">
              <LuCheckCheck class="size-4" />
            </MdIconButton>
            <MdIconButton :title="t('feeds.edit')" @click="openEdit(cat)">
              <LuPencil class="size-4" />
            </MdIconButton>
            <MdIconButton
              :disabled="rss.categories.length <= 1"
              :title="t('feeds.delete')"
              @click="handleDelete(cat)"
            >
              <LuTrash2 class="size-4 text-error" />
            </MdIconButton>
          </div>
        </MdCard>
      </div>
    </div>

    <MdDialog
      :open="dialogOpen"
      :title="editing ? t('categories.editTitle') : t('categories.addCategory')"
      @close="dialogOpen = false"
    >
      <div class="flex flex-col gap-4">
        <MdTextField v-model="formTitle" :label="t('categories.name')" />
        <MdSwitch v-model="formHide" :label="t('categories.hideGlobally')" />
      </div>
      <template #actions>
        <MdButton variant="text" @click="dialogOpen = false">{{ t('common.cancel') }}</MdButton>
        <MdButton :loading="saving" @click="handleSave">{{ t('common.save') }}</MdButton>
      </template>
    </MdDialog>
  </div>
</template>
