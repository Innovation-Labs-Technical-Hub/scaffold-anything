import tailwindcss from '@tailwindcss/vite';
import { tanstackStart } from '@tanstack/react-start/plugin/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig(({ command }) => ({
  server: { port: 3000, strictPort: true },
  // React and Astryx are part of every page, and larger than the usual warning allows.
  build: { chunkSizeWarningLimit: 1500 },
  environments: {
    ssr: {
      // The built server holds everything it needs, so that nothing is installed where it runs.
      resolve: { noExternal: command === 'build' ? true : [] },
      // One build for both places it can run: src/serve.ts and src/worker.ts.
      build: { rollupOptions: { input: { server: 'src/server.ts', worker: 'src/worker.ts' } } },
    },
  },
  // The plugin of React has to come after the one of Start.
  plugins: [tailwindcss(), tanstackStart(), react()],
}));
