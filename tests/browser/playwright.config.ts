import { defineConfig, devices } from '@playwright/test';

// The pages are opened from file:// (the overview is a single offline file), so there is no web server.
export default defineConfig({
  testDir: '.',
  timeout: 60_000,
  expect: { timeout: 5_000 },
  forbidOnly: !!process.env.CI,
  retries: 0,
  reporter: process.env.CI ? [['list'], ['github']] : 'list',
  use: { ...devices['Desktop Chrome'], colorScheme: 'light' },
});
