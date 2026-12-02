<script setup lang="ts">
import { useId } from 'vue'
import { cn } from '@/lib/utils'
import Input from './Input.vue'
import Label from './Label.vue'
import Textarea from './Textarea.vue'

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
    class?: string
  }>(),
  {
    type: 'text',
    multiline: false,
    rows: 4,
    disabled: false,
    class: '',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
}>()

const fieldId = useId()
</script>

<template>
  <div :class="cn('flex flex-col gap-1.5 min-w-0 w-full', props.class)">
    <Label v-if="label" :for="fieldId" class="text-xs text-muted-foreground">
      {{ label }}
    </Label>
    <Textarea
      v-if="multiline"
      :id="fieldId"
      :model-value="modelValue"
      :placeholder="placeholder"
      :rows="rows"
      :disabled="disabled"
      :class="error ? 'border-destructive focus-visible:ring-destructive' : ''"
      @update:model-value="(v) => emit('update:modelValue', v)"
    />
    <Input
      v-else
      :id="fieldId"
      :type="type"
      :model-value="modelValue"
      :placeholder="placeholder"
      :disabled="disabled"
      :autocomplete="autocomplete"
      :class="error ? 'border-destructive focus-visible:ring-destructive' : ''"
      @update:model-value="(v) => emit('update:modelValue', v)"
    />
    <p v-if="error" class="text-xs text-destructive">{{ error }}</p>
    <p v-else-if="helper" class="text-xs text-muted-foreground">{{ helper }}</p>
  </div>
</template>
