import { place, useGiven } from '../../../lib/given.ts';
import type { Tasks } from '../application/tasks.ts';

export const TasksContext = place<Tasks>();
export const useTasks = () => useGiven(TasksContext);
