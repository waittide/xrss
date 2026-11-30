<script setup lang="ts">
import { useThemeStore } from '@/stores/theme'
import { MdConfirmHost, MdSnackbarHost } from '@/components/ui'

useThemeStore()
</script>

<template>
  <RouterView />
  <MdSnackbarHost />
  <MdConfirmHost />
</template>
