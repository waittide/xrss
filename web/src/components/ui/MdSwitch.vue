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

function onChange(event: Event): void {
  if (props.disabled) return
  const checked = Boolean((event.target as { checked?: boolean }).checked)
  emit('update:modelValue', checked)
}
</script>

<template>
  <label class="switch-row" :class="{ 'is-disabled': disabled }">
    <span v-if="label || description" class="switch-text">
      <span v-if="label" class="md-body-large switch-title">{{ label }}</span>
      <span v-if="description" class="md-body-small switch-desc">{{ description }}</span>
    </span>
    <m3e-switch
      icons="selected"
      :checked="modelValue"
      :disabled="disabled"
      @change="onChange"
    />
  </label>
</template>

<style scoped>
.switch-row {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: 1rem;
  padding-block: 0.25rem;
  user-select: none;
  cursor: pointer;
}

.switch-row.is-disabled {
  opacity: 0.5;
  cursor: not-allowed;
}

.switch-text {
  display: flex;
  flex-direction: column;
  min-width: 0;
}

.switch-title {
  color: var(--md-sys-color-on-surface);
}

.switch-desc {
  color: var(--md-sys-color-on-surface-variant);
}
</style>
