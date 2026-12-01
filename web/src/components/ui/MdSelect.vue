<script setup lang="ts">
import { computed, nextTick, onBeforeUnmount, ref, watch } from 'vue'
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

function updatePosition(): void {
  const trigger = triggerRef.value
  if (!trigger) return
  const rect = trigger.getBoundingClientRect()
  const maxMenuHeight = 280
  const spaceBelow = window.innerHeight - rect.bottom - 12
  const spaceAbove = rect.top - 12
  const openUpward = spaceBelow < 180 && spaceAbove > spaceBelow
  const width = Math.max(rect.width, 168)
  const left = Math.max(8, Math.min(rect.left, window.innerWidth - width - 8))

  if (openUpward) {
    menuStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      bottom: `${window.innerHeight - rect.top + 6}px`,
      minWidth: `${width}px`,
      maxWidth: `${Math.min(380, window.innerWidth - 16)}px`,
      maxHeight: `${Math.min(maxMenuHeight, spaceAbove)}px`,
    }
  } else {
    menuStyle.value = {
      position: 'fixed',
      left: `${left}px`,
      top: `${rect.bottom + 6}px`,
      minWidth: `${width}px`,
      maxWidth: `${Math.min(380, window.innerWidth - 16)}px`,
      maxHeight: `${Math.min(maxMenuHeight, Math.max(120, spaceBelow))}px`,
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
    if (props.searchable) searchRef.value?.focus()
  })
}

function closeMenu(): void {
  open.value = false
}

function toggleMenu(): void {
  if (open.value) closeMenu()
  else openMenu()
}

function selectOption(opt: MdSelectOption): void {
  emit('update:modelValue', opt.value)
  emit('change', opt.value)
  closeMenu()
  triggerRef.value?.focus()
}

function onTriggerKeydown(e: KeyboardEvent): void {
  if (props.disabled) return
  if (e.key === 'ArrowDown' || e.key === 'ArrowUp' || e.key === 'Enter' || e.key === ' ') {
    e.preventDefault()
    if (!open.value) {
      openMenu()
      return
    }
    const len = filteredOptions.value.length
    if (!len) return
    if (e.key === 'ArrowDown') {
      highlightedIdx.value = (highlightedIdx.value + 1) % len
    } else if (e.key === 'ArrowUp') {
      highlightedIdx.value = (highlightedIdx.value - 1 + len) % len
    } else if (e.key === 'Enter') {
      const target = filteredOptions.value[highlightedIdx.value]
      if (target) selectOption(target)
    }
  } else if (e.key === 'Escape' && open.value) {
    e.preventDefault()
    closeMenu()
  }
}

function onGlobalPointerDown(e: MouseEvent): void {
  if (!open.value) return
  const target = e.target as Node | null
  if (
    target &&
    !triggerRef.value?.contains(target) &&
    !menuRef.value?.contains(target)
  ) {
    closeMenu()
  }
}

function onGlobalKeydown(e: KeyboardEvent): void {
  if (e.key === 'Escape' && open.value) {
    closeMenu()
  }
}

function onViewportChange(): void {
  if (open.value) updatePosition()
}

watch(open, (isOpen) => {
  if (isOpen) {
    window.addEventListener('mousedown', onGlobalPointerDown, true)
    window.addEventListener('keydown', onGlobalKeydown)
    window.addEventListener('resize', onViewportChange)
    window.addEventListener('scroll', onViewportChange, true)
  } else {
    window.removeEventListener('mousedown', onGlobalPointerDown, true)
    window.removeEventListener('keydown', onGlobalKeydown)
    window.removeEventListener('resize', onViewportChange)
    window.removeEventListener('scroll', onViewportChange, true)
  }
})

onBeforeUnmount(() => {
  window.removeEventListener('mousedown', onGlobalPointerDown, true)
  window.removeEventListener('keydown', onGlobalKeydown)
  window.removeEventListener('resize', onViewportChange)
  window.removeEventListener('scroll', onViewportChange, true)
})

const triggerClasses = computed(() => {
  if (props.variant === 'pill') {
    return 'h-9 px-3 rounded-corner-full bg-surface-container-high hover:bg-surface-container-highest text-label-large border border-transparent focus:border-primary'
  }
  if (props.variant === 'compact') {
    return 'h-8 px-2.5 rounded-corner-md bg-surface-container-high hover:bg-surface-container-highest text-label-medium border border-outline-variant/60 focus:border-primary'
  }
  return 'h-11 px-3.5 rounded-corner-md bg-surface-container-lowest hover:bg-surface-container-low text-body-medium border border-outline-variant focus:border-primary'
})
</script>

