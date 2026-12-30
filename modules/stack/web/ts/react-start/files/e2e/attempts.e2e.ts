import { randomUUID } from 'node:crypto';
import { expect, test } from '@playwright/test';
import { clearAttempts } from './attempts.ts';

test.beforeEach(() => clearAttempts());

test('attempts counted before do not count, and too many are still refused', async ({ request, baseURL }) => {
  const nobody = { email: `${randomUUID()}@example.com`, password: 'not the password' };
  const signIn = async () => {
    const headers = { origin: baseURL ?? '' };
    return (await request.post('/api/auth/sign-in/email', { headers, data: nobody })).status();
  };
  // The service takes three sign-ins from one address in ten seconds.
  expect([await signIn(), await signIn(), await signIn(), await signIn()]).toEqual([401, 401, 401, 429]);
  clearAttempts();
  expect(await signIn()).toBe(401);
});

test('attempts are cleared through a Docker engine of this machine only', () => {
  // The last two would pass a looser check: a path that looks like a socket,
  // and a machine whose name is one letter, like the `.` for this one.
  const elsewhere = [
    'ssh://somebody@database.example',
    'tcp://192.0.2.1:2375',
    'ssh://database.example/unix://',
    'npipe:////h/pipe/docker_engine',
  ];
  for (const engine of elsewhere) {
    const env = { ...process.env, DOCKER_CONTEXT: '', DOCKER_HOST: engine };
    expect(() => clearAttempts(env), engine).toThrow('is not on this machine');
  }
});

test('attempts are cleared in this project, whatever COMPOSE_FILE says', () => {
  expect(() => clearAttempts({ ...process.env, COMPOSE_FILE: 'no-such-file.yaml' })).not.toThrow();
});
