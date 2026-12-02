<script setup lang="ts">
import { computed, nextTick, ref, watch } from 'vue'
import {
  PopoverContent,
  PopoverPortal,
  PopoverRoot,
  PopoverTrigger,
  SelectContent,
  SelectItem,
  SelectItemIndicator,
  SelectItemText,
  SelectPortal,
  SelectRoot,
  SelectTrigger,
  SelectValue,
  SelectViewport,
} from 'reka-ui'
import { LuCheck, LuChevronDown, LuSearch } from 'vue-icons-plus/lu'
import { cn } from '@/lib/utils'

export interface SelectOption {
  value: string
  label: string
  description?: string
  badge?: string | number
  previewFont?: string
  iconSrc?: string
  colorSwatch?: string
}

const EMPTY_SENTINEL = '__xrss_empty__'

const props = withDefaults(
  defineProps<{
    modelValue: string
    options: SelectOption[]
    label?: string
    placeholder?: string
    searchable?: boolean
    searchPlaceholder?: string
    disabled?: boolean
    class?: string
  }>(),
  {
    label: '',
    placeholder: '请选择...',
    searchable: false,
    searchPlaceholder: '搜索...',
    disabled: false,
    class: '',
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: string]
  change: [value: string]
}>()

const popoverOpen = ref(false)
const query = ref('')
const searchInputRef = ref<HTMLInputElement | null>(null)

const selectedOption = computed(
  () => props.options.find((o) => o.value === props.modelValue) ?? null,
)

const encodedValue = computed(() => (props.modelValue === '' ? EMPTY_SENTINEL : props.modelValue))

function encodeVal(v: string): string {
  return v === '' ? EMPTY_SENTINEL : v
}

function decodeVal(v: string): string {
  return v === EMPTY_SENTINEL ? '' : v
}

function onSelectUpdate(val: unknown): void {
  const raw = typeof val === 'string' ? decodeVal(val) : ''
  emit('update:modelValue', raw)
  emit('change', raw)
}

const filteredOptions = computed(() => {
  const q = query.value.trim().toLowerCase()
  if (!q) return props.options
  return props.options.filter(
    (o) =>
      o.label.toLowerCase().includes(q) ||
      (o.description && o.description.toLowerCase().includes(q)),
  )
})

function pickOption(opt: SelectOption): void {
  emit('update:modelValue', opt.value)
  emit('change', opt.value)
  popoverOpen.value = false
  query.value = ''
}

watch(popoverOpen, (isOpen) => {
  if (isOpen) {
    query.value = ''
    void nextTick(() => searchInputRef.value?.focus())
  }
})
</script>

