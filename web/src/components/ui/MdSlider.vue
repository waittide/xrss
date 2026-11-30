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
  const decimals = String(step).includes('.') ? String(step).split('.')[1]!.length : 0
  return Number(clamped.toFixed(decimals))
}

function updateFromClientX(clientX: number): void {
  const el = trackRef.value
  if (!el) return
  const rect = el.getBoundingClientRect()
  if (rect.width <= 0) return
  const ratio = Math.max(0, Math.min(1, (clientX - rect.left) / rect.width))
  const next = quantize(props.min + ratio * (safeMax.value - props.min))
  if (next !== props.modelValue) {
    emit('update:modelValue', next)
  }
}

function onPointerDown(e: PointerEvent): void {
  if (props.disabled) return
  e.preventDefault()
  dragging.value = true
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  updateFromClientX(e.clientX)
}

function onPointerMove(e: PointerEvent): void {
  if (!dragging.value || props.disabled) return
  updateFromClientX(e.clientX)
}

function onPointerUp(e: PointerEvent): void {
  if (!dragging.value) return
  dragging.value = false
  if ((e.currentTarget as HTMLElement).hasPointerCapture(e.pointerId)) {
    ;(e.currentTarget as HTMLElement).releasePointerCapture(e.pointerId)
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
    class="relative flex items-center h-8 w-full select-none touch-none outline-none group"
    :class="disabled ? 'opacity-45 cursor-not-allowed' : 'cursor-pointer'"
    @pointerdown="onPointerDown"
    @pointermove="onPointerMove"
    @pointerup="onPointerUp"
    @pointercancel="onPointerUp"
    @keydown="onKeydown"
  >
    <!-- Inactive Track -->
    <div class="w-full h-1.5 rounded-corner-full bg-surface-container-highest overflow-hidden">
      <!-- Active Track -->
      <div
        class="h-full bg-primary rounded-corner-full transition-[width] duration-75"
        :style="{ width: `${percent}%` }"
      />
    </div>

    <!-- MD3 Handle / Thumb -->
    <div
      class="absolute top-1/2 -translate-y-1/2 -translate-x-1/2 flex items-center justify-center pointer-events-none"
      :style="{ left: `${percent}%` }"
    >
      <div
        class="size-8 rounded-corner-full flex items-center justify-center transition-colors"
        :class="dragging ? 'bg-primary/18' : 'group-hover:bg-primary/12 group-focus-visible:bg-primary/16'"
      >
        <div
          class="size-4.5 rounded-corner-full bg-primary shadow-elevation-1 transition-transform"
          :class="dragging ? 'scale-110' : ''"
        />
      </div>
    </div>
  </div>
</template>
