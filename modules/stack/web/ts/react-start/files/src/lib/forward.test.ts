import { afterEach, beforeEach, expect, test, vi } from 'vitest';
import { forward } from './forward.ts';

const API = 'http://api.example:3001';
const sent = vi.fn<(url: string, init: RequestInit) => Promise<Response>>();

beforeEach(() => vi.stubGlobal('fetch', sent));
afterEach(() => {
  vi.unstubAllGlobals();
  sent.mockReset();
});

const headersSent = () => new Headers(sent.mock.calls[0]?.[1].headers);

test('a request reaches the API with its path, its cookie and its origin', async () => {
  sent.mockResolvedValue(new Response('[]'));
  const headers = { cookie: 'session=1', origin: 'https://shop.example' };
  await forward(new Request('https://shop.example/api/projects?page=2', { headers }), API);
  expect(sent.mock.calls[0]?.[0]).toBe(`${API}/api/projects?page=2`);
  expect(headersSent().get('cookie')).toBe('session=1');
  expect(headersSent().get('origin')).toBe('https://shop.example');
});

test('a path cannot name another host', async () => {
  sent.mockResolvedValue(new Response());
  await forward(new Request('https://shop.example//evil.example/api/'), API);
  expect(new URL(sent.mock.calls[0]?.[0] ?? '').host).toBe('api.example:3001');
});

test('the address of the client is what the server saw, not what the client says', async () => {
  sent.mockImplementation(async () => new Response());
  const claimed = () =>
    new Request('https://shop.example/api/x', { headers: { 'x-client-address': '1.1.1.1' } });
  await forward(claimed(), API, '203.0.113.7');
  expect(headersSent().get('x-client-address')).toBe('203.0.113.7');
  sent.mockClear();
  await forward(claimed(), API);
  expect(headersSent().get('x-client-address')).toBeNull();
});

test('the browser sees the redirects and cookies of the API', async () => {
  const answer = new Response(null, { status: 302, headers: { location: '/sign-in' } });
  sent.mockResolvedValue(answer);
  expect(await forward(new Request('https://shop.example/api/auth/verify-email'), API)).toBe(answer);
  expect(sent.mock.calls[0]?.[1].redirect).toBe('manual');
});

test('an API that does not answer is a refusal like any other', async () => {
  sent.mockRejectedValue(new TypeError('connect ECONNREFUSED'));
  vi.spyOn(console, 'error').mockImplementation(() => undefined);
  const answer = await forward(new Request('https://shop.example/api/projects'), API);
  expect([answer.status, (await answer.json()).code]).toEqual([502, 'api-unreachable']);
});
