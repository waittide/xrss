<script setup lang="ts">
import { LuArrowLeft, LuCheck, LuPlus, LuTrash2 } from 'vue-icons-plus/lu'
import AppearancePanel from '@/components/AppearancePanel.vue'
import { MdButton, MdCard, MdIconButton } from '@/components/ui'
import { useConfirmStore } from '@/stores/confirm'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type PublicAccountDto } from '../api'
import { useClientStore } from '../stores/client'

const emit = defineEmits<{
  back: []
  addAccount: []
}>()

const client = useClientStore()
const confirm = useConfirmStore()
const snackbar = useSnackbarStore()

async function selectAccount(acc: PublicAccountDto): Promise<void> {
  if (client.activeAccountId === acc.id) return
  try {
    await client.selectAccount(acc.id)
    snackbar.show(`已切换至「${acc.name}」`)
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}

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
    snackbar.show('账户已移除')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  }
}
</script>

<template>
  <section class="flex-1 min-w-0 min-h-0 flex flex-col bg-surface overflow-hidden select-text">
    <!-- Top Bar -->
    <header
      class="flex items-center justify-between gap-2 min-h-14 px-3.5 pt-[env(safe-area-inset-top)] border-b border-outline-variant/35 bg-surface-container-low shrink-0 select-none"
    >
      <div class="flex items-center gap-2 min-w-0">
        <MdIconButton title="返回阅读" @click="emit('back')">
          <LuArrowLeft class="size-5" />
        </MdIconButton>
        <h1 class="text-title-large font-medium text-on-surface truncate">设置</h1>
      </div>
    </header>

    <!-- Scrollable Settings Content -->
    <div class="flex-1 overflow-y-auto p-4 sm:p-6 lg:p-8 pb-[max(2rem,env(safe-area-inset-bottom))]">
      <div class="w-full max-w-3xl mx-auto flex flex-col gap-5">
        <AppearancePanel />

        <MdCard variant="filled" padding="lg" class="flex flex-col gap-3.5">
          <div class="flex flex-wrap items-center justify-between gap-2">
            <div>
              <h3 class="text-title-medium text-on-surface">已连接账户</h3>
              <p class="text-body-small text-on-surface-variant mt-0.5">
                点击账户即可切换当前阅读的数据源
              </p>
            </div>
            <MdButton size="sm" variant="tonal" @click="emit('addAccount')">
              <LuPlus class="size-4" />
              <span>添加账户</span>
            </MdButton>
          </div>

          <div class="flex flex-col gap-2">
            <div
              v-for="acc in client.accounts"
              :key="acc.id"
              class="flex items-center justify-between gap-3 px-3.5 py-3 rounded-corner-lg border transition-colors cursor-pointer"
              :class="
                client.activeAccountId === acc.id
                  ? 'bg-secondary-container/70 border-primary/40 text-on-secondary-container'
                  : 'bg-surface-container-high border-transparent hover:bg-surface-container-highest text-on-surface'
              "
              @click="selectAccount(acc)"
            >
              <div class="min-w-0 flex-1">
                <div class="flex items-center gap-2">
                  <span class="text-title-small font-medium truncate">{{ acc.name }}</span>
                  <span
                    v-if="client.activeAccountId === acc.id"
                    class="inline-flex items-center gap-1 px-2 py-0.5 rounded-corner-full bg-primary text-on-primary text-label-small shrink-0"
                  >
                    <LuCheck class="size-3" />
                    <span>当前</span>
                  </span>
                </div>
                <div class="text-label-small text-on-surface-variant truncate mt-0.5">
                  {{ acc.kind.toUpperCase() }} {{ acc.base_url ? `· ${acc.base_url}` : '· Offline SQLite' }}
                </div>
              </div>
              <MdIconButton
                v-if="acc.kind !== 'local'"
                title="移除账户"
                @click.stop="removeAccount(acc)"
              >
                <LuTrash2 class="size-4 text-error" />
              </MdIconButton>
            </div>
          </div>
        </MdCard>
      </div>
    </div>
  </section>
</template>
