<script setup lang="ts">
defineProps<{
  pullDistance: number
  progress: number
  ready: boolean
  refreshing: boolean
}>()
</script>

<template>
  <div class="pull-indicator-wrap" aria-live="polite">
    <div
      v-if="refreshing || pullDistance > 6"
      class="pull-pill"
      :style="{
        transform: refreshing
          ? 'translateY(12px) scale(1)'
          : `translateY(${Math.max(4, pullDistance - 24)}px) scale(${0.75 + progress * 0.25})`,
        opacity: refreshing ? 1 : Math.min(1, progress * 1.25),
      }"
    >
      <m3e-loading-indicator
        variant="uncontained"
        class="pull-spinner"
        :pull-progress="refreshing ? null : Math.min(1, progress)"
      />
      <span class="md-label-medium pull-label">
        {{ refreshing ? '正在刷新' : ready ? '松开刷新' : '下拉刷新' }}
      </span>
    </div>
  </div>
</template>

<style scoped>
.pull-indicator-wrap {
  pointer-events: none;
  position: absolute;
  inset-inline: 0;
  top: 0;
  z-index: 20;
  display: flex;
  justify-content: center;
  overflow: visible;
}

.pull-pill {
  display: inline-flex;
  align-items: center;
  gap: 0.5rem;
  height: 2.5rem;
  padding: 0 0.875rem 0 0.5rem;
  border-radius: var(--md-sys-shape-corner-full);
  background: var(--md-sys-color-surface-container-high);
  color: var(--md-sys-color-primary);
  box-shadow: var(--md-sys-elevation-2);
  border: 1px solid color-mix(in srgb, var(--md-sys-color-outline-variant) 30%, transparent);
  transition: transform 150ms var(--md-sys-motion-easing-standard);
}

.pull-spinner {
  --m3e-loading-indicator-size: 1.5rem;
}

.pull-label {
  font-weight: 500;
}
</style>
