/** A new id that nobody can guess and that needs no database. */
export const newId = (): string => crypto.randomUUID();
