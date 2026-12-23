import { readConfig } from './config.ts';
import { smtpMailer } from './identity/smtp-mailer.ts';
import { aboutError, consoleLog as log } from './log.ts';
import { createService } from './service.ts';

try {
  const config = readConfig(process.env);
  const service = await createService({ config, mailer: smtpMailer(config), log });
  const server = Bun.serve({
    hostname: config.HOST,
    port: config.PORT,
    fetch: (request, socket) => service.fetch(request, socket.requestIP(request)?.address),
  });
  log('info', 'listening', { url: server.url.href });

  const stop = async () => {
    log('info', 'stopping');
    // Lets the requests that are being answered finish.
    await server.stop();
    await service.close();
    process.exit(0);
  };
  process.once('SIGTERM', stop);
  process.once('SIGINT', stop);
} catch (error) {
  log('error', 'not started', { error: aboutError(error).error });
  process.exit(1);
}
