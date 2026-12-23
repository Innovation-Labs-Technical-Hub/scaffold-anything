// Opens the program, or the one it is given, and waits until its screens ask who is
// signed in. Then the window, the screens in it and the way to the service work on
// this system. It stands in for the web app, so that one may not run, and the
// program has to be made without WEB_ORIGIN.

import { resolve } from 'node:path';
import app from './app.json';
import { program } from './program.ts';

const LONGEST = 60_000;
const [, , tried = program] = process.argv;
if (!(await Bun.file(tried).exists())) {
  console.log(`There is no ${tried}. Make it with: bun run app`);
  process.exit(1);
}
const asked = Promise.withResolvers<string | null>();

const webApp = Bun.serve({
  hostname: 'localhost',
  port: 3000,
  fetch(request) {
    if (new URL(request.url).pathname === '/api/auth/get-session')
      asked.resolve(request.headers.get('expo-origin'));
    // Nobody is signed in.
    return Response.json(null);
  },
});
const window = Bun.spawn([resolve(tried)], { stdio: ['ignore', 'inherit', 'inherit'] });

const problem = await Promise.race([
  asked.promise.then((name) => (name === app.origin ? undefined : `it calls itself ${name}`)),
  window.exited.then((code) => `it ended with ${code}`),
  Bun.sleep(LONGEST).then(() => `its screens asked for nothing in ${LONGEST / 1000} seconds`),
]);
window.kill();
await webApp.stop(true);
console.log(problem ? `${tried} does not work: ${problem}` : `${tried} opened, and asked who is signed in`);
process.exit(problem ? 1 : 0);
