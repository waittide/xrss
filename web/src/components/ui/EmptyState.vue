<script setup lang="ts">
defineProps<{
  title: string
  description?: string
}>()
</script>

<template>
  <div class="flex flex-col items-center justify-center gap-2.5 px-6 py-14 text-center">
    <div
      v-if="$slots.icon"
      class="mb-1 flex size-12 items-center justify-center rounded-xl border border-border bg-muted/60 text-muted-foreground"
    >
      <slot name="icon" />
    </div>
    <h3 class="text-sm font-semibold text-foreground">{{ title }}</h3>
    <p v-if="description" class="max-w-xs text-xs leading-relaxed text-muted-foreground">
      {{ description }}
    </p>
    <div v-if="$slots.action || $slots.default" class="mt-2 flex flex-wrap items-center justify-center gap-2">
      <slot name="action" />
      <slot />
    </div>
  </div>
</template>
