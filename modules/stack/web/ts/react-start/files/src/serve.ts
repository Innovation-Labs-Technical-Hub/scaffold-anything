// The process that serves the built app: files as they are, and everything
// else through the server entry.

import { z } from 'zod';

interface Entry {
  fetch(request: Request, options: { context: { address?: string | undefined } }): Promise<Response>;
}

const Settings = z.object({
  HOST: z.string().default('127.0.0.1'),
  PORT: z.coerce.number().int().min(1).max(65_535).default(3000),
  /**
   * The header in which the proxy in front of this server puts the address of the
   * client. Only for a server that nobody reaches around that proxy, and only a
   * header the proxy always sets itself: otherwise a client names its own address.
   */
  CLIENT_IP_HEADER: z.string().optional(),
});

const settings = Settings.parse(process.env);
const directory = `${import.meta.dir}/client`;
// biome-ignore lint/plugin: the build makes this file, so nothing can name it before
const entry: Entry = (await import(`${import.meta.dir}/server/server.js`)).default;

// Listed once, so that no address can lead to another file.
const files = new Map<string, string>();
for await (const file of new Bun.Glob('**/*').scan(directory)) files.set(`/${file}`, `${directory}/${file}`);

const server = Bun.serve({
  hostname: settings.HOST,
  port: settings.PORT,
  fetch(request, socket) {
    const { pathname } = new URL(request.url);
    const file = files.get(pathname);
    if (file && (request.method === 'GET' || request.method === 'HEAD')) {
      // The name of a built asset changes with its content.
      const lasting = pathname.startsWith('/assets/');
      return new Response(Bun.file(file), {
        headers: {
          'cache-control': lasting ? 'public, max-age=31536000, immutable' : 'public, max-age=3600',
          'x-content-type-options': 'nosniff',
        },
      });
    }
    const address = settings.CLIENT_IP_HEADER
      ? request.headers.get(settings.CLIENT_IP_HEADER)
      : socket.requestIP(request)?.address;
    return entry.fetch(request, { context: { address: address ?? undefined } });
  },
});
console.info(JSON.stringify({ level: 'info', event: 'listening', url: server.url.href }));

const stop = async () => {
  await server.stop();
  process.exit(0);
};
process.once('SIGTERM', stop);
process.once('SIGINT', stop);
