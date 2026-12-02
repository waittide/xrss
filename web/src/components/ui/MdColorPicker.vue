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
const triggerRef = ref<HTMLElement | null>(null)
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

function onHexInput(e: Event): void {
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

function onDocPointerDown(e: PointerEvent): void {
  if (!open.value) return
  const target = e.target as Node | null
  if (!target) return
  if (triggerRef.value?.contains(target) || panelRef.value?.contains(target)) return
  open.value = false
}

function onDocKeydown(e: KeyboardEvent): void {
  if (open.value && e.key === 'Escape') {
    open.value = false
  }
}

watch(open, (isOpen) => {
  if (isOpen) {
    window.addEventListener('pointerdown', onDocPointerDown, true)
    window.addEventListener('keydown', onDocKeydown)
    window.addEventListener('resize', updatePanelPosition)
  } else {
    window.removeEventListener('pointerdown', onDocPointerDown, true)
    window.removeEventListener('keydown', onDocKeydown)
    window.removeEventListener('resize', updatePanelPosition)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('pointerdown', onDocPointerDown, true)
  window.removeEventListener('keydown', onDocKeydown)
  window.removeEventListener('resize', updatePanelPosition)
})
</script>

<template>
  <span ref="triggerRef" class="picker-trigger-wrap">
    <m3e-button
      variant="outlined"
      size="small"
      :aria-expanded="open"
      @click="toggle"
    >
      <span
        slot="icon"
        class="trigger-swatch"
        :style="{ backgroundColor: modelValue }"
      />
      <span class="trigger-label">{{ label }}</span>
      <LuPipette slot="trailing-icon" class="trigger-icon" />
    </m3e-button>
  </span>

  <Teleport to="body">
    <div
      v-if="open"
      ref="panelRef"
      :style="panelStyle"
      class="picker-panel"
    >
      <div
        ref="svRef"
        class="sv-plane"
        :style="{
          backgroundColor: pureHueCss,
          backgroundImage:
            'linear-gradient(to top, #000, transparent), linear-gradient(to right, #fff, transparent)',
        }"
        @pointerdown="onSvDown"
        @pointermove="onSvMove"
      >
        <div
          class="sv-cursor"
          :style="{ left: `${sat}%`, top: `${100 - val}%`, backgroundColor: modelValue }"
        />
      </div>

      <div
        ref="hueRef"
        class="hue-track"
        :style="{
          background:
            'linear-gradient(to right, #ff0000 0%, #ffff00 17%, #00ff00 33%, #00ffff 50%, #0000ff 67%, #ff00ff 83%, #ff0000 100%)',
        }"
        @pointerdown="onHueDown"
        @pointermove="onHueMove"
      >
        <div
          class="hue-thumb"
          :style="{ left: `${(hue / 359) * 100}%`, backgroundColor: pureHueCss }"
        />
      </div>

      <div class="hex-row">
        <span class="hex-preview" :style="{ backgroundColor: modelValue }" />
        <input
          type="text"
          :value="hexInput"
          maxlength="7"
          spellcheck="false"
          aria-label="Hex 颜色值"
          class="hex-input"
          @input="onHexInput"
        />
        <m3e-button variant="tonal" size="extra-small" @click="open = false">
          完成
        </m3e-button>
      </div>
    </div>
  </Teleport>
</template>

<style scoped>
.picker-trigger-wrap {
  display: inline-flex;
  align-items: center;
  flex-shrink: 0;
}

.trigger-swatch {
  width: 0.9rem;
  height: 0.9rem;
  border-radius: var(--md-sys-shape-corner-full);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline) 50%, transparent);
  display: inline-block;
  flex-shrink: 0;
}

.trigger-label {
  white-space: nowrap;
}

.trigger-icon {
  width: 0.875rem;
  height: 0.875rem;
}

.picker-panel {
  z-index: var(--z-popover);
  border-radius: var(--md-sys-shape-corner-large);
  background: var(--md-sys-color-surface-container-high);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 50%, transparent);
  box-shadow: var(--md-sys-elevation-3);
  padding: 0.875rem;
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
  user-select: none;
}

.sv-plane {
  position: relative;
  height: 9rem;
  width: 100%;
  border-radius: var(--md-sys-shape-corner-medium);
  overflow: hidden;
  cursor: crosshair;
  touch-action: none;
}

.sv-cursor {
  position: absolute;
  width: 1rem;
  height: 1rem;
  border-radius: var(--md-sys-shape-corner-full);
  border: 2px solid #ffffff;
  box-shadow: var(--md-sys-elevation-2);
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.hue-track {
  position: relative;
  height: 0.875rem;
  width: 100%;
  border-radius: var(--md-sys-shape-corner-full);
  cursor: pointer;
  touch-action: none;
}

.hue-thumb {
  position: absolute;
  top: 50%;
  width: 1rem;
  height: 1rem;
  border-radius: var(--md-sys-shape-corner-full);
  border: 2px solid #ffffff;
  box-shadow: var(--md-sys-elevation-2);
  transform: translate(-50%, -50%);
  pointer-events: none;
}

.hex-row {
  display: flex;
  align-items: center;
  gap: 0.5rem;
}

.hex-preview {
  width: 1.75rem;
  height: 1.75rem;
  border-radius: var(--md-sys-shape-corner-small);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 60%, transparent);
  flex-shrink: 0;
}

.hex-input {
  flex: 1;
  min-width: 0;
  height: 2rem;
  padding: 0 0.625rem;
  border-radius: var(--md-sys-shape-corner-small);
  background: var(--md-sys-color-surface-container-highest);
  border: 1px solid var(--md-sys-color-outline-variant);
  font-family: ui-monospace, SFMono-Regular, Menlo, Monaco, Consolas, monospace;
  font-size: 0.75rem;
  color: var(--md-sys-color-on-surface);
  outline: none;
}

.hex-input:focus {
  border-color: var(--md-sys-color-primary);
}
</style>
