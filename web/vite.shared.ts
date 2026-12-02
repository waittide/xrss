import { fileURLToPath, URL } from 'node:url'
import tailwindcss from '@tailwindcss/vite'
import vue from '@vitejs/plugin-vue'
import type { PluginOption } from 'vite'

export function createSharedPlugins(): PluginOption[] {
  return [
    vue({
      template: {
        compilerOptions: {
          isCustomElement: (tag) => tag.startsWith('m3e-'),
        },
      },
    }),
    tailwindcss(),
  ]
}

export function createSharedAlias(metaUrl: string): Record<string, string> {
  return {
    '@': fileURLToPath(new URL('./src', metaUrl)),
  }
}

export function matchVendorChunk(id: string): string | undefined {
  if (!id.includes('node_modules')) return undefined
  if (
    id.includes('/node_modules/vue/') ||
    id.includes('/node_modules/@vue/') ||
    id.includes('/node_modules/vue-router/') ||
    id.includes('/node_modules/pinia/') ||
    id.includes('/node_modules/vue-i18n/') ||
    id.includes('/node_modules/@intlify/')
  ) {
    return 'vue-vendor'
  }
  if (
    id.includes('/node_modules/reka-ui/') ||
    id.includes('/node_modules/@floating-ui/') ||
    id.includes('/node_modules/@vueuse/') ||
    id.includes('/node_modules/class-variance-authority/') ||
    id.includes('/node_modules/tailwind-merge/') ||
    id.includes('/node_modules/clsx/')
  ) {
    return 'ui-vendor'
  }
  if (
    id.includes('/node_modules/lit/') ||
    id.includes('/node_modules/@lit/') ||
    id.includes('/node_modules/lit-html/') ||
    id.includes('/node_modules/lit-element/') ||
    id.includes('/node_modules/@m3e/web/dist/core')
  ) {
    return 'm3e-core'
  }
  if (id.includes('/node_modules/@m3e/')) {
    return 'm3e-vendor'
  }
  return undefined
}
