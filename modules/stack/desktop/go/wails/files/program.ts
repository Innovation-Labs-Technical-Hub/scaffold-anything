import app from './app.json';

export const isWindows = process.platform === 'win32';
export const name = app.origin.replace('://', '');

const file = `${name}${isWindows ? '.exe' : ''}`;
/** Where the program for the system this runs on is, once it is made. */
export const program = `dist/${file}`;
/** The one for `bun run start`: always at the same place, by which AppArmor knows it. */
export const started = `dist/start/${file}`;
