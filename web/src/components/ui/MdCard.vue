<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: 'elevated' | 'filled' | 'outlined'
    padding?: 'none' | 'sm' | 'md' | 'lg'
    shape?: 'md' | 'lg' | 'lg-increased' | 'xl'
  }>(),
  {
    variant: 'filled',
    padding: 'md',
    shape: 'md',
  },
)
</script>

<template>
  <m3e-card :variant="variant" class="card-bridge" :class="[`pad-${padding}`, `shape-${shape}`]">
    <div slot="content" class="card-inner">
      <slot />
    </div>
  </m3e-card>
</template>

<style scoped>
.card-bridge {
  width: 100%;
  --m3e-card-padding: 0px;
}

.shape-md {
  --m3e-card-shape: var(--md-sys-shape-corner-medium);
}
.shape-lg {
  --m3e-card-shape: var(--md-sys-shape-corner-large);
}
.shape-lg-increased {
  --m3e-card-shape: var(--md-sys-shape-corner-large-increased);
}
.shape-xl {
  --m3e-card-shape: var(--md-sys-shape-corner-extra-large);
}

.card-inner {
  width: 100%;
  display: flex;
  flex-direction: column;
}

.pad-none .card-inner {
  padding: 0;
}
.pad-sm .card-inner {
  padding: 0.75rem;
}
.pad-md .card-inner {
  padding: 1rem;
}
.pad-lg .card-inner {
  padding: 1.5rem;
}
</style>
