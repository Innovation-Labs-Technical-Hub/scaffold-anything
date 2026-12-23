const { globSync, readFileSync } = require('node:fs');
const { expo } = require('./app.json');

// The flow runs on a device only, so a mistake in it would be found late.
const flow = readFileSync('.maestro/sign-in.yaml', 'utf8');

test('the flow opens this app', () => {
  const [, appId] = /^appId: (.+)$/m.exec(flow);
  expect({ ios: appId, android: appId }).toEqual({
    ios: expo.ios.bundleIdentifier,
    android: expo.android.package,
  });
});

test('the flow types into fields that a form has', () => {
  const forms = globSync('src/features/*/ui/*-form.tsx').map((path) => readFileSync(path, 'utf8'));
  const fields = forms.flatMap((form) =>
    [...form.matchAll(/AppField name="(.+?)"/g)].map(([, name]) => name),
  );
  const used = [...flow.matchAll(/^ +id: (.+)$/gm)].map(([, id]) => id);
  expect(used).not.toEqual([]);
  expect(fields).toEqual(expect.arrayContaining(used));
});
