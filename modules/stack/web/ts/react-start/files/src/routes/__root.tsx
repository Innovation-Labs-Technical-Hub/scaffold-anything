import { LinkProvider } from '@astryxdesign/core/Link';
import { Theme } from '@astryxdesign/core/theme';
import { neutralTheme } from '@astryxdesign/theme-neutral/built';
import { product } from '@repo/sample-service-contract';
import type { QueryClient } from '@tanstack/react-query';
import { createRootRouteWithContext, HeadContent, Outlet, Scripts } from '@tanstack/react-router';
import type { ReactNode } from 'react';
import { AppLink } from '../components/app-link.tsx';
import { AppearanceProvider, chosenMode, useAppearance } from '../features/appearance/index.ts';
import styles from '../styles/app.css?url';

export const Route = createRootRouteWithContext<{ queryClient: QueryClient }>()({
  head: () => ({
    meta: [
      { charSet: 'utf-8' },
      { name: 'viewport', content: 'width=device-width, initial-scale=1' },
      { title: product.name },
    ],
    links: [
      { rel: 'stylesheet', href: styles },
      { rel: 'icon', href: '/icon.svg', type: 'image/svg+xml' },
    ],
  }),
  loader: () => ({ mode: chosenMode() }),
  component: Root,
});

function Root() {
  const { mode } = Route.useLoaderData();
  return (
    <AppearanceProvider initial={mode}>
      <Page>
        <Outlet />
      </Page>
    </AppearanceProvider>
  );
}

function Page({ children }: { children: ReactNode }) {
  const { mode } = useAppearance();
  return (
    <html lang="en" data-theme={mode} data-astryx-theme={neutralTheme.name}>
      <head>
        <HeadContent />
      </head>
      <body>
        <Theme theme={neutralTheme} mode={mode}>
          <LinkProvider component={AppLink}>{children}</LinkProvider>
        </Theme>
        <Scripts />
      </body>
    </html>
  );
}
