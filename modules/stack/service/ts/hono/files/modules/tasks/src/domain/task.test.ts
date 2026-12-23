import { expect, test } from 'vitest';
import { mark, planTask } from './task.ts';

const now = new Date('2026-01-05T08:00:00Z');
const later = new Date('2026-01-06T08:00:00Z');
const water = planTask({ id: 't1', ownerId: 'ann', projectId: 'p1', title: ' Water the trees ', now });

test('a task starts open, with a tidy title', () => {
  expect([water.title, water.doneAt]).toEqual(['Water the trees', null]);
  expect(() => planTask({ ...water, title: ' ', now })).toThrow('task-title');
});

test('a task keeps the moment it was first done, until it is open again', () => {
  const done = mark(water, true, now);
  expect(mark(done, true, later).doneAt).toEqual(now);
  expect(mark(done, false, later).doneAt).toBeNull();
});
