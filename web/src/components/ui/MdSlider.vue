<script setup lang="ts">
import { computed, ref } from 'vue'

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

const trackRef = ref<HTMLDivElement | null>(null)
const dragging = ref(false)

const safeMax = computed(() => (props.max > props.min ? props.max : props.min + 1))

const percent = computed(() => {
  const clamped = Math.max(props.min, Math.min(safeMax.value, props.modelValue))
  return ((clamped - props.min) / (safeMax.value - props.min)) * 100
})

function quantize(val: number): number {
  const step = props.step > 0 ? props.step : 1
  const snapped = Math.round((val - props.min) / step) * step + props.min
  const clamped = Math.max(props.min, Math.min(safeMax.value, snapped))
  const decimals = (step.toString().split('.')[1] || '').length
  return Number(clamped.toFixed(decimals))
}

function updateFromClientX(clientX: number): void {
  const rect = trackRef.value?.getBoundingClientRect()
  if (!rect || rect.width <= 0) return
  const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
  const raw = props.min + ratio * (safeMax.value - props.min)
  const next = quantize(raw)
  if (next !== props.modelValue) {
    emit('update:modelValue', next)
  }
}

function onPointerDown(e: PointerEvent): void {
  if (props.disabled) return
  dragging.value = true
  try {
    ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  } catch {
    // ignore
  }
  updateFromClientX(e.clientX)
}

function onPointerMove(e: PointerEvent): void {
  if (!dragging.value || props.disabled) return
  updateFromClientX(e.clientX)
}

function onPointerUp(e: PointerEvent): void {
  if (!dragging.value) return
  dragging.value = false
  try {
    ;(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId)
  } catch {
    // ignore
  }
  emit('change', props.modelValue)
}

function onKeydown(e: KeyboardEvent): void {
  if (props.disabled) return
  const step = props.step > 0 ? props.step : 1
  let next: number | null = null
  if (e.key === 'ArrowRight' || e.key === 'ArrowUp') next = quantize(props.modelValue + step)
  else if (e.key === 'ArrowLeft' || e.key === 'ArrowDown') next = quantize(props.modelValue - step)
  else if (e.key === 'Home') next = props.min
  else if (e.key === 'End') next = safeMax.value
  if (next !== null) {
    e.preventDefault()
    emit('update:modelValue', next)
    emit('change', next)
  }
}
</script>

<template>
  <div
    ref="trackRef"
    role="slider"
    :tabindex="disabled ? -1 : 0"
    :aria-label="ariaLabel"
    :aria-valuemin="min"
    :aria-valuemax="safeMax"
    :aria-valuenow="modelValue"
    :aria-disabled="disabled"
    class="relative flex items-center h-11 w-full select-none touch-none outline-none group focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary rounded-corner-sm"
    :class="disabled ? 'opacity-38 cursor-not-allowed' : 'cursor-pointer'"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @keydown="onKeydown"
  >
    <!-- MD3 Active & Inactive Tracks with Handle Gap -->
    <div class="relative flex items-center w-full h-4">
      <div
        class="h-full bg-primary rounded-l-corner-full rounded-r-corner-xs transition-[width] duration-75"
        :style="{ width: 'max(0px, calc(' + percent + '% - 6px))' }"
      />
      <div class="w-3 shrink-0" />
      <div
        class="relative flex-1 h-full bg-secondary-container rounded-r-corner-full rounded-l-corner-xs overflow-hidden"
      >
        <!-- MD3 Stop Indicator -->
        <span
          v-if="percent < 96"
          class="absolute right-1.5 top-1/2 -translate-y-1/2 size-1 rounded-corner-full bg-primary"
        />
      </div>
    </div>

    <!-- MD3 Vertical Pill Handle -->
    <div
      class="absolute top-1/2 -translate-y-1/2 -translate-x-1/2 flex items-center justify-center pointer-events-none"
      :style="{ left: percent + '%' }"
    >
      <div
        class="w-1 rounded-corner-full bg-primary transition-all duration-150"
        :class="dragging ? 'h-10 w-0.5' : 'h-8 group-hover:h-9'"
      />
    </div>
  </div>
</template>
