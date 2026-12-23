import { defineConfig } from 'vitest/config';

// The tests are of this app: vite.config.ts is about the code of the web app.
export default defineConfig({ test: { include: ['src/**/*.test.ts', '*.test.ts'] } });
