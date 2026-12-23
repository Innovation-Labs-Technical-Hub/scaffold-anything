import { useHydrated } from '@tanstack/react-router';
import type { ReactNode } from 'react';

/**
 * Around controls that need the scripts of the page. Until those have started
 * the controls are disabled: a click would be lost, and nobody would be told.
 */
export function Usable({ children }: { children: ReactNode }) {
  const isReady = useHydrated();
  return (
    <fieldset disabled={!isReady} className="contents">
      {children}
    </fieldset>
  );
}
