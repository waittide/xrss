<script setup lang="ts">
import { onMounted, ref } from 'vue'
import { LuSearch, LuX } from 'vue-icons-plus/lu'

const props = withDefaults(
  defineProps<{
    modelValue: string
    placeholder?: string
    size?: 'sm' | 'md' | 'lg'
    autofocus?: boolean
    ariaLabel?: string
  }>(),
  {
    placeholder: '',
    size: 'md',
    autofocus: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
  clear: []
}>()

const inputRef = ref<HTMLInputElement | null>(null)

function onInput(event: Event): void {
  emit('update:modelValue', (event.target as HTMLInputElement).value)
}

function onClear(): void {
  emit('update:modelValue', '')
  emit('clear')
  inputRef.value?.focus()
}

onMounted(() => {
  if (props.autofocus) {
    inputRef.value?.focus()
  }
})
</script>

<template>
  <m3e-search-bar
    class="xrss-search-bar"
    :class="`size-${size}`"
    clearable
    clear-label="清除搜索"
    @clear="onClear"
  >
    <LuSearch slot="leading" class="search-icon" aria-hidden="true" />
    <input
      ref="inputRef"
      slot="input"
      type="search"
      :value="modelValue"
      :placeholder="placeholder"
      :aria-label="ariaLabel || placeholder"
      @input="onInput"
    />
    <LuX slot="clear-icon" class="search-icon" aria-hidden="true" />
  </m3e-search-bar>
</template>

<style scoped>
.xrss-search-bar {
  width: 100%;
  --m3e-search-bar-container-height: 2.5rem;
}

.xrss-search-bar.size-sm {
  --m3e-search-bar-container-height: 2.25rem;
}

.xrss-search-bar.size-lg {
  --m3e-search-bar-container-height: 3rem;
}

.search-icon {
  width: 1rem;
  height: 1rem;
  color: var(--md-sys-color-on-surface-variant);
}
</style>
