import { randomUUID } from 'node:crypto';
import { once } from 'node:events';
import type { AddressInfo } from 'node:net';
import { createServer } from 'node:net';
import { afterAll, beforeAll, expect, test, vi } from 'vitest';
import { PASSWORD, startTestService, WEB } from './testing.ts';
import worker, { fromWebApp } from './worker.ts';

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
  // As a project from before the two entrances has it. It changes nothing.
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

/** Signs in with wrong passwords, five times in a row, and returns what each led to. */
async function wrongPasswords(
  entrance: typeof worker,
  headersOf: (attempt: number) => Record<string, string>,
) {
  const statuses: number[] = [];
  for (let attempt = 0; attempt < 5; attempt++) {
    const request = new Request(`${WEB}/api/auth/sign-in/email`, {
      method: 'POST',
      headers: { origin: WEB, 'content-type': 'application/json', ...headersOf(attempt) },
      body: JSON.stringify({ email: `${randomUUID()}@example.com`, password: PASSWORD }),
    });
    const waitUntil = () => undefined;
    const answer = await entrance.fetch(request, bindings('smtp://127.0.0.1:1'), { waitUntil });
    statuses.push(answer.status);
  }
  return statuses;
}

test('from outside, attempts count by the address Cloudflare gives, not by one a client names', async () => {
  const from = (address: string) => (attempt: number) => ({
    'cf-connecting-ip': address,
    'x-client-address': `203.0.113.${attempt}`,
  });
  expect(await wrongPasswords(worker, from('198.51.100.20'))).toEqual([401, 401, 401, 429, 429]);
  expect((await wrongPasswords(worker, from('198.51.100.21')))[0]).toBe(401);
});

test('from the web app, attempts count by the address it gives', async () => {
  const from = (address: string) => () => ({ 'x-client-address': address });
  expect(await wrongPasswords(fromWebApp, from('198.51.100.22'))).toEqual([401, 401, 401, 429, 429]);
  expect((await wrongPasswords(fromWebApp, from('198.51.100.23')))[0]).toBe(401);
});
