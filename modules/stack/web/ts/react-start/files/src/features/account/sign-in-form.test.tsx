import { Refused } from '@repo/sample-service-contract';
import { QueryClient, QueryClientProvider } from '@tanstack/react-query';
import { render, screen } from '@testing-library/react';
import userEvent from '@testing-library/user-event';
import { beforeEach, expect, test, vi } from 'vitest';
import { signIn } from './account.ts';
import { SignInForm } from './sign-in-form.tsx';

vi.mock('./account.ts', () => ({ signIn: vi.fn() }));

const onSignedIn = vi.fn(async () => undefined);
beforeEach(() => {
  vi.clearAllMocks();
  render(
    <QueryClientProvider client={new QueryClient()}>
      <SignInForm onSignedIn={onSignedIn} />
    </QueryClientProvider>,
  );
});

const email = () => screen.getByLabelText(/E-mail/);
const password = () => screen.getByLabelText(/Password/);
const send = () => userEvent.click(screen.getByRole('button', { name: 'Sign in' }));

test('a mistake is explained at its field, which gets the focus', async () => {
  await userEvent.type(email(), 'ann');
  await send();
  expect(await screen.findByText('This is not an e-mail address.')).toBeDefined();
  expect(screen.getByText('Fill this in.')).toBeDefined();
  expect(document.activeElement).toBe(email());
  expect(signIn).not.toHaveBeenCalled();
});

test('a refused attempt says why, and keeps what was typed', async () => {
  vi.mocked(signIn).mockRejectedValue(new Refused(401, 'INVALID_EMAIL_OR_PASSWORD'));
  await userEvent.type(email(), 'ann@example.com');
  await userEvent.type(password(), 'wrong');
  await send();
  expect(await screen.findByText('The e-mail address or the password is not right.')).toBeDefined();
  expect((email() as HTMLInputElement).value).toBe('ann@example.com');
  expect(onSignedIn).not.toHaveBeenCalled();
});

test('the right password leads on', async () => {
  vi.mocked(signIn).mockResolvedValue({});
  await userEvent.type(email(), 'ann@example.com');
  await userEvent.type(password(), 'correct horse battery');
  await userEvent.keyboard('{Enter}');
  await vi.waitFor(() => expect(onSignedIn).toHaveBeenCalledOnce());
});
