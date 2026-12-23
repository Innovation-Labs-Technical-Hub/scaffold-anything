import type { ReactNode } from 'react';
import { createContext, use, useEffect, useState } from 'react';
import { useStore } from 'zustand';
import type { Mode } from './appearance.ts';
import { createAppearance, modeIn } from './appearance.ts';

const Context = createContext<ReturnType<typeof createAppearance> | undefined>(undefined);

export function AppearanceProvider({ initial, children }: { initial: Mode; children: ReactNode }) {
  const [store] = useState(() => createAppearance(initial));
  // A page that was made ahead, for everybody, does not know the choice of its reader.
  useEffect(() => store.setState({ mode: modeIn(document.cookie) }), [store]);
  return <Context value={store}>{children}</Context>;
}

export function useAppearance() {
  const store = use(Context);
  if (!store) throw new Error('useAppearance needs an AppearanceProvider around it');
  return useStore(store);
}
