import { posix } from 'node:path';

/** What means something else in a path of a profile. */
const SPECIAL = /[\\"*?[\]{}^@]/g;

/**
 * The profile of AppArmor for the programs at these places. It takes nothing away
 * and allows one thing: a user namespace, which the sandbox of WebKitGTK is made of.
 * AppArmor has the same for the browser Epiphany, which shows its pages with
 * WebKitGTK, too.
 */
export function profileFor(name: string, places: string[]): string {
  // Without the first slash, which has to stand before all of them.
  const paths = places.map((place) => posix.resolve(place).slice(1).replaceAll(SPECIAL, '\\$&'));
  return `abi <abi/4.0>,
include <tunables/global>

profile ${name} "/${paths.length > 1 ? `{${paths.join(',')}}` : paths[0]}" flags=(unconfined) {
  userns,

  include if exists <local/${name}>
}
`;
}
