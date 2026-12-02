<script setup lang="ts">
import { computed, ref, watch } from 'vue'
import {
  LuFlame,
  LuGlobe,
  LuHardDrive,
  LuPencil,
  LuPlus,
  LuRss,
} from 'vue-icons-plus/lu'
import { Button, Dialog, Field } from '@/components/ui'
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
  <Dialog
    :open="open"
    :title="renaming ? '自定义账户名称' : '切换账户'"
    content-class="max-w-sm"
    @close="emit('close')"
  >
    <div v-if="renaming" class="flex flex-col gap-3">
      <Field
        v-model="renameInput"
        label="账户名称"
        placeholder="输入唯一的账户名称"
        :error="renameError"
      />
    </div>

    <div v-else class="grid grid-cols-3 gap-2">
      <button
        v-for="acc in client.accounts"
        :key="acc.id"
        type="button"
        class="flex flex-col items-center gap-1.5 rounded-lg border p-3 text-center transition-colors cursor-pointer"
        :class="
          acc.id === client.activeAccountId
            ? 'border-primary/40 bg-primary/8 text-foreground'
            : 'border-border bg-card hover:bg-accent text-muted-foreground hover:text-foreground'
        "
        @click="handleSelectAccount(acc)"
      >
        <span
          class="flex size-10 items-center justify-center rounded-full"
          :class="
            acc.id === client.activeAccountId
              ? 'bg-primary text-primary-foreground'
              : 'bg-muted text-muted-foreground'
          "
        >
          <component :is="accountIcon(acc.kind)" class="size-4.5" />
        </span>
        <span class="w-full truncate text-xs font-medium">{{ acc.name }}</span>
      </button>

      <button
        type="button"
        class="flex flex-col items-center justify-center gap-1.5 rounded-lg border border-dashed border-border p-3 text-muted-foreground transition-colors hover:bg-accent hover:text-foreground cursor-pointer"
        @click="handleAdd"
      >
        <span class="flex size-10 items-center justify-center rounded-full bg-muted">
          <LuPlus class="size-4.5" />
        </span>
        <span class="text-xs font-medium">添加</span>
      </button>
    </div>

    <template #footer>
      <template v-if="renaming">
        <Button variant="outline" size="sm" @click="renaming = false">返回</Button>
        <Button
          size="sm"
          :disabled="savingRename || Boolean(renameError)"
          @click="handleSaveRename"
        >
          保存
        </Button>
      </template>
      <template v-else>
        <Button
          v-if="client.activeAccount"
          variant="outline"
          size="sm"
          @click="startRename"
        >
          <LuPencil class="size-3.5" />
          重命名
        </Button>
        <Button variant="ghost" size="sm" @click="emit('close')">关闭</Button>
      </template>
    </template>
  </Dialog>
</template>
