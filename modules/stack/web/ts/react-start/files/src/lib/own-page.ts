import { z } from 'zod';

/**
 * An address that leads to a page of this app, and to no other website: no
 * second slash or backslash follows the first one, and no white space, which
 * browsers take out before they read an address.
 */
export const OwnPage = z.string().regex(/^\/(?![/\\])[^\s\\]*$/);
