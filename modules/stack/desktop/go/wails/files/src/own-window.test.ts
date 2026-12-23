import { expect, test } from 'vitest';
import { stayOutOfFrames } from './own-window.ts';

test('the screens start in a window and not in a frame', () => {
  const page = {};
  expect(() => stayOutOfFrames({ self: page, top: page })).not.toThrow();
  expect(() => stayOutOfFrames({ self: page, top: {} })).toThrow('in a frame');
});
