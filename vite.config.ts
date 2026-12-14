import { defineConfig } from 'vite'
import { resolve } from 'path'
import vue from '@vitejs/plugin-vue'

const host = process.env.TAURI_DEV_HOST
const enableBreakGuard = process.env.VITE_ENABLE_BREAK_GUARD !== 'false'

export default defineConfig({
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: 'ws',
          host,
          port: 1421,
        }
      : undefined,
  },
  envPrefix: ['VITE_', 'TAURI_'],
  build: {
    target: process.env.TAURI_ENV_PLATFORM === 'windows' ? 'chrome105' : 'safari13',
    minify: !process.env.TAURI_ENV_DEBUG ? 'esbuild' : false,
    sourcemap: !!process.env.TAURI_ENV_DEBUG,
    rollupOptions: {
      input: {
        main: resolve(__dirname, 'index.html'),
        caller: resolve(__dirname, 'caller.html'),
        hud: resolve(__dirname, 'hud.html'),
        ...(enableBreakGuard
          ? { break_alert: resolve(__dirname, 'break-alert.html') }
          : {}),
      },
    },
  },
  plugins: [vue()],
})