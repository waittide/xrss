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
  return props.count > props.max ? `${props.max}+` : String(props.count)
})

const visible = computed(() => props.dot || props.count > 0)
</script>

<template>
  <m3e-badge
    v-if="visible"
    :size="dot ? 'small' : 'large'"
    :class="{ 'is-primary': tone === 'primary' }"
  >
    {{ displayText }}
  </m3e-badge>
</template>

<style scoped>
.is-primary {
  --m3e-badge-container-color: var(--md-sys-color-primary);
  --m3e-badge-text-color: var(--md-sys-color-on-primary);
}
</style>
