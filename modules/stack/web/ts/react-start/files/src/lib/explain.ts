import { Refused } from '@repo/sample-service-contract';

const SENTENCES: Record<string, string> = {
  'project-name-taken': 'You already have a project with this name.',
  'project-archived': 'This project is archived. It takes no new tasks.',
  'project-already-archived': 'This project is archived already.',
  'project-not-found': 'There is no such project.',
  'task-not-found': 'There is no such task.',
  'no-access': 'You have no access any more. Sign out, and sign in again.',
  'api-unreachable': 'The service does not answer. Try again in a moment.',
  // From the sign-in.
  NAME_NOT_VALID: 'A name has 1 to 100 characters.',
  INVALID_EMAIL_OR_PASSWORD: 'The e-mail address or the password is not right.',
  EMAIL_NOT_VERIFIED: 'Confirm your address first. We have sent you the link again.',
  INVALID_TOKEN: 'This link does not work any more. Ask for a new one.',
};

/** A sentence for the user. What went wrong inside is not their concern. */
export function explain(error: unknown): string {
  if (error instanceof Refused) {
    if (error.status === 429) return 'Too many attempts. Wait a minute, and try again.';
    const known = SENTENCES[error.code];
    if (known) return known;
  }
  return 'That did not work. Try again in a moment.';
}
