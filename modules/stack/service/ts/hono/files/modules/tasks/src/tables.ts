import { defineTable, instant, text, uuid } from '@repo/database';

export const tasks = defineTable(
  'tasks',
  {
    id: uuid().notNull(),
    ownerId: text().notNull(),
    // No foreign key: the projects belong to another module, which may one day
    // keep them in another database. The use case asks that module instead.
    projectId: uuid().notNull(),
    title: text().notNull(),
    createdAt: instant().notNull(),
    doneAt: instant(),
  },
  { key: ['id'], indexes: [['ownerId', 'projectId', 'createdAt']] },
);
