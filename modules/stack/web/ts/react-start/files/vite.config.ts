import tailwindcss from '@tailwindcss/vite';
import { tanstackStart } from '@tanstack/react-start/plugin/vite';
import react from '@vitejs/plugin-react';
import { defineConfig } from 'vite';

export default defineConfig(({ command }) => ({
  server: { port: 3000, strictPort: true },
  // React and Astryx are part of every page, and larger than the usual warning allows.
  build: { chunkSizeWarningLimit: 1500 },
  // The built server holds everything it needs, so that nothing is installed where it runs.
  environments: { ssr: { resolve: { noExternal: command === 'build' ? true : [] } } },
  // The plugin of React has to come after the one of Start.
  plugins: [tailwindcss(), tanstackStart(), react()],
}));
