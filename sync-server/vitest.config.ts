import { cloudflareTest } from '@cloudflare/vitest-plugin';
import { defineConfig } from 'vitest/config';

export default defineConfig({
  plugins: [cloudflareTest({ wrangler: { configPath: './wrangler.json' }, miniflare: { bindings: { RESEND_API_KEY: 'test-key' } } })],
});
