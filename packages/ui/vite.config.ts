import { defineConfig } from 'vite';
import { devProxy } from './dev-proxy.js';

export default defineConfig({
  // Relative asset URLs so a static snapshot works from any host or subpath.
  base: './',
  build: {
    outDir: 'dist',
    emptyOutDir: true,
  },
  // Only for `vite dev`: the page is served live, its documents by `osq serve`.
  server: { proxy: devProxy(process.env.OSQ_DEV_SERVER) },
});
