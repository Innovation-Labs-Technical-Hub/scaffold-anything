// Starts the screens of the web app in the window, as Start does by itself, with
// a place for what they remember.

import { StartClient } from '@tanstack/react-start/client';
import { StrictMode, startTransition } from 'react';
import { hydrateRoot } from 'react-dom/client';
import { keepCookiesIn } from './cookies.ts';
import { stayOutOfFrames } from './own-window.ts';

stayOutOfFrames(window);
keepCookiesIn(localStorage, document);

startTransition(() => {
  hydrateRoot(
    document,
    <StrictMode>
      <StartClient />
    </StrictMode>,
  );
});
