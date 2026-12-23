import { CheckboxInput } from '@astryxdesign/core/CheckboxInput';
import { EmptyState } from '@astryxdesign/core/EmptyState';
import type { Task } from '@repo/sample-service-contract';

interface TaskListProps {
  tasks: Task[];
  onMark: (task: Task, done: boolean) => void;
}

export function TaskList({ tasks, onMark }: TaskListProps) {
  if (tasks.length === 0) return <EmptyState title="Nothing to do yet" />;
  return (
    <ul aria-label="Tasks" className="flex flex-col gap-3">
      {tasks.map((task) => (
        <li key={task.id}>
          <CheckboxInput label={task.title} value={task.done} onChange={(done) => onMark(task, done)} />
        </li>
      ))}
    </ul>
  );
}
