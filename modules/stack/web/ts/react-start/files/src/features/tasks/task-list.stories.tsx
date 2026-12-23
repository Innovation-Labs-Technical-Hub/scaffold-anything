import type { Meta, StoryObj } from '@storybook/react-vite';
import { TaskList } from './task-list.tsx';

const meta = { component: TaskList, args: { onMark: () => undefined } } satisfies Meta<typeof TaskList>;
export default meta;
type Story = StoryObj<typeof meta>;

const task = { projectId: 'garden', createdAt: '2026-01-01T00:00:00.000Z' };

export const Some: Story = {
  args: {
    tasks: [
      { ...task, id: '1', title: 'Water the trees', done: true },
      { ...task, id: '2', title: 'Order seeds for the spring', done: false },
    ],
  },
};
export const Empty: Story = { args: { tasks: [] } };
