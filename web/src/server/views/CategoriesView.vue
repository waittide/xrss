<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { useRouter } from 'vue-router'
import { useI18n } from 'vue-i18n'
import {
  LuCheckCheck,
  LuChevronDown,
  LuChevronRight,
  LuFolder,
  LuPencil,
  LuPlus,
  LuRss,
  LuTrash2,
} from 'vue-icons-plus/lu'
import {
  MdButton,
  MdCard,
  MdDialog,
  MdIconButton,
  MdSelect,
  MdSwitch,
  MdTextField,
} from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useRssStore } from '@/stores/rss'
import { useSnackbarStore } from '@/stores/snackbar'
import type { CategoryDto, FeedDto } from '@/types/api'

const { t } = useI18n()
const router = useRouter()
const rss = useRssStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const dialogOpen = ref(false)
const editing = ref<CategoryDto | null>(null)
const formTitle = ref('')
const formHide = ref(false)
const saving = ref(false)
const movingFeedId = ref<number | null>(null)
const expandedCats = ref<Record<number, boolean>>({})

const allExpanded = computed(
  () => rss.categories.length > 0 && rss.categories.every((c) => Boolean(expandedCats.value[c.id])),
)

function isExpanded(catId: number): boolean {
  return Boolean(expandedCats.value[catId])
}

function toggleCategory(catId: number): void {
  expandedCats.value[catId] = !expandedCats.value[catId]
}

function toggleAllCategories(): void {
  const next = !allExpanded.value
  const map: Record<number, boolean> = {}
  for (const c of rss.categories) map[c.id] = next
  expandedCats.value = map
}

onMounted(() => {
  void rss.loadCategoriesAndFeeds()
})

const categoryOptions = computed(() =>
  rss.categories.map((c) => ({
    value: String(c.id),
    label: c.title,
    badge: c.feed_count,
  })),
)

function feedsInCategory(categoryId: number): FeedDto[] {
  return rss.feeds.filter((f) => f.category_id === categoryId)
}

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
  const ok = await confirm.ask({
    title: t('feeds.delete'),
    message: t('categories.confirmDelete', { title: cat.title }),
    confirmText: t('feeds.delete'),
    danger: true,
  })
  if (!ok) return
  try {
    await rss.deleteCategory(cat.id)
    snackbar.show(t('common.deleted'))
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleMoveFeed(feed: FeedDto, targetCategoryIdStr: string): Promise<void> {
  const targetId = Number(targetCategoryIdStr)
  if (!targetId || targetId === feed.category_id) return
  movingFeedId.value = feed.id
  try {
    await rss.updateFeed(feed.id, { category_id: targetId })
    const target = rss.categories.find((c) => c.id === targetId)
    snackbar.show(
      t('categories.moved', {
        title: feed.title,
        category: target?.title ?? String(targetId),
      }),
    )
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    movingFeedId.value = null
  }
}
</script>

<template>
  <div class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8">
    <div class="w-full max-w-5xl mx-auto flex flex-col gap-5">
      <div class="flex flex-wrap items-center justify-end sm:justify-between gap-3">
        <h1 class="hidden sm:block text-headline-medium font-medium text-on-surface">{{ t('categories.title') }}</h1>
        <div class="flex items-center gap-2">
          <MdButton
            v-if="rss.categories.length"
            variant="tonal"
            @click="toggleAllCategories"
          >
            <span>{{ allExpanded ? t('common.collapseAll') : t('common.expandAll') }}</span>
          </MdButton>
          <MdButton @click="openCreate">
            <LuPlus class="size-4" />
            <span>{{ t('categories.addCategory') }}</span>
          </MdButton>
        </div>
      </div>

      <div class="flex flex-col gap-4">
        <MdCard
          v-for="cat in rss.categories"
          :key="cat.id"
          variant="filled"
          padding="md"
          class="flex flex-col gap-3"
        >
          <!-- Category Header -->
          <div class="flex items-center justify-between gap-3">
            <div class="flex items-center gap-2 min-w-0 flex-1">
              <MdIconButton
                :title="isExpanded(cat.id) ? t('common.collapse') : t('common.expand')"
                @click="toggleCategory(cat.id)"
              >
                <LuChevronDown v-if="isExpanded(cat.id)" class="size-4.5" />
                <LuChevronRight v-else class="size-4.5" />
              </MdIconButton>

              <div
                class="flex items-center gap-3 min-w-0 flex-1 cursor-pointer"
                @click="toggleCategory(cat.id)"
              >
                <div
                  class="size-10 rounded-corner-lg bg-secondary-container text-on-secondary-container flex items-center justify-center shrink-0"
                >
                  <LuFolder class="size-5" />
                </div>
                <div class="min-w-0">
                  <button
                    type="button"
                    class="text-left text-title-medium text-on-surface truncate hover:text-primary cursor-pointer block max-w-full"
                    @click.stop="router.push({ name: 'unread', query: { category_id: String(cat.id) } })"
                  >
                    {{ cat.title }}
                  </button>
                  <p class="text-body-small text-on-surface-variant">
                    {{ t('categories.feedCount', { count: cat.feed_count }) }} ·
                    {{ t('categories.unreadCount', { count: cat.unread_count }) }}
                  </p>
                </div>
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
          </div>

          <!-- Feeds in this category with direct move selector -->
          <div
            v-if="isExpanded(cat.id)"
            class="border-t border-outline-variant/40 pt-2.5 flex flex-col gap-2"
          >
            <div
              v-if="!feedsInCategory(cat.id).length"
              class="px-2 py-2 text-body-small text-on-surface-variant"
            >
              {{ t('categories.noFeedsInCategory') }}
            </div>

            <div
              v-for="feed in feedsInCategory(cat.id)"
              :key="feed.id"
              class="flex flex-col sm:flex-row sm:items-center justify-between gap-2.5 px-3 py-2 rounded-corner-md bg-surface-container-low/80"
            >
              <div
                class="flex items-center gap-2.5 min-w-0 flex-1 cursor-pointer"
                @click="router.push({ name: 'unread', query: { feed_id: String(feed.id) } })"
              >
                <LuRss class="size-4 text-primary shrink-0" />
                <div class="min-w-0 flex-1">
                  <div class="text-body-medium text-on-surface truncate hover:text-primary">
                    {{ feed.title }}
                  </div>
                  <div class="text-label-small text-on-surface-variant truncate">
                    {{ feed.feed_url }}
                  </div>
                </div>
                <span
                  v-if="feed.unread_count > 0"
                  class="px-2 py-0.5 rounded-corner-full bg-primary-container text-on-primary-container text-label-small shrink-0"
                >
                  {{ feed.unread_count }}
                </span>
              </div>

              <div class="flex items-center gap-2 shrink-0 sm:w-52">
                <MdSelect
                  :model-value="String(feed.category_id)"
                  variant="compact"
                  class="w-full"
                  :disabled="rss.categories.length <= 1 || movingFeedId === feed.id"
                  :placeholder="t('categories.moveTo')"
                  :options="categoryOptions"
                  @update:model-value="(val) => handleMoveFeed(feed, val)"
                />
              </div>
            </div>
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
