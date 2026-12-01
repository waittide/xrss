<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import { LuCheckCheck, LuFolder, LuTrash2 } from 'vue-icons-plus/lu'
import { MdBottomSheet, MdButton, MdTextField } from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type ClientCategoryDto } from '../api'
import { useClientStore } from '../stores/client'

const props = defineProps<{
  category: ClientCategoryDto | null
  feedCount: number
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

const title = ref('')
const saving = ref(false)
const markingRead = ref(false)
const deleting = ref(false)

const isEditable = computed(() => (client.activeAccount?.kind ?? 'local') !== 'fever')
const canDelete = computed(() => isEditable.value && client.sidebar.categories.length > 1)

watch(
  () => props.category,
  (cat) => {
    if (cat) {
      title.value = cat.title
    }
  },
  { immediate: true },
)

async function handleMarkRead(): Promise<void> {
  if (!props.category || markingRead.value) return
  markingRead.value = true
  try {
    await clientApi.markAllRead(client.activeAccountId, { category_id: props.category.id })
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('该分组已全部标记已读')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    markingRead.value = false
  }
}

async function handleRename(): Promise<void> {
  if (!props.category || saving.value) return
  const clean = title.value.trim()
  if (!clean) {
    snackbar.show('分组名称不能为空', 'error')
    return
  }
  saving.value = true
  try {
    await clientApi.updateCategory(client.activeAccountId, props.category.id, clean)
    await client.loadSidebar()
    snackbar.show('分组名称已更新')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    saving.value = false
  }
}

async function handleDelete(): Promise<void> {
  if (!props.category || deleting.value) return
  const target = props.category
  const ok = await confirm.ask({
    title: '删除分组',
    message: `确定删除分组「${target.title}」吗？组内订阅源会移至默认分组。`,
    confirmText: '删除',
    danger: true,
  })
  if (!ok) return
  deleting.value = true
  try {
    await clientApi.deleteCategory(client.activeAccountId, target.id)
    if (client.selectedCategoryId === target.id) {
      client.selectedCategoryId = null
    }
    await Promise.all([client.loadSidebar(), client.loadEntries(0, false)])
    snackbar.show('分组已删除')
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    deleting.value = false
  }
}
</script>

<template>
  <MdBottomSheet :open="Boolean(category)" @close="emit('close')">
    <template #header>
      <div v-if="category" class="flex items-center gap-3.5 min-w-0 flex-1">
        <span
          class="size-11 rounded-corner-md bg-secondary-container text-on-secondary-container flex items-center justify-center shrink-0"
        >
          <LuFolder class="size-5" />
        </span>
        <div class="min-w-0 flex-1">
          <h2 class="text-title-medium font-semibold text-on-surface truncate">
            {{ category.title }}
          </h2>
          <p class="text-body-small text-on-surface-variant mt-0.5">
            {{ feedCount }} 个订阅源 · {{ category.unread_count }} 篇未读
          </p>
        </div>
      </div>
    </template>

    <div v-if="category" class="flex flex-col gap-5 pt-1">
      <button
        type="button"
        :disabled="markingRead"
        class="flex items-center justify-center gap-2 h-11 px-4 rounded-corner-lg bg-secondary-container/70 text-on-secondary-container hover:bg-secondary-container text-label-large font-medium transition-colors cursor-pointer disabled:opacity-50"
        @click="handleMarkRead"
      >
        <LuCheckCheck class="size-4" />
        <span>全部标为已读</span>
      </button>

      <template v-if="isEditable">
        <MdTextField
          v-model="title"
          label="分组名称"
          @keydown.enter.prevent="handleRename"
        />

        <div class="flex items-center justify-between gap-3 pt-3 border-t border-outline-variant/35">
          <MdButton
            v-if="canDelete"
            variant="text"
            class="text-error! hover:bg-error/10!"
            :loading="deleting"
            @click="handleDelete"
          >
            <LuTrash2 class="size-4" />
            <span>删除分组</span>
          </MdButton>
          <div v-else />

          <div class="flex items-center gap-2">
            <MdButton variant="text" @click="emit('close')">取消</MdButton>
            <MdButton :loading="saving" @click="handleRename">保存</MdButton>
          </div>
        </div>
      </template>

      <p v-else class="text-body-small text-on-surface-variant bg-surface-container rounded-corner-lg px-4 py-3">
        当前 Fever 协议账户仅支持阅读与同步，不支持编辑分组。
      </p>
    </div>
  </MdBottomSheet>
</template>
