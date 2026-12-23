import type { Task } from '@repo/sample-service-contract';
import { useMutation, useQuery } from '@tanstack/react-query';
import { Pressable, Text, View } from 'react-native';
import { Notice } from '../../../components/notice.tsx';
import { StyledText } from '../../../components/styled-text.tsx';
import { Waiting } from '../../../components/waiting.tsx';
import { explain } from '../../../lib/explain.ts';
import { markTask, tasksQuery } from '../application/tasks.ts';
import { withMark } from '../domain/task.ts';
import { useTasks } from './tasks.ts';

/** The tasks of one project. A mark shows at once, before the service has answered. */
export function TaskList({ projectId }: { projectId: string }) {
  const tasks = useTasks();
  const query = useQuery(tasksQuery(tasks, projectId));
  const { mutate, variables, isPending, error } = useMutation(markTask(tasks, projectId));
  return (
    <Waiting query={query}>
      {({ items }) => (
        <View className="gap-1">
          {error && <Notice title={explain(error)} />}
          {items.length === 0 && <StyledText look="hint">Nothing to do yet.</StyledText>}
          {withMark(items, isPending ? variables : undefined).map((task) => (
            <TaskRow key={task.id} task={task} onMark={(done) => mutate({ id: task.id, done })} />
          ))}
        </View>
      )}
    </Waiting>
  );
}

function TaskRow({ task, onMark }: { task: Task; onMark: (done: boolean) => void }) {
  const state = { checked: task.done };
  return (
    <Pressable
      accessibilityRole="checkbox"
      accessibilityLabel={task.title}
      accessibilityState={state}
      onPress={() => onMark(!task.done)}
      className="min-h-12 flex-row items-center gap-3 active:opacity-70"
    >
      <View
        className={`size-6 items-center justify-center rounded-md border ${
          task.done
            ? 'border-neutral-900 bg-neutral-900 dark:border-neutral-100 dark:bg-neutral-100'
            : 'border-neutral-500'
        }`}
      >
        {task.done && <Text className="text-sm font-bold text-white dark:text-neutral-950">✓</Text>}
      </View>
      <StyledText className="shrink">{task.title}</StyledText>
    </Pressable>
  );
}
