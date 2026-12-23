import { expect, test } from 'vitest';
import { newId, Refusal, systemClock } from './index.ts';

test('a refusal carries what a caller can act on', () => {
  const refusal = new Refusal('conflict', 'project_archived');
  expect(refusal).toBeInstanceOf(Error);
  expect(refusal).toMatchObject({ kind: 'conflict', code: 'project_archived' });
});

test('ids differ and the clock tells the time', () => {
  expect(newId()).not.toBe(newId());
  expect(Math.abs(systemClock().getTime() - Date.now())).toBeLessThan(1000);
});
