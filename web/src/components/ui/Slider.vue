<script setup lang="ts">
import { computed } from 'vue'
import { SliderRange, SliderRoot, SliderThumb, SliderTrack } from 'reka-ui'
import { cn } from '@/lib/utils'

const props = withDefaults(
  defineProps<{
    modelValue: number
    min?: number
    max?: number
    step?: number
    disabled?: boolean
    ariaLabel?: string
    class?: string
  }>(),
  {
    min: 0,
    max: 100,
    step: 1,
    disabled: false,
    class: '',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: number]
}>()

const arrayVal = computed(() => [props.modelValue])

function onUpdate(next: number[] | undefined): void {
  const v = next?.[0]
  if (typeof v === 'number' && Number.isFinite(v)) {
    emit('update:modelValue', v)
  }
}
</script>

<template>
  <SliderRoot
    :model-value="arrayVal"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    :class="
      cn(
        'relative flex w-full touch-none select-none items-center py-1.5',
        disabled && 'opacity-50 pointer-events-none',
        props.class,
      )
    "
    @update:model-value="onUpdate"
  >
    <SliderTrack class="relative h-1.5 w-full grow overflow-hidden rounded-full bg-secondary">
      <SliderRange class="absolute h-full bg-primary" />
    </SliderTrack>
    <SliderThumb
      :aria-label="ariaLabel"
      class="block size-4 rounded-full border border-primary/50 bg-background shadow-sm transition-colors focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring cursor-pointer"
    />
  </SliderRoot>
</template>
