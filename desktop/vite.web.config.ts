import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig } from 'vite'

// The web build (Milestone 2). Separate from vite.config.ts: the desktop window must not be cross-origin
// isolated (COEP would block its photo:// pictures), but the web version needs it for SharedArrayBuffer,
// which the OPFS sync bridge (src/web/wasi-opfs.ts) runs on.
const isolated = {
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'require-corp',
  'Cross-Origin-Resource-Policy': 'same-origin',
}

export default defineConfig({
  plugins: [svelte()],
  clearScreen: false,
  server: {
    port: 5174,
    strictPort: true,
    headers: isolated,
    // the test pages load recipe_box's wasm test binary straight from its build folder
    fs: { allow: ['.', '../app/target/wasm32-wasip1'] },
  },
  preview: { headers: isolated },
  worker: { format: 'es' },
})
