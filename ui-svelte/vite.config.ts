import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';

// HyprlandCypher UI build: static bundle served by the Rust daemon from `ui/`.
export default defineConfig({
  plugins: [svelte()],
  base: './',
  build: {
    outDir: 'dist',
    emptyOutDir: true,
    target: 'es2022',
    sourcemap: false,
    cssMinify: true,
    assetsInlineLimit: 0,
  },
  server: {
    host: '127.0.0.1',
    port: 5173,
    strictPort: true,
    fs: { allow: ['..'] },
  },
  preview: {
    host: '127.0.0.1',
    port: 4173,
  },
});
