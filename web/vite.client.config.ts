import { fileURLToPath, URL } from 'node:url'
import { defineConfig } from 'vite'
import { createSharedAlias, createSharedPlugins, matchVendorChunk } from './vite.shared.ts'

export default defineConfig({
  plugins: createSharedPlugins(),
  resolve: {
    alias: createSharedAlias(import.meta.url),
  },
  build: {
    outDir: 'dist-client',
    emptyOutDir: true,
    chunkSizeWarningLimit: 600,
    rollupOptions: {
      input: fileURLToPath(new URL('./client.html', import.meta.url)),
      output: {
        manualChunks(id) {
          return matchVendorChunk(id)
        },
      },
    },
  },
  server: {
    port: 5174,
    proxy: {
      '/_app': { target: 'http://127.0.0.1:8093', changeOrigin: true },
    },
  },
})
