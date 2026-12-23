import { expect, test } from 'vitest';
import { createAppearance, modeIn } from './appearance.ts';

test('the choice is read from the cookies', () => {
  expect(modeIn('session=1; appearance=dark')).toBe('dark');
  expect(modeIn('session=1')).toBe('system');
  expect(modeIn('appearance=purple')).toBe('system');
  expect(modeIn('my-appearance=dark')).toBe('system');
});

test('a choice is kept for the next visit', () => {
  const store = createAppearance('system');
  store.getState().choose('dark');
  expect(store.getState().mode).toBe('dark');
  expect(modeIn(document.cookie)).toBe('dark');
});
