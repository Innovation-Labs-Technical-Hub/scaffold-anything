import { expect, test } from 'vitest';
import { archive, startProject } from './project.ts';

const now = new Date('2026-01-05T08:00:00Z');
const later = new Date('2026-02-01T08:00:00Z');
const garden = startProject({ id: 'p1', ownerId: 'ann', name: '  Garden ', now });

test('a project starts open, with a tidy name', () => {
  expect(garden).toEqual({ id: 'p1', ownerId: 'ann', name: 'Garden', createdAt: now, archivedAt: null });
});

test.each(['', '   ', 'x'.repeat(101)])('the name %j is refused', (name) => {
  expect(() => startProject({ id: 'p1', ownerId: 'ann', name, now })).toThrow('project-name');
});

test('a project is archived once', () => {
  const archived = archive(garden, later);
  expect(archived.archivedAt).toEqual(later);
  expect(() => archive(archived, later)).toThrow('project-already-archived');
});
