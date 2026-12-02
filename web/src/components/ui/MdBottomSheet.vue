<script setup lang="ts">
const props = withDefaults(
  defineProps<{
    open: boolean
    title?: string
    subtitle?: string
    maxWidthClass?: string
  }>(),
  {
    title: '',
    subtitle: '',
    maxWidthClass: '',
  },
)

const emit = defineEmits<{
  close: []
}>()

function onClosed(): void {
  if (props.open) {
    emit('close')
  }
}
</script>

<template>
  <m3e-bottom-sheet
    class="xrss-sheet"
    modal
    handle
    hideable
    :open="open"
    @closed="onClosed"
  >
    <div v-if="title || $slots.header" slot="header" class="sheet-header">
      <slot name="header">
        <div class="sheet-title-wrap">
          <h2 class="md-title-large sheet-title">{{ title }}</h2>
          <p v-if="subtitle" class="md-body-small sheet-subtitle">{{ subtitle }}</p>
        </div>
      </slot>
    </div>
    <div class="sheet-body">
      <slot />
    </div>
  </m3e-bottom-sheet>
</template>

<style scoped>
.xrss-sheet {
  --m3e-bottom-sheet-padding-inline: 1.25rem;
  --m3e-bottom-sheet-padding-block: 0.75rem;
}

.sheet-header {
  display: flex;
  align-items: flex-start;
  justify-content: space-between;
  gap: 0.75rem;
  width: 100%;
}

.sheet-title-wrap {
  min-width: 0;
  flex: 1;
}

.sheet-title {
  color: var(--md-sys-color-on-surface);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.sheet-subtitle {
  color: var(--md-sys-color-on-surface-variant);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  margin-top: 0.125rem;
}

.sheet-body {
  padding-bottom: max(1rem, var(--safe-area-bottom));
}
</style>
