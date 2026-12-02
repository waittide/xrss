<script setup lang="ts">
import { computed, useId } from 'vue'

const props = withDefaults(
  defineProps<{
    modelValue: string
    label?: string
    placeholder?: string
    type?: string
    variant?: 'outlined' | 'filled'
    multiline?: boolean
    rows?: number
    disabled?: boolean
    error?: string
    helper?: string
    autocomplete?: string
  }>(),
  {
    type: 'text',
    variant: 'outlined',
    multiline: false,
    rows: 3,
    disabled: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const inputId = useId()
const hasSubscript = computed(() => Boolean(props.error || props.helper))

function onInput(event: Event): void {
  const el = event.target as HTMLInputElement | HTMLTextAreaElement
  emit('update:modelValue', el.value)
}
</script>

<template>
  <m3e-form-field
    class="xrss-form-field"
    :variant="variant"
    :error="Boolean(error)"
    :float-label="placeholder ? 'always' : 'auto'"
    :hide-subscript="hasSubscript ? 'auto' : 'always'"
  >
    <label v-if="label" slot="label" :for="inputId">{{ label }}</label>
    <span v-if="$slots.leading" slot="prefix" class="field-affix">
      <slot name="leading" />
    </span>
    <textarea
      v-if="multiline"
      :id="inputId"
      :value="modelValue"
      :placeholder="placeholder"
      :rows="rows"
      :disabled="disabled"
      class="field-textarea"
      @input="onInput"
    />
    <input
      v-else
      :id="inputId"
      :type="type"
      :value="modelValue"
      :placeholder="placeholder"
      :disabled="disabled"
      :autocomplete="autocomplete"
      @input="onInput"
    />
    <span v-if="$slots.trailing" slot="suffix" class="field-affix">
      <slot name="trailing" />
    </span>
    <span v-if="error" slot="error">{{ error }}</span>
    <span v-else-if="helper" slot="hint">{{ helper }}</span>
  </m3e-form-field>
</template>

<style scoped>
.xrss-form-field {
  --m3e-form-field-width: 100%;
  width: 100%;
  min-width: 0;
  display: block;
}

.field-affix {
  display: inline-flex;
  align-items: center;
  color: var(--md-sys-color-on-surface-variant);
}

.field-textarea {
  resize: vertical;
  width: 100%;
}
</style>
