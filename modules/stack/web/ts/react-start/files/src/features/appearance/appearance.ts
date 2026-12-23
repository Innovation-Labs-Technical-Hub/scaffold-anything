import { createIsomorphicFn } from '@tanstack/react-start';
import { getRequestHeader } from '@tanstack/react-start/server';
import { createStore } from 'zustand';

export const modes = ['system', 'light', 'dark'] as const;
export type Mode = (typeof modes)[number];

const COOKIE = 'appearance';
const A_YEAR = 365 * 24 * 60 * 60;

/** The choice in a cookie header; `system` when there is none. */
export function modeIn(cookies: string): Mode {
  const [, value] = /(?:^|;\s*)appearance=([a-z]+)/.exec(cookies) ?? [];
  return modes.find((mode) => mode === value) ?? 'system';
}

/**
 * The choice of this visitor. It is in a cookie and not in the storage of the
 * browser, so that the server already sends the page in the right colors.
 */
export const chosenMode = createIsomorphicFn()
  .client(() => modeIn(document.cookie))
  .server(() => modeIn(getRequestHeader('cookie') ?? ''));

export interface Appearance {
  mode: Mode;
  choose: (mode: Mode) => void;
}

/** One store per page: on the server, one for every request would mix visitors. */
export const createAppearance = (mode: Mode) =>
  createStore<Appearance>()((set) => ({
    mode,
    choose(chosen) {
      // biome-ignore lint/suspicious/noDocumentCookie: the Cookie Store API is missing in some browsers
      document.cookie = `${COOKIE}=${chosen}; path=/; max-age=${A_YEAR}; samesite=lax`;
      set({ mode: chosen });
    },
  }));
