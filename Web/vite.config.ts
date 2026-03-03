import { defineConfig } from 'vite'
import { svelte } from '@sveltejs/vite-plugin-svelte'

// https://vite.dev/config/
export default defineConfig({
  plugins: [svelte()],
  base: './', // Ensure relative paths for assets
  test: {
    environment: 'jsdom',
    setupFiles: ['./src/setupTests.ts'],
    testTimeout: 60000
  },
  resolve: {
    conditions: process.env.VITEST ? ['browser'] : undefined
  }
})
