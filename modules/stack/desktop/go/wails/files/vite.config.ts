import tailwindcss from '@tailwindcss/vite';
import { tanstackStart } from '@tanstack/react-start/plugin/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

// The screens of the web app as files, without its server.
export default defineConfig({
  root: '../web',
  build: { outDir: '../desktop/dist/pages', emptyOutDir: true, chunkSizeWarningLimit: 1500 },
  // A server makes the first page, once and here. It has to hold its packages,
  // because it does not run where they are installed.
  environments: { ssr: { resolve: { noExternal: true } } },
  plugins: [
    tailwindcss(),
    // The path starts at apps/web/src. With a wrong one, Start would take its own
    // start without a word: main_test.go looks for ours.
    tanstackStart({ spa: { enabled: true }, client: { entry: '../../desktop/src/client.tsx' } }),
    react(),
  ],
});
