<script setup lang="ts">
import { LuTrash2 } from 'vue-icons-plus/lu'
import AppearancePanel from '@/components/AppearancePanel.vue'
import { MdButton, MdCard, MdDialog, MdIconButton } from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type PublicAccountDto } from '../api'
import { useClientStore } from '../stores/client'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
  addAccount: []
}>()

const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

async function removeAccount(acc: PublicAccountDto): Promise<void> {
  const ok = await confirm.ask({
    title: '移除账户 / Remove Account',
    message: `确定要移除同步账户「${acc.name}」吗？`,
    confirmText: '移除',
    danger: true,
  })
  if (!ok) return
  try {
    await clientApi.deleteAccount(acc.id)
    await client.reloadAccounts()
    if (client.activeAccountId === acc.id) {
      await client.selectAccount('local')
    }
    snackbar.show('Account removed')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}
</script>

<template>
  <MdDialog :open="open" title="外观与账户设置 / Settings" max-width="max-w-2xl" @close="emit('close')">
    <div class="flex flex-col gap-5">
      <AppearancePanel />

      <MdCard variant="filled" padding="lg" class="flex flex-col gap-3">
        <div class="flex items-center justify-between">
          <h3 class="text-title-medium text-on-surface">已连接账户 / Accounts</h3>
          <MdButton size="sm" variant="tonal" @click="emit('addAccount')">添加账户</MdButton>
        </div>

        <div class="flex flex-col gap-2">
          <div
            v-for="acc in client.accounts"
            :key="acc.id"
            class="flex items-center justify-between gap-2 px-3.5 py-2.5 rounded-corner-lg bg-surface-container-high"
          >
            <div class="min-w-0">
              <div class="text-title-small text-on-surface truncate">{{ acc.name }}</div>
              <div class="text-label-small text-on-surface-variant truncate">
                {{ acc.kind.toUpperCase() }} {{ acc.base_url ? `· ${acc.base_url}` : '· Offline SQLite' }}
              </div>
            </div>
            <MdIconButton
              v-if="acc.kind !== 'local'"
              title="Delete account"
              @click="removeAccount(acc)"
            >
              <LuTrash2 class="size-4 text-error" />
            </MdIconButton>
          </div>
        </div>
      </MdCard>
    </div>

    <template #actions>
      <MdButton @click="emit('close')">关闭</MdButton>
    </template>
  </MdDialog>
</template>
