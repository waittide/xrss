<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuFlame,
  LuGlobe,
  LuHardDrive,
  LuPencil,
  LuPlus,
  LuRss,
  LuUsers,
} from 'vue-icons-plus/lu'
import { MdButton, MdDialog, MdTextField } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import type { AccountKind, PublicAccountDto } from '../api'
import { useClientStore } from '../stores/client'

const props = defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
  addAccount: []
}>()

const client = useClientStore()
const snackbar = useSnackbarStore()

const renaming = ref(false)
const renameInput = ref('')
const savingRename = ref(false)

watch(
  () => props.open,
  (isOpen) => {
    if (isOpen) {
      renaming.value = false
      renameInput.value = client.activeAccount?.name ?? ''
    }
  },
)

const renameError = computed(() => {
  const trimmed = renameInput.value.trim()
  if (!trimmed) return '账户名称不能为空'
  if (trimmed.length > 60) return '账户名称不能超过 60 个字符'
  if (client.isAccountNameTaken(trimmed, client.activeAccount?.id)) {
    return `账户名称「${trimmed}」已存在`
  }
  return ''
})

function accountIcon(kind: AccountKind) {
  if (kind === 'local') return LuHardDrive
  if (kind === 'fever') return LuFlame
  if (kind === 'google_reader') return LuGlobe
  return LuRss
}

function startRename(): void {
  renameInput.value = client.activeAccount?.name ?? ''
  renaming.value = true
}

async function handleSelectAccount(acc: PublicAccountDto): Promise<void> {
  if (acc.id === client.activeAccountId) {
    startRename()
    return
  }
  try {
    await client.selectAccount(acc.id)
    snackbar.show(`已切换至：${acc.name}`)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

async function handleSaveRename(): Promise<void> {
  const active = client.activeAccount
  if (!active || renameError.value) return
  savingRename.value = true
  try {
    const updated = await client.renameAccount(active.id, renameInput.value)
    snackbar.show(`已重命名为「${updated.name}」`)
    renaming.value = false
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    savingRename.value = false
  }
}

function handleAdd(): void {
  emit('close')
  emit('addAccount')
}
</script>

<template>
  <MdDialog :open="open" max-width="max-w-sm" @close="emit('close')">
    <div class="flex flex-col items-center gap-4 pt-1">
      <div class="flex flex-col items-center gap-2 text-center">
        <LuUsers class="size-6 text-secondary" />
        <h3 class="text-headline-small font-normal text-on-surface">
          {{ renaming ? '自定义账户名称' : '账户' }}
        </h3>
      </div>

      <!-- Inline Rename View -->
      <div v-if="renaming" class="w-full flex flex-col gap-3">
        <MdTextField
          v-model="renameInput"
          label="账户名称"
          placeholder="输入唯一的账户名称"
          :error="renameError"
        />
      </div>

      <!-- ReadYou-style Circular Account Grid -->
      <div v-else class="w-full flex flex-wrap items-start justify-center gap-2.5 pt-1">
        <button
          v-for="acc in client.accounts"
          :key="acc.id"
          type="button"
          class="flex flex-col items-center gap-1.5 p-2 rounded-corner-md hover:bg-on-surface/6 transition-colors cursor-pointer w-18"
          @click="handleSelectAccount(acc)"
        >
          <span
            class="size-13 rounded-corner-full flex items-center justify-center transition-colors"
            :class="
              acc.id === client.activeAccountId
                ? 'bg-primary-container text-on-primary-container shadow-elevation-1'
                : 'bg-surface-container-highest text-on-surface-variant'
            "
          >
            <component :is="accountIcon(acc.kind)" class="size-6" />
          </span>
          <span
            class="text-label-small text-center truncate w-full"
            :class="
              acc.id === client.activeAccountId
                ? 'text-on-surface font-semibold'
                : 'text-on-surface-variant'
            "
          >
            {{ acc.name }}
          </span>
        </button>

        <button
          type="button"
          class="flex flex-col items-center gap-1.5 p-2 rounded-corner-md hover:bg-on-surface/6 transition-colors cursor-pointer w-18"
          @click="handleAdd"
        >
          <span
            class="size-13 rounded-corner-full bg-surface-container-highest text-on-surface-variant flex items-center justify-center"
          >
            <LuPlus class="size-6" />
          </span>
          <span class="text-label-small text-on-surface-variant text-center truncate w-full">
            添加
          </span>
        </button>
      </div>
    </div>

    <template #actions>
      <template v-if="renaming">
        <MdButton variant="text" @click="renaming = false">返回</MdButton>
        <MdButton
          :loading="savingRename"
          :disabled="Boolean(renameError)"
          @click="handleSaveRename"
        >
          保存
        </MdButton>
      </template>
      <template v-else>
        <MdButton
          v-if="client.activeAccount"
          variant="text"
          @click="startRename"
        >
          <LuPencil class="size-4" />
          <span>重命名</span>
        </MdButton>
        <MdButton variant="text" @click="emit('close')">关闭</MdButton>
      </template>
    </template>
  </MdDialog>
</template>
