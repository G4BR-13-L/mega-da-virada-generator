import { defineConfig } from 'astro/config';
import react from '@astrojs/react';
import tailwindcss from '@tailwindcss/vite';

export default defineConfig({
  output: 'static',
  site: process.env.ASTRO_SITE || 'https://example.github.io',
  base: process.env.ASTRO_BASE || '/',
  integrations: [react()],
  vite: {
    plugins: [tailwindcss()],
    optimizeDeps: {
      exclude: ['loteria-wasm'],
    },
  },
});
