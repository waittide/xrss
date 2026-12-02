<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    modelValue: number
    min?: number
    max?: number
    step?: number
    disabled?: boolean
    ariaLabel?: string
  }>(),
  {
    min: 0,
    max: 100,
    step: 1,
    disabled: false,
    ariaLabel: 'Slider',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: number]
  change: [value: number]
}>()

function extractValue(event: Event): number {
  const target = event.target as { value?: number | null }
  const val = Number(target.value)
  return Number.isFinite(val) ? val : props.modelValue
}

function onInput(event: Event): void {
  emit('update:modelValue', extractValue(event))
}

function onChange(event: Event): void {
  const val = extractValue(event)
  emit('update:modelValue', val)
  emit('change', val)
}
</script>

<template>
  <m3e-slider
    class="xrss-slider"
    :min="min"
    :max="max"
    :step="step"
    :disabled="disabled"
    labelled
    size="small"
  >
    <m3e-slider-thumb
      :value="modelValue"
      :aria-label="ariaLabel"
      @input="onInput"
      @change="onChange"
    />
  </m3e-slider>
</template>

<style scoped>
.xrss-slider {
  width: 100%;
}
</style>
