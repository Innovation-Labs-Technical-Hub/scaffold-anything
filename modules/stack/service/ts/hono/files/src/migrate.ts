import { fileURLToPath } from 'node:url';
import { migrateDatabase } from '@repo/database/service';
import { readMigrationConfig } from './config.ts';
import { aboutError, consoleLog as log } from './log.ts';

try {
  const config = readMigrationConfig(process.env);
  await migrateDatabase({
    adminUrl: config.DATABASE_ADMIN_URL,
    serviceUrl: config.DATABASE_URL,
    folder: fileURLToPath(new URL('../migrations', import.meta.url)),
  });
  log('info', 'the database is up to date');
} catch (error) {
  log('error', 'the database was not changed', { error: aboutError(error).error });
  process.exit(1);
}
