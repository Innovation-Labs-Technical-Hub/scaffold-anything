import { z } from 'zod';

// The rules of the contract, said the way a form says them.
z.config({
  customError: (issue) => {
    if (issue.code === 'too_small' && issue.origin === 'string')
      return issue.minimum === 1 ? 'Fill this in.' : `Use at least ${issue.minimum} characters.`;
    if (issue.code === 'too_big' && issue.origin === 'string')
      return `Use at most ${issue.maximum} characters.`;
    if (issue.code === 'invalid_format' && issue.format === 'email') return 'This is not an e-mail address.';
    return undefined;
  },
});
