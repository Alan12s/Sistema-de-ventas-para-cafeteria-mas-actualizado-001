import { defineConfig } from 'vite'
import vue from '@vitejs/plugin-vue'

// @ts-expect-error process is a nodejs global
const host = process.env.TAURI_DEV_HOST

export default defineConfig({
  plugins: [vue()],

  // ── Tauri ──────────────────────────────────────────────────
  clearScreen: false,   // Muestra errores de Rust en la consola
  server: {
    port:       1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? { protocol: 'ws', host, port: 1421 }
      : undefined,
    watch: {
      ignored: ['**/src-tauri/**'],
    },
  },

  // ── Build ───────────────────────────────────────────────────
  build: {
    // El servidor HTTP de Tauri sirve la carpeta dist/
    outDir:   'dist',
    // Usar rutas relativas para que funcione tanto en Tauri (file://)
    // como servido desde HTTP (:7878)
    assetsDir: 'assets',
  },

  // ── Base URL ────────────────────────────────────────────────
  // './' permite que la SPA funcione cuando se sirve desde
  // cualquier path, tanto en Tauri como en HTTP.
  base: './',
})
