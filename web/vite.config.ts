import { defineConfig } from 'vite'
import { createSharedAlias, createSharedPlugins, matchVendorChunk } from './vite.shared.ts'

export default defineConfig({
  plugins: createSharedPlugins(),
  resolve: {
    alias: createSharedAlias(import.meta.url),
  },
  build: {
    outDir: 'dist-server',
    emptyOutDir: true,
    chunkSizeWarningLimit: 600,
    rollupOptions: {
      output: {
        manualChunks(id) {
          return matchVendorChunk(id)
        },
      },
    },
  },
  server: {
    port: 5173,
    proxy: {
      '/api': { target: 'http://127.0.0.1:8092', changeOrigin: true },
      '/v1': { target: 'http://127.0.0.1:8092', changeOrigin: true },
      '/fever': { target: 'http://127.0.0.1:8092', changeOrigin: true },
      '/reader': { target: 'http://127.0.0.1:8092', changeOrigin: true },
    },
  },
})
