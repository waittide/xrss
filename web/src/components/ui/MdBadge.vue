<script setup lang="ts">
import { computed } from 'vue'

const props = withDefaults(
  defineProps<{
    count?: number
    max?: number
    dot?: boolean
    tone?: 'error' | 'primary'
  }>(),
  {
    count: 0,
    max: 99,
    dot: false,
    tone: 'error',
  },
)

const displayText = computed(() => {
  if (props.dot) return ''
  return props.count > props.max ? props.max + '+' : String(props.count)
})

const visible = computed(() => props.dot || props.count > 0)

const toneClass = computed(() =>
  props.tone === 'primary' ? 'bg-primary text-on-primary' : 'bg-error text-on-error',
)
</script>

<template>
  <span
    v-if="visible"
    class="inline-flex items-center justify-center rounded-corner-full font-medium shrink-0"
    :class="[
      toneClass,
      dot ? 'size-1.5' : 'min-w-4 h-4 px-1 text-label-small leading-none',
    ]"
  >
    {{ displayText }}
  </span>
</template>
