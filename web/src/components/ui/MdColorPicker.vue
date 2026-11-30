<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
import { LuPipette } from 'vue-icons-plus/lu'

const props = withDefaults(
  defineProps<{
    modelValue: string
    label?: string
  }>(),
  {
    label: '自定义色',
  },
)

const emit = defineEmits<{
  'update:modelValue': [hex: string]
}>()

const open = ref(false)
const triggerRef = ref<HTMLButtonElement | null>(null)
const panelRef = ref<HTMLDivElement | null>(null)
const svRef = ref<HTMLDivElement | null>(null)
const hueRef = ref<HTMLDivElement | null>(null)
const panelStyle = ref<Record<string, string>>({})

const hue = ref(220)
const sat = ref(70)
const val = ref(80)
const hexInput = ref('#1d4ed8')

function clamp(n: number, min: number, max: number): number {
  return Math.max(min, Math.min(max, n))
}

function hexToHsv(hex: string): { h: number; s: number; v: number } | null {
  const clean = hex.trim().replace(/^#/, '')
  if (!/^[0-9a-fA-F]{6}$/.test(clean)) return null
  const r = parseInt(clean.slice(0, 2), 16) / 255
  const g = parseInt(clean.slice(2, 4), 16) / 255
  const b = parseInt(clean.slice(4, 6), 16) / 255
  const max = Math.max(r, g, b)
  const min = Math.min(r, g, b)
  const d = max - min
  let h = 0
  if (d !== 0) {
    if (max === r) h = ((g - b) / d) % 6
    else if (max === g) h = (b - r) / d + 2
    else h = (r - g) / d + 4
    h = Math.round(h * 60)
    if (h < 0) h += 360
  }
  const s = max === 0 ? 0 : Math.round((d / max) * 100)
  const v = Math.round(max * 100)
  return { h, s, v }
}

function hsvToHex(h: number, s: number, v: number): string {
  const sn = clamp(s, 0, 100) / 100
  const vn = clamp(v, 0, 100) / 100
  const c = vn * sn
  const x = c * (1 - Math.abs(((h / 60) % 2) - 1))
  const m = vn - c
  let r = 0
  let g = 0
  let b = 0
  if (h < 60) {
    r = c
    g = x
  } else if (h < 120) {
    r = x
    g = c
  } else if (h < 180) {
    g = c
    b = x
  } else if (h < 240) {
    g = x
    b = c
  } else if (h < 300) {
    r = x
    b = c
  } else {
    r = c
    b = x
  }
  const toHex = (n: number) =>
    Math.round((n + m) * 255)
      .toString(16)
      .padStart(2, '0')
  return `#${toHex(r)}${toHex(g)}${toHex(b)}`
}

function syncFromProp(hex: string): void {
  const parsed = hexToHsv(hex)
  if (!parsed) return
  hue.value = parsed.h
  sat.value = parsed.s
  val.value = parsed.v
  hexInput.value = hex.toLowerCase()
}

watch(
  () => props.modelValue,
  (next) => {
    if (next.toLowerCase() !== hexInput.value.toLowerCase()) {
      syncFromProp(next)
    }
  },
  { immediate: true },
)

const pureHueCss = computed(() => `hsl(${hue.value}, 100%, 50%)`)

function emitCurrent(): void {
  const hex = hsvToHex(hue.value, sat.value, val.value)
  hexInput.value = hex
  emit('update:modelValue', hex)
}

function updatePanelPosition(): void {
  const trigger = triggerRef.value
  if (!trigger) return
  const rect = trigger.getBoundingClientRect()
  const panelWidth = 264
  const panelHeight = 290
  const left = Math.max(8, Math.min(rect.left, window.innerWidth - panelWidth - 8))
  const spaceBelow = window.innerHeight - rect.bottom - 12
  if (spaceBelow < panelHeight && rect.top > panelHeight) {
    panelStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 8}px`,
      width: `${panelWidth}px`,
    }
  } else {
    panelStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      top: `${rect.bottom + 8}px`,
      width: `${panelWidth}px`,
    }
  }
}

function toggle(): void {
  open.value = !open.value
  if (open.value) {
    syncFromProp(props.modelValue)
    void nextTick(updatePanelPosition)
  }
}

function handleSvPointer(e: PointerEvent): void {
  const box = svRef.value
  if (!box) return
  const rect = box.getBoundingClientRect()
  const sx = clamp((e.clientX - rect.left) / rect.width, 0, 1)
  const sy = clamp((e.clientY - rect.top) / rect.height, 0, 1)
  sat.value = Math.round(sx * 100)
  val.value = Math.round((1 - sy) * 100)
  emitCurrent()
}

function onSvDown(e: PointerEvent): void {
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  handleSvPointer(e)
}

function onSvMove(e: PointerEvent): void {
  if (e.buttons !== 1) return
  handleSvPointer(e)
}

function handleHuePointer(e: PointerEvent): void {
  const bar = hueRef.value
  if (!bar) return
  const rect = bar.getBoundingClientRect()
  const ratio = clamp((e.clientX - rect.left) / rect.width, 0, 1)
  hue.value = Math.round(ratio * 359)
  emitCurrent()
}

function onHueDown(e: PointerEvent): void {
  ;(e.currentTarget as HTMLElement).setPointerCapture(e.pointerId)
  handleHuePointer(e)
}

function onHueMove(e: PointerEvent): void {
  if (e.buttons !== 1) return
  handleHuePointer(e)
}

function onHexInputChange(e: Event): void {
  const raw = (e.target as HTMLInputElement).value.trim()
  hexInput.value = raw
  const normalized = raw.startsWith('#') ? raw : `#${raw}`
  const parsed = hexToHsv(normalized)
  if (parsed) {
    hue.value = parsed.h
    sat.value = parsed.s
    val.value = parsed.v
    emit('update:modelValue', normalized.toLowerCase())
  }
}

function onOutsidePointer(e: MouseEvent): void {
  if (!open.value) return
  const target = e.target as Node | null
  if (
    target &&
    !triggerRef.value?.contains(target) &&
    !panelRef.value?.contains(target)
  ) {
    open.value = false
  }
}

function onKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape' && open.value) open.value = false
}

