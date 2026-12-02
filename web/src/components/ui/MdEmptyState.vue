<script setup lang="ts">
defineProps<{
  title: string
  description?: string
}>()
</script>

<template>
  <div class="empty-state">
    <div v-if="$slots.icon" class="empty-icon">
      <slot name="icon" />
    </div>
    <h3 class="empty-title md-title-medium">{{ title }}</h3>
    <p v-if="description" class="empty-desc md-body-medium">
      {{ description }}
    </p>
    <div v-if="$slots.action" class="empty-action">
      <slot name="action" />
    </div>
  </div>
</template>

<style scoped>
.empty-state {
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: 3.5rem 1.5rem;
  gap: 0.75rem;
}

.empty-icon {
  width: 3.5rem;
  height: 3.5rem;
  border-radius: var(--md-sys-shape-corner-extra-large);
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-primary);
  display: flex;
  align-items: center;
  justify-content: center;
}

.empty-title {
  color: var(--md-sys-color-on-surface);
}

.empty-desc {
  color: var(--md-sys-color-on-surface-variant);
  max-width: 28rem;
}

.empty-action {
  padding-top: 0.5rem;
}
</style>
