import { OpenAPIHono } from '@hono/zod-openapi';

/** The HTTP side of the service. It gets everything it needs as arguments. */
export function createApp() {
  const app = new OpenAPIHono();
  app.get('/health', (c) => c.json({ status: 'ok' }));
  return app;
}
