import { writeFile } from 'node:fs/promises';
import { describeApi } from './modules.ts';

const file = new URL('../../../contracts/openapi/sample-service.json', import.meta.url);
await writeFile(file, `${JSON.stringify(describeApi(), null, 2)}\n`);
