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
import { MdTextField } from '@/components/ui'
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

function onClosed(): void {
  if (props.open) emit('close')
}
</script>

<template>
  <m3e-dialog
    class="accounts-dialog"
    dismissible
    :open="open"
    @closed="onClosed"
  >
    <div class="dialog-body">
      <div class="dialog-header">
        <LuUsers class="header-icon" />
        <h3 class="md-headline-small header-title">
          {{ renaming ? '自定义账户名称' : '账户' }}
        </h3>
      </div>

      <div v-if="renaming" class="rename-form">
        <MdTextField
          v-model="renameInput"
          label="账户名称"
          placeholder="输入唯一的账户名称"
          :error="renameError"
        />
      </div>

      <div v-else class="accounts-grid">
        <button
          v-for="acc in client.accounts"
          :key="acc.id"
          type="button"
          class="account-tile"
          @click="handleSelectAccount(acc)"
        >
          <span
            class="account-circle"
            :class="{ 'is-active': acc.id === client.activeAccountId }"
          >
            <component :is="accountIcon(acc.kind)" class="tile-icon" />
          </span>
          <span
            class="md-label-small account-name"
            :class="{ 'is-active': acc.id === client.activeAccountId }"
          >
            {{ acc.name }}
          </span>
        </button>

        <button type="button" class="account-tile" @click="handleAdd">
          <span class="account-circle">
            <LuPlus class="tile-icon" />
          </span>
          <span class="md-label-small account-name">添加</span>
        </button>
      </div>
    </div>

    <div slot="actions" class="dialog-actions">
      <template v-if="renaming">
        <m3e-button variant="text" @click="renaming = false">返回</m3e-button>
        <m3e-button
          variant="filled"
          :disabled="savingRename || Boolean(renameError)"
          @click="handleSaveRename"
        >
          保存
        </m3e-button>
      </template>
      <template v-else>
        <m3e-button
          v-if="client.activeAccount"
          variant="text"
          @click="startRename"
        >
          <LuPencil slot="icon" class="action-icon" />
          重命名
        </m3e-button>
        <m3e-button variant="text" @click="emit('close')">关闭</m3e-button>
      </template>
    </div>
  </m3e-dialog>
</template>

<style scoped>
.accounts-dialog {
  --m3e-dialog-max-width: min(24rem, calc(100vw - 2rem));
  --m3e-dialog-min-width: min(20rem, calc(100vw - 2rem));
}

.dialog-body {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 1rem;
  padding-top: 0.25rem;
}

.dialog-header {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.5rem;
  text-align: center;
}

.header-icon {
  width: 1.5rem;
  height: 1.5rem;
  color: var(--md-sys-color-secondary);
}

.header-title {
  color: var(--md-sys-color-on-surface);
}

.rename-form {
  width: 100%;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}

.accounts-grid {
  width: 100%;
  display: flex;
  flex-wrap: wrap;
  align-items: flex-start;
  justify-content: center;
  gap: 0.625rem;
  padding-top: 0.25rem;
}

.account-tile {
  display: flex;
  flex-direction: column;
  align-items: center;
  gap: 0.375rem;
  width: 4.5rem;
  padding: 0.5rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-medium);
  background: transparent;
  cursor: pointer;
  transition: background-color 150ms ease;
}

.account-tile:hover {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
}

.account-circle {
  width: 3.25rem;
  height: 3.25rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-surface-container-highest);
  color: var(--md-sys-color-on-surface-variant);
  display: flex;
  align-items: center;
  justify-content: center;
  transition: background-color 150ms ease, color 150ms ease;
}

.account-circle.is-active {
  background: var(--md-sys-color-primary-container);
  color: var(--md-sys-color-on-primary-container);
  box-shadow: var(--md-sys-elevation-1);
}

.tile-icon {
  width: 1.5rem;
  height: 1.5rem;
}

.account-name {
  width: 100%;
  text-align: center;
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.account-name.is-active {
  color: var(--md-sys-color-on-surface);
  font-weight: 600;
}

.dialog-actions {
  display: flex;
  align-items: center;
  justify-content: flex-end;
  gap: 0.5rem;
}

.action-icon {
  width: 1rem;
  height: 1rem;
}
</style>
