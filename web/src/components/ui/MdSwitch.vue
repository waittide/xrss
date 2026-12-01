<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    modelValue: boolean
    label?: string
    description?: string
    disabled?: boolean
  }>(),
  {
    disabled: false,
  },
)

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
}>()

function toggle(): void {
  if (props.disabled) return
  emit('update:modelValue', !props.modelValue)
}
</script>

<template>
  <div
    class="flex items-center justify-between gap-4 py-1 select-none"
    :class="disabled ? 'opacity-50' : 'cursor-pointer'"
    @click="toggle"
  >
    <div v-if="label || description" class="flex flex-col">
      <span v-if="label" class="text-body-large text-on-surface">{{ label }}</span>
      <span v-if="description" class="text-body-small text-on-surface-variant">{{ description }}</span>
    </div>
    <button
      type="button"
      role="switch"
      :aria-checked="modelValue"
      :disabled="disabled"
      class="relative inline-flex h-8 w-13 shrink-0 items-center rounded-corner-full border-2 transition-colors duration-150 cursor-pointer focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-primary"
      :class="
        modelValue
          ? 'bg-primary border-primary'
          : 'bg-surface-container-highest border-outline'
      "
      @click.stop="toggle"
    >
      <span
        class="inline-block rounded-corner-full transition-all duration-150"
        :class="
          modelValue
            ? 'size-6 translate-x-5.5 bg-on-primary'
            : 'size-4 translate-x-1 bg-outline'
        "
      />
    </button>
  </div>
</template>
