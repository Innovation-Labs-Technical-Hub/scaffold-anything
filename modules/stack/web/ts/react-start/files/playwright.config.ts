import { defineConfig, devices } from '@playwright/test';

const address = 'http://localhost:3000';

export default defineConfig({
  testDir: 'e2e',
  testMatch: '**/*.e2e.ts',
  outputDir: 'dist/e2e',
  forbidOnly: Boolean(process.env.CI),
  reporter: 'list',
  // Mails take their time.
  timeout: 90_000,
  // One at a time: the service counts attempts by address, which all tests share,
  // and a test starts by deleting the counts.
  workers: 1,
  use: { baseURL: address, trace: 'retain-on-failure' },
  projects: [
    { name: 'desktop', use: devices['Desktop Chrome'] },
    { name: 'phone', use: devices['Pixel 7'] },
  ],
  // Starts everything, unless it runs already: in development or in containers.
  webServer: {
    command: 'bun run dev',
    cwd: '../..',
    url: `${address}/api/auth/get-session`,
    reuseExistingServer: true,
    timeout: 120_000,
    // Asks, instead of killing at once: only then can Turborepo end the servers
    // it started, which would keep running and keep their ports.
    gracefulShutdown: { signal: 'SIGTERM', timeout: 10_000 },
  },
});
