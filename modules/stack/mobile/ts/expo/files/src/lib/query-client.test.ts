import { createQueryClient } from './query-client.ts';

test('what was sent is forgotten once nothing shows it', async () => {
  const client = createQueryClient(() => undefined);
  const attempt = client.getMutationCache().build(client, { mutationFn: async (_body: object) => undefined });
  await attempt.execute({ password: 'correct horse battery' });
  await new Promise((resolve) => setTimeout(resolve));
  expect(client.getMutationCache().getAll()).toEqual([]);
});
