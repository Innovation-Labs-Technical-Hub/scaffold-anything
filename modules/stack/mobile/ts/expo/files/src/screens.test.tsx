import type { Project, Task } from '@repo/sample-service-contract';
import { Refused } from '@repo/sample-service-contract';
import { fireEvent, screen } from '@testing-library/react-native';
import { renderRouter } from 'expo-router/testing-library';
// Every screen is loaded here. The router would load it inside the first test that
// opens it, and on a fresh install that takes longer than a test may.
import './app/_layout.tsx';
import './app/forgot-password.tsx';
import './app/index.tsx';
import './app/projects/[id].tsx';
import './app/sign-in.tsx';
import './app/sign-up.tsx';
import * as composition from './composition.ts';

const ANN = { id: '1', name: 'Ann', email: 'ann@example.com' };
const GARDEN: Project = { id: 'garden', name: 'Garden', createdAt: '2026-01-01T00:00:00Z', archivedAt: null };
const WATER: Task = {
  id: 'water',
  projectId: 'garden',
  title: 'Water the trees',
  done: false,
  createdAt: '2026-01-01T00:00:00Z',
};

// What the app is given instead of the service.
jest.mock('./composition.ts', () => ({
  accounts: {
    current: jest.fn(),
    signIn: jest.fn(),
    signUp: jest.fn(),
    signOut: jest.fn(),
    askForNewPassword: jest.fn(),
  },
  projects: { list: jest.fn(), read: jest.fn(), start: jest.fn(), archive: jest.fn() },
  tasks: { list: jest.fn(), plan: jest.fn(), mark: jest.fn() },
}));
const { accounts, projects, tasks } = jest.mocked(composition);

beforeEach(() => {
  accounts.current.mockResolvedValue(ANN);
  accounts.signOut.mockResolvedValue();
  projects.list.mockResolvedValue({ items: [GARDEN], more: false });
  projects.read.mockResolvedValue(GARDEN);
  tasks.list.mockResolvedValue({ items: [WATER], more: false });
});

const open = (initialUrl = '/') => renderRouter('./src/app', { initialUrl });
const press = (name: string) => fireEvent.press(screen.getByRole('button', { name }));

test('without a session there is the sign-in, and after it the projects', async () => {
  accounts.current.mockResolvedValue(null);
  await open('/projects/garden');
  await screen.findByLabelText('Password');
  expect(projects.read).not.toHaveBeenCalled();
  await fireEvent.changeText(screen.getByLabelText('E-mail'), ANN.email);
  await fireEvent.changeText(screen.getByLabelText('Password'), 'not the password');
  accounts.signIn.mockRejectedValueOnce(new Refused(401, 'INVALID_EMAIL_OR_PASSWORD'));
  await press('Sign in');
  await screen.findByText('The e-mail address or the password is not right.');
  accounts.signIn.mockResolvedValueOnce();
  accounts.current.mockResolvedValue(ANN);
  await press('Sign in');
  await screen.findByRole('button', { name: 'Garden' });
});

// Finds the fields as the flow for a device does.
test('from the sign-up there is a way back to the sign-in', async () => {
  accounts.current.mockResolvedValue(null);
  await open();
  await fireEvent.press(await screen.findByRole('button', { name: 'Create an account' }));
  await fireEvent.changeText(screen.getByTestId('name'), ANN.name);
  await fireEvent.changeText(screen.getByTestId('email'), ANN.email);
  await fireEvent.changeText(screen.getByTestId('password'), 'correct horse battery');
  accounts.signUp.mockResolvedValueOnce();
  await press('Create the account');
  await fireEvent.press(await screen.findByRole('button', { name: 'Back to the sign-in' }));
  await screen.findByRole('button', { name: 'Forgot your password?' });
  expect(screen).toHavePathname('/sign-in');
});

test('a project shows its tasks, and a new one appears', async () => {
  await open();
  await fireEvent.press(await screen.findByRole('button', { name: 'Garden' }));
  await screen.findByRole('checkbox', { name: 'Water the trees' });
  const roses = { ...WATER, id: 'roses', title: 'Cut the roses' };
  tasks.plan.mockResolvedValueOnce(roses);
  tasks.list.mockResolvedValue({ items: [WATER, roses], more: false });
  await fireEvent.changeText(screen.getByLabelText('What is to do?'), 'Cut the roses');
  await press('Add the task');
  await screen.findByRole('checkbox', { name: 'Cut the roses' });
  expect(tasks.plan).toHaveBeenCalledWith('garden', { title: 'Cut the roses' });
});

test('a finished task is marked', async () => {
  await open('/projects/garden');
  const task = await screen.findByRole('checkbox', { name: 'Water the trees', checked: false });
  tasks.mark.mockResolvedValueOnce({ ...WATER, done: true });
  tasks.list.mockResolvedValue({ items: [{ ...WATER, done: true }], more: false });
  await fireEvent.press(task);
  await screen.findByRole('checkbox', { name: 'Water the trees', checked: true });
  expect(tasks.mark).toHaveBeenCalledWith('water', { done: true });
});

test('a name that the contract does not allow never leaves the app', async () => {
  await open();
  await screen.findByRole('button', { name: 'Garden' });
  await fireEvent.changeText(screen.getByLabelText('Name of the project'), '   ');
  await press('Start the project');
  expect(await screen.findByRole('alert')).toBeOnTheScreen();
  expect(projects.start).not.toHaveBeenCalled();
});

test('an archived project takes no more tasks', async () => {
  projects.read.mockResolvedValue({ ...GARDEN, archivedAt: '2026-02-01T00:00:00Z' });
  await open('/projects/garden');
  await screen.findByRole('checkbox', { name: 'Water the trees' });
  expect(screen.queryByLabelText('What is to do?')).toBeNull();
});

test('signing out leads to the sign-in and forgets what was shown', async () => {
  await open();
  await screen.findByRole('button', { name: 'Garden' });
  accounts.current.mockResolvedValue(null);
  await press('Sign out');
  await screen.findByLabelText('Password');
  expect(screen.queryByText('Garden')).toBeNull();
});

test('without the service the app says so, and tries again when asked', async () => {
  accounts.current.mockRejectedValue(new Refused(502, 'api-unreachable'));
  await open();
  await screen.findByText('The service does not answer. Try again in a moment.', {}, { timeout: 10_000 });
  accounts.current.mockResolvedValue(ANN);
  await press('Try again');
  await screen.findByRole('button', { name: 'Garden' });
});

test('a new account waits for the link in the mail', async () => {
  accounts.current.mockResolvedValue(null);
  accounts.signUp.mockResolvedValueOnce();
  await open();
  await screen.findByLabelText('Password');
  await press('Create an account');
  await fireEvent.changeText(await screen.findByLabelText('Name'), 'Ann');
  await fireEvent.changeText(screen.getByLabelText('E-mail'), ANN.email);
  await fireEvent.changeText(screen.getByLabelText('Password'), 'correct horse battery');
  await press('Create the account');
  await screen.findByText('Look into your mail');
  await press('Back to the sign-in');
  await screen.findByRole('button', { name: 'Forgot your password?' });
});
