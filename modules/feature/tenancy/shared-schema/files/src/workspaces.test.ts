// Workspaces over HTTP: what one user of a workspace can and cannot reach.

import { connect } from '@repo/database/service';
import { eq } from 'drizzle-orm';
import { afterAll, beforeAll, expect, test } from 'vitest';
import { organization } from './identity/tables.ts';
import type { Visitor } from './testing.ts';
import { PASSWORD, startTestService } from './testing.ts';

let testing: Awaited<ReturnType<typeof startTestService>>;
beforeAll(async () => {
  testing = await startTestService();
});
afterAll(() => testing.stop());

const session = async ({ visit }: Visitor) => (await visit('GET', '/api/auth/get-session')).body.session;
const workspace = async (visitor: Visitor): Promise<string> => (await session(visitor)).activeOrganizationId;

/** Brings somebody into the workspace of the host, and there. */
async function invite(host: Visitor, guest: Visitor) {
  const invited = await host.visit('POST', '/api/auth/organization/invite-member', {
    email: guest.email,
    role: 'member',
  });
  expect(invited.status).toBe(200);
  const accepted = { invitationId: invited.body.id };
  expect((await guest.visit('POST', '/api/auth/organization/accept-invitation', accepted)).status).toBe(200);
  const organizationId = await workspace(host);
  await guest.visit('POST', '/api/auth/organization/set-active', { organizationId });
  expect(await workspace(guest)).toBe(organizationId);
}

test('everybody starts in a workspace of their own', async () => {
  const [ann, bob] = [await testing.signedIn(), await testing.signedIn()];
  expect(await workspace(ann)).toBeTruthy();
  expect(await workspace(ann)).not.toBe(await workspace(bob));
  expect((await ann.visit('POST', '/api/projects', { name: 'Garden' })).status).toBe(201);
  // One name, twice: what is unique is unique in one workspace.
  expect((await bob.visit('POST', '/api/projects', { name: 'Garden' })).status).toBe(201);
});

test('two sign-ins at once find or make one workspace', async () => {
  const { email, visit } = await testing.signedIn();
  const id = await workspace({ email, visit });
  const { connection, close } = connect({ url: testing.urls.service });
  await connection.delete(organization).where(eq(organization.id, id));
  await close();
  const visitors = [testing.browser(), testing.browser(), testing.browser()].map((visit) => ({
    email,
    visit,
  }));
  const signIn = ({ visit }: Visitor) =>
    visit('POST', '/api/auth/sign-in/email', { email, password: PASSWORD });
  expect((await Promise.all(visitors.map(signIn))).map(({ status }) => status)).toEqual([200, 200, 200]);
  const found = await Promise.all(visitors.map(workspace));
  expect(found).toEqual([found[0], found[0], found[0]]);
  expect(found[0]).toBeTruthy();
});

test('data stays in the workspace it was made in', async () => {
  const [ann, bob] = [await testing.signedIn(), await testing.signedIn()];
  const own = await workspace(bob);
  const { id } = (await bob.visit('POST', '/api/projects', { name: 'At home' })).body;
  await invite(ann, bob);
  expect((await bob.visit('GET', '/api/projects')).body.items).toEqual([]);
  // The same user and the right id, in the wrong workspace.
  expect((await bob.visit('POST', `/api/projects/${id}/archive`)).status).toBe(404);
  await bob.visit('POST', '/api/auth/organization/set-active', { organizationId: own });
  expect((await bob.visit('GET', '/api/projects')).body.items).toHaveLength(1);
});

test('nobody enters a workspace by naming it', async () => {
  const [ann, bob] = [await testing.signedIn(), await testing.signedIn()];
  const organizationId = await workspace(ann);
  const entered = await bob.visit('POST', '/api/auth/organization/set-active', { organizationId });
  expect(entered.status).toBe(403);
  expect(await workspace(bob)).not.toBe(organizationId);
});

test('who is removed from a workspace is out at once', async () => {
  const [ann, bob] = [await testing.signedIn(), await testing.signedIn()];
  await invite(ann, bob);
  expect((await bob.visit('GET', '/api/projects')).status).toBe(200);
  const removed = { memberIdOrEmail: bob.email };
  expect((await ann.visit('POST', '/api/auth/organization/remove-member', removed)).status).toBe(200);
  expect(await session(bob)).not.toBeNull();
  const refused = await bob.visit('GET', '/api/projects');
  expect([refused.status, refused.body.code]).toEqual([403, 'no-access']);
});
