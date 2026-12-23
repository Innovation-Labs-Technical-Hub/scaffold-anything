import type { ReactNode } from 'react';
import { createContext, use, useState } from 'react';
import { useStore } from 'zustand';
import type { Mode } from './appearance.ts';
import { createAppearance } from './appearance.ts';

const Context = createContext<ReturnType<typeof createAppearance> | undefined>(undefined);

export function AppearanceProvider({ initial, children }: { initial: Mode; children: ReactNode }) {
  const [store] = useState(() => createAppearance(initial));
  return <Context value={store}>{children}</Context>;
}

export function useAppearance() {
  const store = use(Context);
  if (!store) throw new Error('useAppearance needs an AppearanceProvider around it');
  return useStore(store);
}
