<script setup lang="ts">
import { useThemeStore } from '@/stores/theme'
import { MdSnackbarHost } from '@/components/ui'

useThemeStore()
</script>

<template>
  <RouterView />
  <MdSnackbarHost />
</template>
