import { expect, test } from 'vitest';
import { keepCookiesIn } from './cookies.ts';

/** A window that was just opened, with what is left from the last time. */
function open(left: Map<string, string>) {
  const page = { cookie: '' };
  keepCookiesIn(
    { getItem: (name) => left.get(name) ?? null, setItem: (name, value) => left.set(name, value) },
    page,
  );
  return page;
}

test('what a screen remembers is there when the app is opened again', () => {
  const left = new Map<string, string>();
  const first = open(left);
  expect(first.cookie).toBe('');
  first.cookie = 'appearance=dark; path=/; max-age=31536000; samesite=lax';
  first.cookie = 'language=en';
  first.cookie = 'appearance=light; path=/';
  expect(open(left).cookie).toBe('language=en; appearance=light');
});

test('what a screen forgets is gone', () => {
  const left = new Map<string, string>();
  const page = open(left);
  page.cookie = 'appearance=dark';
  page.cookie = 'appearance-of-others=1';
  page.cookie = 'appearance=; Max-Age=0';
  expect(open(left).cookie).toBe('appearance-of-others=1');
  page.cookie = 'no name';
  expect(open(left).cookie).toBe('appearance-of-others=1');
});
