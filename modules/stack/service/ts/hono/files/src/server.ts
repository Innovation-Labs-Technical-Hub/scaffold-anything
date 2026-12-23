import { createApp } from './app.ts';
import { readConfig } from './config.ts';

const config = readConfig(process.env);
const server = Bun.serve({ hostname: config.HOST, port: config.PORT, fetch: createApp().fetch });
console.info(`sample-service listens on ${server.url}`);
