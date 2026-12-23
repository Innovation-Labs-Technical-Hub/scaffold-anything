import { expect, test } from 'vitest';
import { createApp } from './app.ts';

test('the service says that it is up', async () => {
  const response = await createApp().request('/health');
  expect(response.status).toBe(200);
  expect(await response.json()).toEqual({ status: 'ok' });
});
