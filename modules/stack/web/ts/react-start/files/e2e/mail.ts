import { expect } from '@playwright/test';

// The mail catcher of the development setup keeps every mail and has an API.
const MAILBOX = 'http://localhost:8025/api/v1';

/** Waits for the newest mail to an address and returns the link in it. */
export async function linkMailedTo(address: string, subject: string): Promise<string> {
  const newest = async (): Promise<string | undefined> => {
    const search = new URLSearchParams({ query: `to:"${address}" subject:"${subject}"`, limit: '1' });
    const found = await fetch(`${MAILBOX}/search?${search}`);
    return (await found.json()).messages[0]?.ID;
  };
  await expect.poll(newest, { message: `a mail to ${address}` }).toBeTruthy();
  const mail = await fetch(`${MAILBOX}/message/${await newest()}`);
  const link = /https?:\S+/.exec((await mail.json()).Text)?.[0];
  if (!link) throw new Error('the mail has no link');
  return link;
}