<template>
  <div :class="cn('flex flex-col gap-1.5 min-w-0 w-full', props.class)">
    <span v-if="label" class="text-xs font-medium text-muted-foreground leading-none">
      {{ label }}
    </span>

    <!-- Standard reka-ui Select -->
    <SelectRoot
      v-if="!searchable"
      :model-value="encodedValue"
      :disabled="disabled"
      @update:model-value="onSelectUpdate"
    >
      <SelectTrigger
        class="flex h-9 w-full items-center justify-between gap-2 rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs transition-colors hover:bg-accent/50 focus:outline-none focus:ring-2 focus:ring-ring disabled:cursor-not-allowed disabled:opacity-50 cursor-pointer"
      >
        <div class="flex items-center gap-2 min-w-0 flex-1 truncate">
          <img
            v-if="selectedOption?.iconSrc"
            :src="selectedOption.iconSrc"
            alt=""
            class="size-4 rounded-xs shrink-0"
          />
          <span
            v-else-if="selectedOption?.colorSwatch"
            class="size-3.5 rounded-full border border-border shrink-0"
            :style="{ backgroundColor: selectedOption.colorSwatch }"
          />
          <SelectValue
            :placeholder="placeholder"
            class="truncate"
            :style="selectedOption?.previewFont ? { fontFamily: selectedOption.previewFont } : undefined"
          />
        </div>
        <LuChevronDown class="size-4 text-muted-foreground shrink-0 opacity-70" />
      </SelectTrigger>

      <SelectPortal>
        <SelectContent
          position="popper"
          :side-offset="4"
          class="z-[120] max-h-72 min-w-[var(--reka-select-trigger-width)] max-w-[calc(100vw-2rem)] overflow-hidden rounded-md border border-border bg-popover text-popover-foreground shadow-md"
        >
          <SelectViewport class="p-1">
            <SelectItem
              v-for="opt in options"
              :key="opt.value"
              :value="encodeVal(opt.value)"
              class="relative flex w-full cursor-pointer select-none items-center gap-2 rounded-sm py-1.5 pl-2.5 pr-8 text-sm outline-none data-[highlighted]:bg-accent data-[highlighted]:text-accent-foreground data-[disabled]:pointer-events-none data-[disabled]:opacity-50"
            >
              <img
                v-if="opt.iconSrc"
                :src="opt.iconSrc"
                alt=""
                class="size-4 rounded-xs shrink-0"
              />
              <span
                v-else-if="opt.colorSwatch"
                class="size-3.5 rounded-full border border-border shrink-0"
                :style="{ backgroundColor: opt.colorSwatch }"
              />
              <SelectItemText>
                <span
                  class="truncate"
                  :style="opt.previewFont ? { fontFamily: opt.previewFont } : undefined"
                >
                  {{ opt.label }}
                </span>
              </SelectItemText>
              <span class="absolute right-2 flex size-4 items-center justify-center">
                <SelectItemIndicator>
                  <LuCheck class="size-3.5 text-primary" />
                </SelectItemIndicator>
              </span>
            </SelectItem>
          </SelectViewport>
        </SelectContent>
      </SelectPortal>
    </SelectRoot>

    <!-- Searchable Combobox-style Select (e.g., 100+ system fonts with live preview) -->
    <PopoverRoot v-else v-model:open="popoverOpen">
      <PopoverTrigger as-child>
        <button
          type="button"
          role="combobox"
          :aria-expanded="popoverOpen"
          :disabled="disabled"
          class="flex h-9 w-full items-center justify-between gap-2 rounded-md border border-input bg-background px-3 py-1 text-sm shadow-xs transition-colors hover:bg-accent/50 focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:cursor-not-allowed disabled:opacity-50 cursor-pointer"
        >
          <span class="flex items-center gap-2 min-w-0 flex-1 truncate text-left">
            <img
              v-if="selectedOption?.iconSrc"
              :src="selectedOption.iconSrc"
              alt=""
              class="size-4 rounded-xs shrink-0"
            />
            <span
              v-else-if="selectedOption?.colorSwatch"
              class="size-3.5 rounded-full border border-border shrink-0"
              :style="{ backgroundColor: selectedOption.colorSwatch }"
            />
            <span
              class="truncate"
              :style="selectedOption?.previewFont ? { fontFamily: selectedOption.previewFont } : undefined"
            >
              {{ selectedOption?.label || placeholder }}
            </span>
          </span>
          <LuChevronDown class="size-4 text-muted-foreground shrink-0 opacity-70" />
        </button>
      </PopoverTrigger>

      <PopoverPortal>
        <PopoverContent
          align="start"
          :side-offset="4"
          class="z-[120] w-[var(--reka-popover-trigger-width)] min-w-56 max-w-[calc(100vw-2rem)] rounded-md border border-border bg-popover text-popover-foreground shadow-md overflow-hidden"
        >
          <div class="flex items-center gap-2 border-b border-border px-2.5 h-9">
            <LuSearch class="size-3.5 text-muted-foreground shrink-0" />
            <input
              ref="searchInputRef"
              v-model="query"
              type="text"
              :placeholder="searchPlaceholder"
              class="flex-1 min-w-0 bg-transparent text-sm outline-none placeholder:text-muted-foreground"
            />
          </div>
          <div class="max-h-64 overflow-y-auto p-1 flex flex-col gap-0.5">
            <div
              v-if="!filteredOptions.length"
              class="py-6 text-center text-xs text-muted-foreground"
            >
              无匹配项
            </div>
            <button
              v-for="opt in filteredOptions"
              :key="opt.value"
              type="button"
              class="flex w-full items-center justify-between gap-2 rounded-sm px-2.5 py-1.5 text-left text-sm transition-colors hover:bg-accent hover:text-accent-foreground cursor-pointer"
              :class="opt.value === modelValue && 'bg-accent text-accent-foreground font-medium'"
              @click="pickOption(opt)"
            >
              <span class="flex flex-col min-w-0 flex-1">
                <span
                  class="truncate"
                  :style="opt.previewFont ? { fontFamily: opt.previewFont } : undefined"
                >
                  {{ opt.label }}
                </span>
                <span v-if="opt.description" class="text-xs text-muted-foreground truncate">
                  {{ opt.description }}
                </span>
              </span>
              <LuCheck v-if="opt.value === modelValue" class="size-3.5 text-primary shrink-0" />
            </button>
          </div>
        </PopoverContent>
      </PopoverPortal>
    </PopoverRoot>
  </div>
</template>
