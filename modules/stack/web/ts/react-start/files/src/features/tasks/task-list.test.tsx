import type { Task } from '@repo/sample-service-contract';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { expect, test, vi } from 'vitest';
import { TaskList } from './task-list.tsx';

const task = (title: string, done: boolean): Task => ({
  id: crypto.randomUUID(),
  projectId: crypto.randomUUID(),
  title,
  done,
  createdAt: '2026-01-01T00:00:00.000Z',
});

test('a task is marked with a click', async () => {
  const [water, dig] = [task('Water the trees', false), task('Dig', true)];
  const onMark = vi.fn();
  render(<TaskList tasks={[water, dig]} onMark={onMark} />);
  expect(screen.getByRole<HTMLInputElement>('checkbox', { name: 'Dig' }).checked).toBe(true);
  await userEvent.click(screen.getByRole('checkbox', { name: 'Water the trees' }));
  expect(onMark).toHaveBeenCalledExactlyOnceWith(water, true);
});

test('an empty list says so', () => {
  render(<TaskList tasks={[]} onMark={() => undefined} />);
  expect(screen.getByRole('heading', { name: 'Nothing to do yet' })).toBeDefined();
});
