import { defineConfig } from 'vitest/config'
import { svelte } from '@sveltejs/vite-plugin-svelte'

// https://vite.dev/config/
export default defineConfig({
  plugins: [svelte()],
  base: './', // Ensure relative paths for assets
  build: {
    rollupOptions: {
      input: {
        main: 'index.html',
        notification: 'notification.html'
      }
    }
  },
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/setupTests.ts'],
    testTimeout: 60000
  },
  resolve: {
    conditions: process.env.VITEST ? ['browser'] : undefined
  }
})
