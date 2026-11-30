<script setup lang="ts">
import { ref } from 'vue'
import { MdButton, MdChip, MdDialog, MdSwitch, MdTextField } from '@/components/ui'
import { useSnackbarStore } from '@/stores/snackbar'
import { clientApi, type AccountKind } from '../api'
import { useClientStore } from '../stores/client'

defineProps<{
  open: boolean
}>()

const emit = defineEmits<{
  close: []
}>()

const client = useClientStore()
const snackbar = useSnackbarStore()

const kind = ref<AccountKind>('miniflux')
const name = ref('')
const baseUrl = ref('')
const apiKey = ref('')
const username = ref('')
const password = ref('')
const allowInsecure = ref(false)
const testing = ref(false)
const saving = ref(false)
const testResult = ref('')

const kinds: { id: AccountKind; label: string; placeholder: string }[] = [
  { id: 'miniflux', label: 'XRSS / Miniflux', placeholder: 'http://127.0.0.1:8092' },
  { id: 'fever', label: 'Fever API', placeholder: 'http://127.0.0.1:8092/fever/' },
  { id: 'google_reader', label: 'Google Reader / FreshRSS', placeholder: 'http://127.0.0.1:8092' },
]

function currentPayload() {
  return {
    name: name.value.trim() || kinds.find((k) => k.id === kind.value)?.label || 'Account',
    kind: kind.value,
    base_url: baseUrl.value.trim(),
    allow_insecure_tls: allowInsecure.value,
    api_key: apiKey.value.trim(),
    username: username.value.trim(),
    password: password.value,
  }
}

async function handleTest(): Promise<void> {
  testing.value = true
  testResult.value = ''
  try {
    const res = await clientApi.testAccount(currentPayload())
    testResult.value = res.message
    snackbar.show(res.message, 'success')
  } catch (err) {
    const msg = err instanceof Error ? err.message : String(err)
    testResult.value = msg
    snackbar.show(msg, 'error')
  } finally {
    testing.value = false
  }
}

async function handleSave(): Promise<void> {
  saving.value = true
  try {
    const acc = await clientApi.addAccount(currentPayload())
    await client.reloadAccounts()
    await client.selectAccount(acc.id)
    name.value = ''
    baseUrl.value = ''
    apiKey.value = ''
    username.value = ''
    password.value = ''
    testResult.value = ''
    snackbar.show(`Connected: ${acc.name}`)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <MdDialog :open="open" title="添加同步账户 / Add Account" @close="emit('close')">
    <div class="flex flex-col gap-3.5">
      <div class="flex flex-wrap gap-2">
        <MdChip
          v-for="item in kinds"
          :key="item.id"
          :selected="kind === item.id"
          @click="kind = item.id"
        >
          {{ item.label }}
        </MdChip>
      </div>

      <MdTextField v-model="name" label="账户名称 / Display Name" placeholder="My XRSS Server" />
      <MdTextField
        v-model="baseUrl"
        label="服务器地址 / Server URL"
        :placeholder="kinds.find((k) => k.id === kind)?.placeholder"
      />

      <MdTextField
        v-if="kind === 'miniflux' || kind === 'fever'"
        v-model="apiKey"
        label="API Key（可选，留空则用账号密码）"
        placeholder="X-Auth-Token or Fever MD5 API key"
      />

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <MdTextField v-model="username" label="用户名 / Username" />
        <MdTextField v-model="password" type="password" label="密码 / Password" />
      </div>

      <MdSwitch
        v-model="allowInsecure"
        label="允许自签名证书 (Allow Self-Signed TLS)"
      />

      <p v-if="testResult" class="text-body-small text-primary px-1">{{ testResult }}</p>
    </div>

    <template #actions>
      <MdButton variant="outlined" :loading="testing" @click="handleTest">
        测试连接 / Test
      </MdButton>
      <MdButton variant="text" @click="emit('close')">取消</MdButton>
      <MdButton :loading="saving" :disabled="!baseUrl.trim()" @click="handleSave">
        保存并切换
      </MdButton>
    </template>
  </MdDialog>
</template>
