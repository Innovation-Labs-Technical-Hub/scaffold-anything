import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import type { AddressInfo } from 'node:net';
import { createServer } from 'node:net';
import { afterAll, beforeAll, expect, test, vi } from 'vitest';
import { PASSWORD, startTestService, WEB } from './testing.ts';
import worker from './worker.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

/** A mail server that takes everything, and tells what it got. */
async function mailServer() {
  const received: string[] = [];
  const server = createServer((socket) => {
    socket.write('220 ready\r\n');
    let text = '';
    socket.on('data', (data) => {
      text += data;
      received.push(String(data));
      if (/^DATA\r\n$/m.test(String(data))) socket.write('354 go on\r\n');
      else if (text.endsWith('QUIT\r\n')) socket.end('221 bye\r\n');
      else if (!/^DATA\r\n/m.test(text) || text.endsWith('\r\n.\r\n')) socket.write('250 ok\r\n');
    });
  });
  server.listen(0, '127.0.0.1');
  await once(server, 'listening');
  return { received, server, url: `smtp://127.0.0.1:${(server.address() as AddressInfo).port}` };
}

const bindings = (smtp: string) => ({
  HYPERDRIVE: { connectionString: testing.urls.service },
  AUTH_SECRET: randomUUID(),
  WEB_ORIGIN: WEB,
  SMTP_URL: smtp,
  MAIL_FROM: 'sample@example.com',
  CLIENT_IP_HEADER: 'x-client-address',
});

test('a mail is sent although the request has ended', async () => {
  const { received, server, url } = await mailServer();
  const later: Promise<unknown>[] = [];
  const email = `${randomUUID()}@example.com`;
  const request = new Request(`${WEB}/api/auth/sign-up/email`, {
    method: 'POST',
    headers: { origin: WEB, 'content-type': 'application/json', 'x-client-address': '198.51.100.7' },
    body: JSON.stringify({ name: 'Ann', email, password: PASSWORD }),
  });
  const answer = await worker.fetch(request, bindings(url), { waitUntil: (task) => void later.push(task) });
  expect(answer.status).toBe(200);
  await Promise.all(later);
  server.close();
  await once(server, 'close');
  expect(received.join('')).toContain(`To: ${email}`);
});

test('without its secret the Worker serves nobody', async () => {
  const said = vi.spyOn(console, 'error').mockImplementation(() => undefined);
  const incomplete = { ...bindings('smtp://127.0.0.1:1'), AUTH_SECRET: undefined };
  const waitUntil = () => undefined;
  const answer = await worker.fetch(new Request(`${WEB}/health`), incomplete, { waitUntil });
  expect(answer.status).toBe(503);
  expect(said.mock.calls.join()).toContain('AUTH_SECRET: is missing');
});
