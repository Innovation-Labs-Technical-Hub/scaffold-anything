import { expect, test } from 'vitest';
import { OwnPage } from './own-page.ts';

const APP = 'https://app.example';

test.each(['/', '/projects', '/projects/7?tab=open#last'])('%j is a page of this app', (address) => {
  expect(OwnPage.safeParse(address).success).toBe(true);
});

test.each(['//evil.example', '/\\evil.example', '/\t/evil.example', '/\n\\evil.example'])(
  '%j leads to another website, and is refused',
  (address) => {
    expect(new URL(address, APP).origin).not.toBe(APP);
    expect(OwnPage.safeParse(address).success).toBe(false);
  },
);

test.each(['https://evil.example', 'javascript:alert(1)', 'projects', ''])('%j is refused', (address) => {
  expect(OwnPage.safeParse(address).success).toBe(false);
});
