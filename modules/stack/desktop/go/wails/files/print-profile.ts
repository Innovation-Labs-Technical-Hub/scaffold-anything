// Prints the profile that lets the programs made here start their sandbox on Ubuntu,
// or the one at the place it is given. It changes nothing: only an administrator can.

import { name, program, started } from './program.ts';
import { profileFor } from './sandbox-profile.ts';

const [, , installed] = process.argv;
process.stdout.write(profileFor(name, installed ? [installed] : [program, started]));
