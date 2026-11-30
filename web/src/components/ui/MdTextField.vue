<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    modelValue: string
    label?: string
    placeholder?: string
    type?: string
    multiline?: boolean
    rows?: number
    disabled?: boolean
    error?: string
    helper?: string
    autocomplete?: string
  }>(),
  {
    type: 'text',
    multiline: false,
    rows: 3,
    disabled: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

function onInput(event: Event): void {
  const el = event.target as HTMLInputElement | HTMLTextAreaElement
  emit('update:modelValue', el.value)
}
</script>

<template>
  <label class="flex flex-col gap-1.5 w-full">
    <span v-if="label" class="text-label-medium text-on-surface-variant px-1">
      {{ label }}
    </span>
    <textarea
      v-if="multiline"
      :value="modelValue"
      :placeholder="placeholder"
      :rows="rows"
      :disabled="disabled"
      class="w-full rounded-corner-md border bg-surface-container-lowest px-3.5 py-2.5 text-body-medium text-on-surface placeholder:text-on-surface-variant/60 outline-none transition-colors focus:border-primary"
      :class="error ? 'border-error' : 'border-outline-variant'"
      @input="onInput"
    />
    <input
      v-else
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :disabled="disabled"
      :autocomplete="autocomplete"
      class="w-full h-11 rounded-corner-md border bg-surface-container-lowest px-3.5 text-body-medium text-on-surface placeholder:text-on-surface-variant/60 outline-none transition-colors focus:border-primary"
      :class="error ? 'border-error' : 'border-outline-variant'"
      @input="onInput"
    />
    <span v-if="error" class="text-body-small text-error px-1">{{ error }}</span>
    <span v-else-if="helper" class="text-body-small text-on-surface-variant px-1">{{ helper }}</span>
  </label>
</template>
