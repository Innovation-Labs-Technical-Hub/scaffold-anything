import { randomUUID } from 'node:crypto';
import type { Locator, Page } from '@playwright/test';
import { expect, test } from '@playwright/test';
import { clearAttempts } from './attempts.ts';
import { linkMailedTo } from './mail.ts';

const PASSWORD = 'correct horse battery';

const heading = (page: Page, name: string) => page.getByRole('heading', { name });

// The service takes only a few attempts from one address in a short time, and
// every test has the same one. So each starts with none counted, and they run
// one at a time: see `workers` in `playwright.config.ts`.
test.beforeEach(() => clearAttempts());

/** Sends a form once, and waits for what it leads to. */
async function send(page: Page, button: string, expected: Locator) {
  await page.getByRole('button', { name: button }).click();
  // A server of development compiles what a page needs when it is first asked.
  await expect(expected).toBeVisible({ timeout: 15_000 });
}

async function signUp(page: Page) {
  const email = `${randomUUID()}@example.com`;
  await page.goto('/sign-up');
  await page.getByLabel('Name').fill('Ann');
  await page.getByLabel('E-mail').fill(email);
  await page.getByLabel('Password').fill(PASSWORD);
  await send(page, 'Create the account', page.getByText('Look into your mail'));
  await page.goto(await linkMailedTo(email, 'Confirm your e-mail address'));
  await expect(heading(page, 'Your projects')).toBeVisible();
  return email;
}

async function signIn(page: Page, email: string, password: string, expected: Locator) {
  await page.getByLabel('E-mail').fill(email);
  await page.getByLabel('Password').fill(password);
  await send(page, 'Sign in', expected);
}

test('somebody signs up, works, signs out and comes back to the same page', async ({ page }) => {
  const email = await signUp(page);

  await page.getByLabel('Name of the project').fill('Garden');
  await page.getByRole('button', { name: 'Start the project' }).click();
  await page.getByRole('link', { name: 'Garden' }).click();
  await page.getByLabel('What is to do?').fill('Water the trees');
  await page.keyboard.press('Enter');
  const task = page.getByRole('checkbox', { name: 'Water the trees' });
  await task.click();
  await expect(task).toBeChecked();
  await page.reload();
  await expect(task).toBeChecked();
  const project = page.url();

  const unreachable = { status: 502, json: { code: 'api-unreachable' } };
  await page.route('**/api/auth/sign-out', (route) => route.fulfill(unreachable), { times: 1 });
  await page.getByRole('button', { name: 'Sign out' }).click();
  await expect(page.getByText('You are still signed in')).toBeVisible();
  await expect(page.getByText('The service does not answer.')).toBeVisible();
  await page.getByRole('button', { name: 'Sign out' }).click();
  await expect(heading(page, 'Sign in')).toBeVisible();
  await page.goto(project);
  await expect(heading(page, 'Sign in')).toBeVisible();
  await signIn(page, email, 'not the password', page.getByText('or the password is not right'));
  await signIn(page, email, PASSWORD, heading(page, 'Garden'));
  expect(page.url()).toBe(project);
});

test('a forgotten password is replaced with the link from the mail', async ({ page }) => {
  const email = await signUp(page);
  await page.context().clearCookies();
  await page.goto('/sign-in');
  await page.getByRole('link', { name: 'Forgot your password?' }).click();
  // The page before has a field with the same label, and stays until the next one is there.
  await expect(heading(page, 'Forgot your password?')).toBeVisible();
  await page.getByLabel('E-mail').fill(email);
  await send(page, 'Send me a link', page.getByText('Look into your mail'));
  await page.goto(await linkMailedTo(email, 'Choose a new password'));
  await page.getByRole('textbox', { name: 'New password' }).fill('another long password');
  await page.getByRole('button', { name: 'Save the password' }).click();
  await signIn(page, email, 'another long password', heading(page, 'Your projects'));
});

test('a password cannot be sent before the page is ready to send it', async ({ browser }) => {
  const context = await browser.newContext({ javaScriptEnabled: false });
  const page = await context.newPage();
  await page.goto('/sign-in');
  await expect(page.getByLabel('Password')).toBeDisabled();
  await expect(page.getByRole('form')).toHaveAttribute('method', 'post');
  await context.close();
});

test('buttons wait until they work', async ({ page, browser }) => {
  await signUp(page);
  await page.getByLabel('Name of the project').fill('Garden');
  await page.getByRole('button', { name: 'Start the project' }).click();
  await page.getByRole('link', { name: 'Garden' }).click();
  await expect(heading(page, 'Garden')).toBeVisible();
  // The same page in a browser whose scripts never start.
  const context = await browser.newContext({
    javaScriptEnabled: false,
    storageState: await page.context().storageState(),
  });
  const waiting = await context.newPage();
  await waiting.goto(page.url());
  for (const name of ['Sign out', 'Archive the project']) {
    await expect(waiting.getByRole('button', { name })).toBeDisabled();
    await expect(page.getByRole('button', { name })).toBeEnabled();
  }
  await context.close();
});

test('the chosen colors are there from the first moment', async ({ page }) => {
  await signUp(page);
  await page.getByRole('radio', { name: 'Dark' }).click();
  // Without scripts, so what counts is what the server sent.
  const answer = await page.request.get('/projects');
  expect(await answer.text()).toContain('data-theme="dark"');
});
