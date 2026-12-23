import { render, screen } from '@testing-library/react';
import { expect, test } from 'vitest';
import { createAppearance, modeIn } from './appearance.ts';
import { AppearanceProvider, useAppearance } from './appearance-provider.tsx';

const Mode = () => <p>{useAppearance().mode}</p>;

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

test('a page that was made ahead, for everybody, takes the choice of its reader', () => {
  createAppearance('system').getState().choose('dark');
  render(
    <AppearanceProvider initial="system">
      <Mode />
    </AppearanceProvider>,
  );
  expect(screen.getByText('dark')).toBeDefined();
});
