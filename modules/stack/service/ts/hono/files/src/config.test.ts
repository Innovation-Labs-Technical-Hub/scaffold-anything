import { expect, test } from 'vitest';
import { readConfig } from './config.ts';

const settings = {
  DATABASE_URL: 'postgres://service:pass@127.0.0.1:5432/app',
  AUTH_SECRET: 'only-for-this-test-only-for-this-test',
  WEB_ORIGIN: 'http://localhost:3000/',
  SMTP_URL: 'smtp://127.0.0.1:1025',
  MAIL_FROM: 'hello@example.com',
};

test('the settings are read, with defaults for what has a safe one', () => {
  const { HOST, PORT, WEB_ORIGIN } = readConfig(settings);
  expect([HOST, PORT, WEB_ORIGIN]).toEqual(['127.0.0.1', 3001, 'http://localhost:3000']);
});

test('without a secret, or with a short one, there is no service', () => {
  const { AUTH_SECRET: _, ...missing } = settings;
  expect(() => readConfig(missing)).toThrow('AUTH_SECRET: is missing');
  expect(() => readConfig({ ...settings, AUTH_SECRET: 'secret' })).toThrow('AUTH_SECRET: needs 32');
});

test('a wrong setting is named without its value', () => {
  const read = () => readConfig({ ...settings, DATABASE_URL: 'mysql://root:hunter2@db' });
  expect(read).toThrow('DATABASE_URL');
  expect(read).not.toThrow('hunter2');
});

test('apps are named by their schemes, and a website is not an app', () => {
  expect(readConfig(settings).APP_ORIGINS).toEqual([]);
  const { APP_ORIGINS } = readConfig({ ...settings, APP_ORIGINS: 'shop://, shop.desk://' });
  expect(APP_ORIGINS).toEqual(['shop://', 'shop.desk://']);
  for (const wrong of ['https://', 'http://localhost', 'https://evil.example', '*', 'shop', 'shop://x']) {
    const read = () => readConfig({ ...settings, APP_ORIGINS: `shop://,${wrong}` });
    expect(read, wrong).toThrow('APP_ORIGINS: needs origins like shop://');
  }
});

test('the session cookie does not travel unencrypted', () => {
  expect(() => readConfig({ ...settings, WEB_ORIGIN: 'http://shop.example' })).toThrow('must be https');
  const { WEB_ORIGIN } = readConfig({ ...settings, WEB_ORIGIN: 'https://shop.example' });
  expect(WEB_ORIGIN).toBe('https://shop.example');
});
