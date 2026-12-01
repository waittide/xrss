<script setup lang="ts">
import { computed, ref } from 'vue'
import { MdButton, MdDialog, MdSelect, MdSwitch, MdTextField } from '@/components/ui'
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

const kinds: { id: AccountKind; label: string; defaultName: string; placeholder: string }[] = [
  { id: 'miniflux', label: 'XRSS（Miniflux 协议）', defaultName: 'XRSS', placeholder: 'https://xrss.example.com' },
  { id: 'fever', label: 'Fever 协议', defaultName: 'Fever', placeholder: 'https://xrss.example.com/fever/' },
  { id: 'google_reader', label: 'Google Reader（FreshRSS 兼容）', defaultName: 'Google Reader', placeholder: 'https://xrss.example.com' },
]

function uniqueFallbackName(): string {
  const base = kinds.find((k) => k.id === kind.value)?.defaultName || '账户'
  if (!client.isAccountNameTaken(base)) return base
  let idx = 2
  while (client.isAccountNameTaken(`${base} ${idx}`)) {
    idx += 1
  }
  return `${base} ${idx}`
}

const resolvedName = computed(() => name.value.trim() || uniqueFallbackName())

const nameError = computed(() => {
  const raw = name.value.trim()
  if (!raw) return ''
  if (raw.length > 60) return '账户名称不能超过 60 个字符'
  if (client.isAccountNameTaken(raw)) return `账户名称「${raw}」已存在`
  return ''
})

function currentPayload() {
  return {
    name: resolvedName.value,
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
  if (nameError.value) return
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
    snackbar.show(`已连接：${acc.name}`)
    emit('close')
  } catch (err) {
    snackbar.show(err instanceof Error ? err.message : String(err), 'error')
  } finally {
    saving.value = false
  }
}
</script>

<template>
  <MdDialog :open="open" title="添加同步账户" @close="emit('close')">
    <div class="flex flex-col gap-3.5">
      <MdSelect
        :model-value="kind"
        label="账户类型"
        :options="kinds.map((item) => ({ value: item.id, label: item.label }))"
        @update:model-value="(v) => (kind = v as AccountKind)"
      />

      <MdTextField
        v-model="name"
        label="账户名称"
        :placeholder="uniqueFallbackName()"
        :error="nameError"
        helper="名称不可与已有账户重复"
      />
      <MdTextField
        v-model="baseUrl"
        label="服务器地址"
        :placeholder="kinds.find((k) => k.id === kind)?.placeholder"
      />

      <MdTextField
        v-if="kind === 'miniflux' || kind === 'fever'"
        v-model="apiKey"
        label="API 密钥（可选）"
        placeholder="留空则使用用户名和密码"
      />

      <div class="grid grid-cols-1 sm:grid-cols-2 gap-3">
        <MdTextField v-model="username" label="用户名" />
        <MdTextField v-model="password" type="password" label="密码" />
      </div>

      <MdSwitch
        v-model="allowInsecure"
        label="允许自签名证书"
      />

      <p v-if="testResult" class="text-body-small text-primary px-1">{{ testResult }}</p>
    </div>

    <template #actions>
      <MdButton variant="outlined" :loading="testing" @click="handleTest">
        测试连接
      </MdButton>
      <MdButton variant="text" @click="emit('close')">取消</MdButton>
      <MdButton
        :loading="saving"
        :disabled="!baseUrl.trim() || Boolean(nameError)"
        @click="handleSave"
      >
        保存并切换
      </MdButton>
    </template>
  </MdDialog>
</template>
