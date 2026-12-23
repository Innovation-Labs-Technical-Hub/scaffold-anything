import type { LinkProvider } from '@astryxdesign/core/Link';
import { Link } from '@tanstack/react-router';
import type { ComponentProps } from 'react';

/** Links of Astryx components go through the router, so that no page loads anew. */
export const AppLink: ComponentProps<typeof LinkProvider>['component'] = ({ href, to: _, ...rest }) => (
  <Link {...rest} to={href} />
);
