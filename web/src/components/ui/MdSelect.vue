<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, useId, watch } from 'vue'
import { LuCheck, LuChevronDown, LuSearch } from 'vue-icons-plus/lu'

export interface MdSelectOption {
  value: string
  label: string
  description?: string
  badge?: string | number
  previewFont?: string
  iconSrc?: string
  colorSwatch?: string
}

const props = withDefaults(
  defineProps<{
    modelValue: string
    options: MdSelectOption[]
    label?: string
    placeholder?: string
    variant?: 'field' | 'pill' | 'compact'
    searchable?: boolean
    searchPlaceholder?: string
    disabled?: boolean
  }>(),
  {
    label: '',
    placeholder: '',
    variant: 'field',
    searchable: false,
    searchPlaceholder: '搜索...',
    disabled: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
  change: [value: string]
}>()

const selectId = useId()
const open = ref(false)
const query = ref('')
const highlightedIdx = ref(0)
const triggerRef = ref<HTMLButtonElement | null>(null)
const menuRef = ref<HTMLDivElement | null>(null)
const searchRef = ref<HTMLInputElement | null>(null)
const menuStyle = ref<Record<string, string>>({})

const selectedOption = computed(
  () => props.options.find((opt) => opt.value === props.modelValue) ?? null,
)

const filteredOptions = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!props.searchable || !q) return props.options
  return props.options.filter(
    (opt) =>
      opt.label.toLowerCase().includes(q) ||
      (opt.description && opt.description.toLowerCase().includes(q)),
  )
})

function onNativeSelectChange(event: Event): void {
  const target = event.target as { value?: string | null }
  const val = typeof target.value === 'string' ? target.value : ''
  emit('update:modelValue', val)
  emit('change', val)
}

