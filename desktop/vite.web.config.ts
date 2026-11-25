import fs from 'node:fs'
import path from 'node:path'
import { fileURLToPath } from 'node:url'
import { svelte } from '@sveltejs/vite-plugin-svelte'
import { defineConfig, type Plugin } from 'vite'

const here = path.dirname(fileURLToPath(import.meta.url))
const norm = (p: string) => p.replace(/\\/g, '/')

// The web build (Milestone 2). Separate from vite.config.ts: the desktop window must not be cross-origin
// isolated (COEP would block its photo:// pictures), but the web version needs it for SharedArrayBuffer,
// which the OPFS sync bridge (src/web/wasi-opfs.ts) runs on.
const isolated = {
  'Cross-Origin-Opener-Policy': 'same-origin',
  'Cross-Origin-Embedder-Policy': 'require-corp',
  'Cross-Origin-Resource-Policy': 'same-origin',
}

function findWasm(): string {
  const rel = path.resolve(here, 'web-wasm/target/wasm32-wasip1/release/tiffin_web_wasm.wasm')
  if (fs.existsSync(rel)) return rel
  const dbg = path.resolve(here, 'web-wasm/target/wasm32-wasip1/debug/tiffin_web_wasm.wasm')
  if (fs.existsSync(dbg)) return dbg
  throw new Error('tiffin_web_wasm.wasm not found; build desktop/web-wasm for wasm32-wasip1 first.')
}

function webTransportPlugin(): Plugin {
  const desktopTransport = norm(path.resolve(here, 'src/lib/transport.ts'))
  const webTransport = norm(path.resolve(here, 'src/web/transport.ts'))
  return {
    name: 'tiffin-web-transport',
    enforce: 'pre',
    async resolveId(source, importer, opts) {
      if (!importer || !source.includes('transport')) return null
      const resolved = await this.resolve(source, importer, { ...opts, skipSelf: true })
      if (resolved && norm(resolved.id.split('?')[0]) === desktopTransport) {
        return webTransport
      }
      return null
    },
    configureServer(server) {
      server.middlewares.use((req, res, next) => {
        const pathname = (req.url ?? '').split('?')[0]
        if (pathname !== '/tiffin.wasm') return next()
        if (req.method !== 'GET' && req.method !== 'HEAD') {
          res.statusCode = 405
          res.end()
          return
        }
        try {
          const file = findWasm()
          const stat = fs.statSync(file)
          res.setHeader('Content-Type', 'application/wasm')
          res.setHeader('Content-Length', String(stat.size))
          res.setHeader('Cross-Origin-Resource-Policy', 'same-origin')
          res.setHeader('Cache-Control', 'no-cache')
          if (req.method === 'HEAD') {
            res.end()
            return
          }
          const stream = fs.createReadStream(file)
          stream.on('error', (err) => {
            if (!res.headersSent) next(err)
            else res.destroy(err)
          })
          stream.pipe(res)
        } catch (e) {
          next(e)
        }
      })
    },
    generateBundle() {
      const file = findWasm()
      this.emitFile({ type: 'asset', fileName: 'tiffin.wasm', source: fs.readFileSync(file) })
    },
  }
}

export default defineConfig({
  plugins: [webTransportPlugin(), svelte()],
  clearScreen: false,
  build: { outDir: 'dist-web' },
  server: {
    port: 5174,
    strictPort: true,
    headers: isolated,
    // the test pages load recipe_box's wasm test binary straight from its build folder
    fs: { allow: ['.', '../app/target/wasm32-wasip1', 'web-wasm/target/wasm32-wasip1'] },
  },
  preview: { headers: isolated },
  worker: { format: 'es' },
})
