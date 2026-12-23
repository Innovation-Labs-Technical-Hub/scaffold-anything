import { Banner } from '@astryxdesign/core/Banner';
import { useMutation, useSuspenseQuery } from '@tanstack/react-query';
import { Usable } from '../../components/usable.tsx';
import { explain } from '../../lib/explain.ts';
import { TaskList } from './task-list.tsx';
import { markTask, tasksQuery } from './tasks.ts';

/** The tasks of one project. A mark shows at once, before the API has answered. */
export function ProjectTasks({ projectId }: { projectId: string }) {
  const { data } = useSuspenseQuery(tasksQuery(projectId));
  const { mutate, variables, isPending, error } = useMutation(markTask(projectId));
  const tasks = data.items.map((task) =>
    isPending && task.id === variables.id ? { ...task, done: variables.done } : task,
  );
  return (
    <Usable>
      {error && <Banner status="error" title={explain(error)} />}
      <TaskList tasks={tasks} onMark={({ id }, done) => mutate({ id, done })} />
    </Usable>
  );
}