<template>
  <div class="flex flex-col gap-1.5 min-w-0">
    <span v-if="label" class="text-label-medium text-on-surface-variant px-1">
      {{ label }}
    </span>
    <button
      ref="triggerRef"
      type="button"
      role="combobox"
      :aria-expanded="open"
      :disabled="disabled"
      class="inline-flex items-center justify-between gap-2 w-full text-on-surface outline-none transition-colors cursor-pointer disabled:opacity-50 disabled:cursor-not-allowed"
      :class="[triggerClasses, open ? 'border-primary ring-2 ring-primary/15' : '']"
      @click="toggleMenu"
      @keydown="onTriggerKeydown"
    >
      <span class="flex items-center gap-2 min-w-0 flex-1">
        <img
          v-if="selectedOption?.iconSrc"
          :src="selectedOption.iconSrc"
          alt=""
          class="size-5 rounded-corner-xs shrink-0"
        />
        <span
          v-else-if="selectedOption?.colorSwatch"
          class="size-4 rounded-corner-full shrink-0 border border-outline-variant/50"
          :style="{ backgroundColor: selectedOption.colorSwatch }"
        />
        <span class="truncate" :class="selectedOption ? 'text-on-surface' : 'text-on-surface-variant'">
          {{ selectedOption?.label || placeholder || '—' }}
        </span>
      </span>
      <LuChevronDown
        class="size-4 shrink-0 text-on-surface-variant transition-transform duration-150"
        :class="open ? 'rotate-180 text-primary' : ''"
      />
    </button>

    <Teleport to="body">
      <div
        v-if="open"
        ref="menuRef"
        role="listbox"
        :style="menuStyle"
        class="z-90 flex flex-col rounded-corner-lg bg-surface-container-high border border-outline-variant/50 shadow-elevation-3 overflow-hidden"
      >
        <div v-if="searchable" class="p-2 border-b border-outline-variant/40">
          <div class="relative flex items-center">
            <LuSearch class="size-3.5 text-on-surface-variant absolute left-2.5 pointer-events-none" />
            <input
              ref="searchRef"
              v-model="query"
              type="text"
              :placeholder="searchPlaceholder"
              class="w-full h-8 pl-8 pr-2.5 rounded-corner-md bg-surface-container-lowest text-body-small text-on-surface outline-none border border-outline-variant/60 focus:border-primary"
              @keydown="onTriggerKeydown"
            />
          </div>
        </div>

        <div class="overflow-y-auto p-1.5 flex flex-col gap-0.5">
          <button
            v-for="(opt, idx) in filteredOptions"
            :key="opt.value"
            type="button"
            role="option"
            :aria-selected="opt.value === modelValue"
            class="flex items-center justify-between gap-2 w-full px-3 py-2 rounded-corner-md text-left transition-colors cursor-pointer"
            :class="
              opt.value === modelValue
                ? 'bg-secondary-container text-on-secondary-container font-medium'
                : idx === highlightedIdx
                  ? 'bg-on-surface/8 text-on-surface'
                  : 'text-on-surface hover:bg-on-surface/6'
            "
            @mouseenter="highlightedIdx = idx"
            @click="selectOption(opt)"
          >
            <img
              v-if="opt.iconSrc"
              :src="opt.iconSrc"
              alt=""
              class="size-6 rounded-corner-sm shrink-0 shadow-elevation-1"
            />
            <span
              v-else-if="opt.colorSwatch"
              class="size-4.5 rounded-corner-full shrink-0 border border-outline-variant/50"
              :style="{ backgroundColor: opt.colorSwatch }"
            />
            <div class="min-w-0 flex-1">
              <div
                class="text-body-medium truncate"
                :style="opt.previewFont ? { fontFamily: opt.previewFont } : undefined"
              >
                {{ opt.label }}
              </div>
              <div v-if="opt.description" class="text-label-small text-on-surface-variant truncate">
                {{ opt.description }}
              </div>
            </div>
            <div class="flex items-center gap-1.5 shrink-0">
              <span
                v-if="opt.badge !== undefined"
                class="px-1.5 py-0.5 rounded-corner-full bg-surface-container-highest text-label-small text-on-surface-variant"
              >
                {{ opt.badge }}
              </span>
              <LuCheck v-if="opt.value === modelValue" class="size-4 text-primary" />
            </div>
          </button>

          <div
            v-if="!filteredOptions.length"
            class="px-3 py-4 text-center text-body-small text-on-surface-variant"
          >
            无匹配选项
          </div>
        </div>
      </div>
    </Teleport>
  </div>
</template>
