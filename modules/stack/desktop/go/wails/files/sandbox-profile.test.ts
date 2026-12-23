import { expect, test } from 'vitest';
import { profileFor } from './sandbox-profile.ts';

test('a profile is for one program and allows one thing', () => {
  const profile = profileFor('shop', ['/usr/bin/shop']);
  expect(profile).toContain('profile shop "/usr/bin/shop" flags=(unconfined) {\n  userns,\n');
});

test('a place with special characters means that place only', () => {
  const profile = profileFor('shop', ['/srv/my [old] shop*', '/opt/shop']);
  expect(profile).toContain('"/{srv/my \\[old\\] shop\\*,opt/shop}"');
});
