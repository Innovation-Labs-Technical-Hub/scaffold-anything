import app from './app.json';

export const isWindows = process.platform === 'win32';

/** Where the program for the system this runs on is, once it is made. */
export const program = `dist/${app.origin.replace('://', '')}${isWindows ? '.exe' : ''}`;