watch(open, (isOpen) => {
  if (isOpen) {
    window.addEventListener('mousedown', onOutsidePointer, true)
    window.addEventListener('keydown', onKeydown)
    window.addEventListener('resize', updatePanelPosition)
  } else {
    window.removeEventListener('mousedown', onOutsidePointer, true)
    window.removeEventListener('keydown', onKeydown)
    window.removeEventListener('resize', updatePanelPosition)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('mousedown', onOutsidePointer, true)
  window.removeEventListener('keydown', onKeydown)
  window.removeEventListener('resize', updatePanelPosition)
})
</script>

<template>
  <div class="inline-flex">
    <button
      ref="triggerRef"
      type="button"
      class="inline-flex items-center gap-2.5 h-11 px-3.5 rounded-corner-full bg-surface-container-high hover:bg-surface-container-highest text-label-large text-on-surface border border-outline-variant/50 transition-colors cursor-pointer"
      @click="toggle"
    >
      <span
        class="size-6 rounded-corner-full border border-outline-variant/70 shrink-0 shadow-elevation-1"
        :style="{ backgroundColor: modelValue }"
      />
      <span>{{ label }}</span>
      <LuPipette class="size-3.5 text-on-surface-variant" />
    </button>

    <Teleport to="body">
      <div
        v-if="open"
        ref="panelRef"
        :style="panelStyle"
        class="z-90 p-3.5 rounded-corner-xl bg-surface-container-high border border-outline-variant/50 shadow-elevation-3 flex flex-col gap-3 select-none"
      >
        <!-- Saturation / Value 2D Area -->
        <div
          ref="svRef"
          class="relative h-36 w-full rounded-corner-lg overflow-hidden cursor-crosshair touch-none"
          :style="{ backgroundColor: pureHueCss }"
          @pointerdown="onSvDown"
          @pointermove="onSvMove"
        >
          <div class="absolute inset-0 bg-gradient-to-r from-white to-transparent" />
          <div class="absolute inset-0 bg-gradient-to-t from-black to-transparent" />
          <div
            class="absolute size-4 rounded-corner-full border-2 border-white shadow-elevation-2 -translate-x-1/2 -translate-y-1/2 pointer-events-none"
            :style="{ left: `${sat}%`, top: `${100 - val}%` }"
          />
        </div>

        <!-- Hue Spectrum Bar -->
        <div
          ref="hueRef"
          class="relative h-4 w-full rounded-corner-full cursor-pointer touch-none"
          style="background: linear-gradient(to right, #ff0000 0%, #ffff00 17%, #00ff00 33%, #00ffff 50%, #0000ff 67%, #ff00ff 83%, #ff0000 100%)"
          @pointerdown="onHueDown"
          @pointermove="onHueMove"
        >
          <div
            class="absolute top-1/2 size-4.5 rounded-corner-full bg-white border-2 border-outline shadow-elevation-1 -translate-x-1/2 -translate-y-1/2 pointer-events-none"
            :style="{ left: `${(hue / 359) * 100}%` }"
          />
        </div>

        <!-- Preview & Hex Input -->
        <div class="flex items-center gap-2">
          <div
            class="size-9 rounded-corner-md border border-outline-variant/60 shrink-0"
            :style="{ backgroundColor: modelValue }"
          />
          <input
            :value="hexInput"
            type="text"
            maxlength="7"
            spellcheck="false"
            placeholder="#0061a4"
            class="flex-1 h-9 px-2.5 rounded-corner-md bg-surface-container-lowest border border-outline-variant text-body-medium font-mono text-on-surface outline-none focus:border-primary"
            @input="onHexInputChange"
          />
        </div>
      </div>
    </Teleport>
  </div>
</template>