function updatePosition(): void {
  const trigger = triggerRef.value
  if (!trigger) return
  const rect = trigger.getBoundingClientRect()
  const maxMenuHeight = 300
  const spaceBelow = window.innerHeight - rect.bottom - 12
  const spaceAbove = rect.top - 12
  const openUpward = spaceBelow < 180 && spaceAbove > spaceBelow
  const width = Math.max(rect.width, 200)
  const left = Math.max(8, Math.min(rect.left, window.innerWidth - width - 8))

  if (openUpward) {
    menuStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 6}px`,
      minWidth: `${width}px`,
      maxWidth: `${Math.min(380, window.innerWidth - 16)}px`,
      maxHeight: `${Math.min(maxMenuHeight, Math.max(140, spaceAbove))}px`,
    }
  } else {
    menuStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      top: `${rect.bottom + 6}px`,
      minWidth: `${width}px`,
      maxWidth: `${Math.min(380, window.innerWidth - 16)}px`,
      maxHeight: `${Math.min(maxMenuHeight, Math.max(140, spaceBelow))}px`,
    }
  }
}

function openMenu(): void {
  if (props.disabled) return
  open.value = true
  query.value = ''
  const idx = props.options.findIndex((o) => o.value === props.modelValue)
  highlightedIdx.value = idx >= 0 ? idx : 0
  void nextTick(() => {
    updatePosition()
    if (props.searchable) {
      searchRef.value?.focus()
    }
  })
}

function closeMenu(restoreFocus = false): void {
  open.value = false
  query.value = ''
  if (restoreFocus) {
    triggerRef.value?.focus()
  }
}

function toggleMenu(): void {
  if (open.value) closeMenu()
  else openMenu()
}

function selectOption(opt: MdSelectOption): void {
  emit('update:modelValue', opt.value)
  emit('change', opt.value)
  closeMenu(true)
}

function onKeydown(e: KeyboardEvent): void {
  if (!open.value) {
    if (e.key === 'ArrowDown' || e.key === 'Enter' || e.key === ' ') {
      e.preventDefault()
      openMenu()
    }
    return
  }
  const list = filteredOptions.value
  if (e.key === 'Escape') {
    e.preventDefault()
    closeMenu(true)
  } else if (e.key === 'ArrowDown') {
    e.preventDefault()
    if (list.length) highlightedIdx.value = (highlightedIdx.value + 1) % list.length
  } else if (e.key === 'ArrowUp') {
    e.preventDefault()
    if (list.length) highlightedIdx.value = (highlightedIdx.value - 1 + list.length) % list.length
  } else if (e.key === 'Enter') {
    e.preventDefault()
    const item = list[highlightedIdx.value]
    if (item) selectOption(item)
  }
}

function onDocPointerDown(e: PointerEvent): void {
  if (!open.value) return
  const target = e.target as Node | null
  if (!target) return
  if (triggerRef.value?.contains(target) || menuRef.value?.contains(target)) return
  closeMenu()
}

watch(open, (isOpen) => {
  if (isOpen) {
    window.addEventListener('pointerdown', onDocPointerDown, true)
    window.addEventListener('resize', updatePosition)
    window.addEventListener('scroll', updatePosition, true)
  } else {
    window.removeEventListener('pointerdown', onDocPointerDown, true)
    window.removeEventListener('resize', updatePosition)
    window.removeEventListener('scroll', updatePosition, true)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('pointerdown', onDocPointerDown, true)
  window.removeEventListener('resize', updatePosition)
  window.removeEventListener('scroll', updatePosition, true)
})
</script>

<template>
  <!-- Standard non-searchable select backed directly by @m3e/web -->
  <m3e-form-field
    v-if="!searchable"
    class="m3e-select-field"
    variant="outlined"
    hide-subscript="always"
  >
    <label v-if="label" slot="label" :for="selectId">{{ label }}</label>
    <m3e-select
      :id="selectId"
      :disabled="disabled"
      :value="modelValue"
      @change="onNativeSelectChange"
    >
      <m3e-option
        v-for="opt in options"
        :key="opt.value"
        :value="opt.value"
        :selected="opt.value === modelValue"
      >
        <span class="opt-row">
          <img v-if="opt.iconSrc" :src="opt.iconSrc" alt="" class="opt-icon" />
          <span
            v-else-if="opt.colorSwatch"
            class="opt-swatch"
            :style="{ backgroundColor: opt.colorSwatch }"
          />
          <span
            class="opt-label"
            :style="opt.previewFont ? { fontFamily: opt.previewFont } : undefined"
          >
            {{ opt.label }}
          </span>
        </span>
      </m3e-option>
    </m3e-select>
  </m3e-form-field>

  <!-- Searchable rich select (used for 100+ system font pickers with live font previews) -->
  <div v-else class="searchable-select">
    <button
      ref="triggerRef"
      type="button"
      role="combobox"
      :aria-expanded="open"
      :aria-label="label || placeholder"
      :disabled="disabled"
      class="searchable-trigger"
      :class="{ 'is-open': open }"
      @click="toggleMenu"
      @keydown="onKeydown"
    >
      <fieldset aria-hidden="true" class="searchable-outline">
        <legend v-if="label" class="searchable-legend">{{ label }}</legend>
      </fieldset>
      <span class="searchable-value">
        <img
          v-if="selectedOption?.iconSrc"
          :src="selectedOption.iconSrc"
          alt=""
          class="opt-icon"
        />
        <span
          v-else-if="selectedOption?.colorSwatch"
          class="opt-swatch"
          :style="{ backgroundColor: selectedOption.colorSwatch }"
        />
        <span
          class="searchable-value-text md-body-large"
          :style="selectedOption?.previewFont ? { fontFamily: selectedOption.previewFont } : undefined"
        >
          {{ selectedOption?.label ?? placeholder }}
        </span>
      </span>
      <LuChevronDown class="chevron-icon" :class="{ 'is-rotated': open }" />
    </button>

    <Teleport to="body">
      <div
        v-if="open"
        ref="menuRef"
        role="listbox"
        :style="menuStyle"
        class="searchable-menu"
        @keydown="onKeydown"
      >
        <div class="search-header">
          <div class="search-box">
            <LuSearch class="search-icon" />
            <input
              ref="searchRef"
              v-model="query"
              type="text"
              :placeholder="searchPlaceholder"
              class="search-input md-body-small"
              @input="highlightedIdx = 0"
            />
          </div>
        </div>

        <div class="options-scroll">
          <div v-if="!filteredOptions.length" class="options-empty md-body-small">
            无匹配选项
          </div>
          <button
            v-for="(opt, idx) in filteredOptions"
            :key="opt.value"
            type="button"
            role="option"
            :aria-selected="opt.value === modelValue"
            class="option-btn"
            :class="{
              'is-selected': opt.value === modelValue,
              'is-highlighted': idx === highlightedIdx && opt.value !== modelValue,
            }"
            @mouseenter="highlightedIdx = idx"
            @click="selectOption(opt)"
          >
            <span class="option-main">
              <span
                class="option-title md-body-medium"
                :style="opt.previewFont ? { fontFamily: opt.previewFont } : undefined"
              >
                {{ opt.label }}
              </span>
              <span v-if="opt.description" class="option-desc md-label-small">
                {{ opt.description }}
              </span>
            </span>
            <LuCheck v-if="opt.value === modelValue" class="check-icon" />
          </button>
        </div>
      </div>
    </Teleport>
  </div>
</template>

<style scoped>
.m3e-select-field {
  --m3e-form-field-width: 100%;
  width: 100%;
  min-width: 0;
  display: block;
}

.opt-row {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.opt-icon {
  width: 1.125rem;
  height: 1.125rem;
  border-radius: var(--md-sys-shape-corner-extra-small);
  flex-shrink: 0;
}

.opt-swatch {
  width: 0.875rem;
  height: 0.875rem;
  border-radius: var(--md-sys-shape-corner-full);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline) 45%, transparent);
  flex-shrink: 0;
  display: inline-block;
}

.opt-label {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.searchable-select {
  position: relative;
  display: flex;
  flex-direction: column;
  width: 100%;
  min-width: 0;
}

.searchable-trigger {
  position: relative;
  display: inline-flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.5rem;
  width: 100%;
  height: 3.5rem;
  padding: 0 0.875rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-extra-small);
  background: transparent;
  color: var(--md-sys-color-on-surface);
  cursor: pointer;
}

.searchable-outline {
  position: absolute;
  inset: -0.375rem 0 0 0;
  margin: 0;
  padding: 0 0.625rem;
  border: 1px solid var(--md-sys-color-outline);
  border-radius: var(--md-sys-shape-corner-extra-small);
  pointer-events: none;
  text-align: left;
  transition: border-color 150ms var(--md-sys-motion-easing-standard),
    border-width 150ms var(--md-sys-motion-easing-standard);
}

.searchable-legend {
  padding: 0 0.25rem;
  font-size: var(--md-sys-typescale-body-small-size);
  line-height: 1;
  color: var(--md-sys-color-on-surface-variant);
  max-width: 100%;
  white-space: nowrap;
}

.searchable-trigger:hover:not(:disabled) .searchable-outline {
  border-color: var(--md-sys-color-on-surface);
}

.searchable-trigger.is-open .searchable-outline,
.searchable-trigger:focus-visible .searchable-outline {
  border-color: var(--md-sys-color-primary);
  border-width: 2px;
}

.searchable-trigger.is-open .searchable-legend,
.searchable-trigger:focus-visible .searchable-legend {
  color: var(--md-sys-color-primary);
}

.searchable-trigger:focus-visible {
  outline: none;
}

.searchable-trigger:disabled {
  opacity: 0.38;
  cursor: not-allowed;
}

.searchable-value {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
  flex: 1;
}

.searchable-value-text {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  text-align: left;
}

.chevron-icon {
  width: 1.125rem;
  height: 1.125rem;
  color: var(--md-sys-color-on-surface-variant);
  flex-shrink: 0;
  transition: transform 150ms var(--md-sys-motion-easing-standard);
}

.chevron-icon.is-rotated {
  transform: rotate(180deg);
}

.searchable-menu {
  z-index: var(--z-popover);
  display: flex;
  flex-direction: column;
  border-radius: var(--md-sys-shape-corner-medium);
  background: var(--md-sys-color-surface-container-high);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 50%, transparent);
  box-shadow: var(--md-sys-elevation-3);
  overflow: hidden;
}

.search-header {
  padding: 0.5rem;
  border-bottom: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 40%, transparent);
}

.search-box {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  height: 2.25rem;
  padding: 0 0.75rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-surface-container-highest);
}

.search-icon {
  width: 0.875rem;
  height: 0.875rem;
  color: var(--md-sys-color-on-surface-variant);
  flex-shrink: 0;
}

.search-input {
  flex: 1;
  min-width: 0;
  border: none;
  background: transparent;
  color: var(--md-sys-color-on-surface);
  outline: none;
}

.search-input::placeholder {
  color: color-mix(in srgb, var(--md-sys-color-on-surface-variant) 70%, transparent);
}

.options-scroll {
  overflow-y: auto;
  padding: 0.25rem;
  display: flex;
  flex-direction: column;
  gap: 0.125rem;
}

.options-empty {
  padding: 1.5rem 0.75rem;
  text-align: center;
  color: var(--md-sys-color-on-surface-variant);
}

.option-btn {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 0.75rem;
  width: 100%;
  padding: 0.5rem 0.75rem;
  border: none;
  border-radius: var(--md-sys-shape-corner-small);
  background: transparent;
  color: var(--md-sys-color-on-surface);
  text-align: left;
  cursor: pointer;
  transition: background-color 120ms ease;
}

.option-btn.is-highlighted {
  background: color-mix(in srgb, var(--md-sys-color-on-surface) 8%, transparent);
}

.option-btn.is-selected {
  background: var(--md-sys-color-secondary-container);
  color: var(--md-sys-color-on-secondary-container);
}

.option-main {
  display: flex;
  flex-direction: column;
  min-width: 0;
  flex: 1;
}

.option-title {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.option-desc {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.check-icon {
  width: 1rem;
  height: 1rem;
  color: var(--md-sys-color-primary);
  flex-shrink: 0;
}
</style>
