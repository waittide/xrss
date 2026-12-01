<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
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

const heightClass = computed(() =>
  props.size === 'sm' ? 'h-9 px-3.5' : props.size === 'lg' ? 'h-12 px-4' : 'h-10 px-4',
)

function onInput(event: Event): void {
  emit('update:modelValue', (event.target as HTMLInputElement).value)
}

function clear(): void {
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
  <div
    class="flex items-center gap-2.5 w-full rounded-corner-full bg-surface-container-high text-on-surface border border-transparent transition-colors focus-within:border-primary focus-within:bg-surface-container-highest"
    :class="heightClass"
  >
    <LuSearch class="size-4 text-on-surface-variant shrink-0" aria-hidden="true" />
    <input
      ref="inputRef"
      type="search"
      :value="modelValue"
      :placeholder="placeholder"
      :aria-label="ariaLabel || placeholder"
      class="flex-1 min-w-0 bg-transparent text-body-medium text-on-surface placeholder:text-on-surface-variant/75 outline-none select-text"
      @input="onInput"
    />
    <button
      v-if="modelValue"
      type="button"
      aria-label="清除搜索"
      class="inline-flex size-6 items-center justify-center rounded-corner-full text-on-surface-variant hover:bg-on-surface/8 hover:text-on-surface cursor-pointer shrink-0 transition-colors"
      @click="clear"
    >
      <LuX class="size-4" />
    </button>
  </div>
</template>
