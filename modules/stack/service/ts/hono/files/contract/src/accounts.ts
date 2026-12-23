import { z } from 'zod';

/** How long a password is. The service refuses any other. */
export const PASSWORD_LENGTH = { min: 12, max: 128 };

const NewPassword = z.string().min(PASSWORD_LENGTH.min).max(PASSWORD_LENGTH.max);

/** What `/api/auth/get-session` tells about whoever is signed in. */
export const Session = z.object({ user: z.object({ id: z.string(), name: z.string(), email: z.string() }) });
export type Session = z.infer<typeof Session>;

export const SignIn = z.object({ email: z.email(), password: z.string().min(1) });
export type SignIn = z.infer<typeof SignIn>;

export const NewAccount = z.object({
  name: z.string().trim().min(1).max(100),
  email: z.email(),
  password: NewPassword,
});
export type NewAccount = z.infer<typeof NewAccount>;
