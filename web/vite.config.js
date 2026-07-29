import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

export default defineConfig({
  plugins: [svelte()],
  server: {
    // Tailscale 等での外部アクセス用に LAN バインドする
    host: true,
    fs: {
      // リポジトリ直下の pkg/（wasm-pack 出力）を読み込めるようにする
      allow: ['..'],
    },
  },
});
