import { execFileSync } from 'node:child_process';
import { fileURLToPath } from 'node:url';

const COMPOSE_FILE = fileURLToPath(new URL('../../../compose.yaml', import.meta.url));
// A socket of this machine. Any other address can lead to the data of somebody else.
const HERE = /^(unix:\/\/|npipe:\/\/\/\/\.\/pipe\/)/;

/**
 * Deletes the attempts the service has counted, so that a test does not depend
 * on those before it. It reaches the PostgreSQL of `docker compose up` and no
 * other: it runs inside that container, takes no address of a database, and
 * refuses a Docker engine that is not on this machine.
 */
export function clearAttempts(env: NodeJS.ProcessEnv = process.env): void {
  const docker = (...words: string[]) => execFileSync('docker', words, { env, encoding: 'utf8' });
  // The context in use, with what `DOCKER_HOST` and `DOCKER_CONTEXT` make of it.
  const [context] = JSON.parse(docker('context', 'inspect'));
  const engine: string = context.Endpoints.docker.Host;
  if (!HERE.test(engine)) {
    throw new Error(`Nothing is deleted: the Docker engine ${engine} is not on this machine.`);
  }
  // The engine is named, so that no setting can lead the command to another one.
  const inPostgres = ['--host', engine, 'compose', '--file', COMPOSE_FILE, 'exec', '-T', 'postgres'];
  const psql = ['psql', '--quiet', '--username', 'postgres', '--dbname', 'postgres'];
  docker(...inPostgres, ...psql, '--command', 'delete from rate_limit');
}
