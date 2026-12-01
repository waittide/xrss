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
const descId = useId()

const describedBy = computed(() => (props.error || props.helper ? descId : undefined))

const containerClasses = computed(() => {
  if (props.variant === 'filled') {
    return [
      'flex items-center gap-2 w-full rounded-t-corner-xs rounded-b-corner-none bg-surface-container-highest px-4 border-b transition-colors',
      props.error
        ? 'border-error focus-within:border-b-2 focus-within:border-error'
        : 'border-on-surface-variant focus-within:border-b-2 focus-within:border-primary',
      props.disabled ? 'opacity-38 pointer-events-none' : '',
    ]
  }
  return [
    'flex items-center gap-2 w-full rounded-corner-xs bg-transparent px-3.5 border transition-colors',
    props.error
      ? 'border-error focus-within:border-error focus-within:ring-1 focus-within:ring-error'
      : 'border-outline focus-within:border-primary focus-within:ring-1 focus-within:ring-primary',
    props.disabled ? 'opacity-38 pointer-events-none' : '',
  ]
})

function onInput(event: Event): void {
  const el = event.target as HTMLInputElement | HTMLTextAreaElement
  emit('update:modelValue', el.value)
}
</script>

<template>
  <div class="group flex flex-col gap-1 w-full">
    <label
      v-if="label"
      :for="inputId"
      class="text-label-medium px-1 transition-colors"
      :class="
        error
          ? 'text-error'
          : 'text-on-surface-variant group-focus-within:text-primary'
      "
    >
      {{ label }}
    </label>
    <div :class="[containerClasses, multiline ? 'items-start py-2.5' : 'min-h-12']">
      <span v-if="$slots.leading" class="text-on-surface-variant shrink-0 flex items-center">
        <slot name="leading" />
      </span>
      <textarea
        v-if="multiline"
        :id="inputId"
        :value="modelValue"
        :placeholder="placeholder"
        :rows="rows"
        :disabled="disabled"
        :aria-invalid="Boolean(error)"
        :aria-describedby="describedBy"
        class="w-full bg-transparent text-body-large text-on-surface placeholder:text-on-surface-variant/60 outline-none resize-y"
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
        :aria-invalid="Boolean(error)"
        :aria-describedby="describedBy"
        class="w-full h-11 bg-transparent text-body-large text-on-surface placeholder:text-on-surface-variant/60 outline-none"
        @input="onInput"
      />
      <span v-if="$slots.trailing" class="text-on-surface-variant shrink-0 flex items-center">
        <slot name="trailing" />
      </span>
    </div>
    <span
      v-if="error"
      :id="descId"
      role="alert"
      class="text-body-small text-error px-1"
    >
      {{ error }}
    </span>
    <span
      v-else-if="helper"
      :id="descId"
      class="text-body-small text-on-surface-variant px-1"
    >
      {{ helper }}
    </span>
  </div>
</template>
