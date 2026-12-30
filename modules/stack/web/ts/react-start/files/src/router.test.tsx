import { RouterProvider } from '@tanstack/react-router';
import { render, screen } from '@testing-library/react';
import { afterEach, expect, test, vi } from 'vitest';
import { getRouter } from './router.tsx';

// The build keeps the code of the browser for the browser; there is no build here.
vi.mock('@tanstack/react-start', () => ({
  createIsomorphicFn: () => ({ client: (inBrowser: unknown) => ({ server: () => inBrowser }) }),
}));

afterEach(() => vi.unstubAllGlobals());

const ANN = {
  user: { id: '1', name: 'Ann', email: 'ann@example.com' },
};
const DEAD = 'This link does not work any more';

/** Opens `address` in the app, with this session. */
function open(address: string, session: typeof ANN | null) {
  vi.stubGlobal(
    'fetch',
    vi.fn(async (url: string) =>
      Response.json(String(url).endsWith('/get-session') ? session : { items: [], more: false }),
    ),
  );
  window.history.replaceState(null, '', address);
  render(<RouterProvider router={getRouter()} />);
}

const arrivesAt = (path: string) => vi.waitFor(() => expect(window.location.pathname).toBe(path));

// A sign-in on a phone can send a link that leads to the start. When it does not
// work any more, the service adds why to that address.
test.each(['TOKEN_EXPIRED', 'INVALID_TOKEN'])(
  'a dead link that leads to the start says so: %s',
  async (error) => {
    open(`/?error=${error}`, null);
    expect(await screen.findByText(DEAD)).toBeDefined();
    expect(window.location.pathname).toBe('/sign-in');
  },
);

test('a dead link opened by somebody signed in leads to the work', async () => {
  open('/?error=TOKEN_EXPIRED', ANN);
  await arrivesAt('/projects');
  expect(await screen.findByRole('heading', { name: 'Your projects' })).toBeDefined();
});

test('the start leads to the work', async () => {
  open('/', ANN);
  await arrivesAt('/projects');
  expect(await screen.findByRole('heading', { name: 'Your projects' })).toBeDefined();
});

test('the start without a session leads to the sign-in, with nothing about a link', async () => {
  open('/?from=%2Fsign-up&to=%2Fsign-up', null);
  await arrivesAt('/sign-in');
  expect(await screen.findByRole('button', { name: 'Sign in' })).toBeDefined();
  expect(new URLSearchParams(window.location.search).get('from')).toBe('/projects');
  expect(screen.queryByText(DEAD)).toBeNull();
});

test('the start takes no place to go from its address', async () => {
  open('/?error=TOKEN_EXPIRED&from=%2Fsign-up&to=%2Fsign-up', null);
  expect(await screen.findByText(DEAD)).toBeDefined();
  expect(window.location.search).toBe('?error=TOKEN_EXPIRED');
});

test.each(['/?error=', '/?error=1'])('no usable error leads to the work: %s', async (address) => {
  open(address, ANN);
  await arrivesAt('/projects');
  expect(await screen.findByRole('heading', { name: 'Your projects' })).toBeDefined();
});

test.each(['/?error=', '/?error=1'])('no usable error is no dead link: %s', async (address) => {
  open(address, null);
  await arrivesAt('/sign-in');
  expect(await screen.findByRole('button', { name: 'Sign in' })).toBeDefined();
  expect(new URLSearchParams(window.location.search).get('from')).toBe('/projects');
});
