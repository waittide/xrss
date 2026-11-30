<script setup lang="ts">
defineProps<{
  title: string
  description?: string
}>()
</script>

<template>
  <div class="flex flex-col items-center justify-center text-center py-14 px-6 gap-3">
    <div
      v-if="$slots.icon"
      class="size-14 rounded-corner-xl bg-surface-container-high text-primary flex items-center justify-center"
    >
      <slot name="icon" />
    </div>
    <h3 class="text-title-medium text-on-surface">{{ title }}</h3>
    <p v-if="description" class="text-body-medium text-on-surface-variant max-w-md">
      {{ description }}
    </p>
    <div v-if="$slots.action" class="pt-2">
      <slot name="action" />
    </div>
  </div>
</template>
