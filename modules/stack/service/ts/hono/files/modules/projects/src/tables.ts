import { defineTable, instant, text, uuid } from '@repo/database';

export const projects = defineTable(
  'projects',
  {
    id: uuid().notNull(),
    ownerId: text().notNull(),
    name: text().notNull(),
    createdAt: instant().notNull(),
    archivedAt: instant(),
  },
  { key: ['id'], unique: [['ownerId', 'name']], indexes: [['ownerId', 'createdAt']] },
);
